#![allow(clippy::literal_string_with_formatting_args)]

use crapsort_domain::{
    DomainResult, FileEntry, FileMetadata, FileOperation, FileScanner, FileSystemPort,
    MetadataExtractor, OrganizationPlan, PlanMetrics, PlannedAction, Profile,
    render_destination_path,
};
use rayon::prelude::*;
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::time::Instant;
use uuid::Uuid;

/// Caso de uso: Escaneo + Planificación Dry-Run paralela (genera un Diff sin modificar el disco).
pub struct PlanUseCase<S, E, F> {
    scanner: S,
    extractor: E,
    fs: F,
}

impl<S, E, F> PlanUseCase<S, E, F>
where
    S: FileScanner,
    E: MetadataExtractor,
    F: FileSystemPort,
{
    pub fn new(scanner: S, extractor: E, fs: F) -> Self {
        Self {
            scanner,
            extractor,
            fs,
        }
    }

    /// Escanea `root_dir` y construye un `OrganizationPlan` (Dry-Run Diff) en paralelo con `rayon`,
    /// midiendo latencias reales y rendimiento en archivos/segundo.
    pub fn build_plan(&self, root_dir: &Path, profile: &Profile) -> DomainResult<OrganizationPlan> {
        let total_start = Instant::now();

        let scan_start = Instant::now();
        let entries =
            self.scanner
                .scan(root_dir, &profile.project_markers, profile.protect_projects)?;
        let scan_duration_ms = scan_start.elapsed().as_millis() as u64;

        let total_bytes: u64 = entries.iter().map(|e| e.size_bytes).sum();

        // Fase paralela: extracción de metadatos y renderizado de destino
        let plan_start = Instant::now();
        let mut operations: Vec<FileOperation> = entries
            .par_iter()
            .map(|entry| self.plan_entry_without_collision(root_dir, profile, entry))
            .collect::<DomainResult<Vec<_>>>()?;

        // Fase determinista: detección de colisiones contra disco y dentro del mismo lote
        let mut claimed_destinations: HashSet<PathBuf> = HashSet::new();
        for op in &mut operations {
            if op.action != PlannedAction::Move {
                continue;
            }
            let is_collision = self.fs.exists(&op.destination)
                || !claimed_destinations.insert(normalize_key(&op.destination));
            if is_collision {
                op.action = PlannedAction::Collision;
                op.reason =
                    Some("El archivo destino ya existe o colisiona con otra operación".into());
            }
        }

        let plan_duration_ms = plan_start.elapsed().as_millis() as u64;
        let total_elapsed = total_start.elapsed();
        let total_duration_ms = total_elapsed.as_millis() as u64;
        let secs = total_elapsed.as_secs_f64().max(0.000_1);
        let files_per_second = (operations.len() as f64) / secs;

        Ok(OrganizationPlan {
            profile_id: profile.id.clone(),
            root_dir: root_dir.to_path_buf(),
            operations,
            metrics: PlanMetrics {
                scan_duration_ms,
                plan_duration_ms,
                total_duration_ms,
                total_bytes,
                files_per_second,
            },
        })
    }

    fn plan_entry_without_collision(
        &self,
        root_dir: &Path,
        profile: &Profile,
        entry: &FileEntry,
    ) -> DomainResult<FileOperation> {
        // 1. Protección atómica de proyectos
        if entry.is_project_dir {
            let marker = entry
                .project_marker
                .as_deref()
                .unwrap_or("marcador de proyecto");

            if profile.id == "proyectos" {
                let relative = render_destination_path(
                    &profile.project_template,
                    "Proyectos",
                    entry,
                    &FileMetadata::default(),
                )?;
                let dest = root_dir.join(relative);
                if dest == entry.path {
                    return Ok(FileOperation {
                        id: Uuid::new_v4(),
                        source: entry.path.clone(),
                        destination: entry.path.clone(),
                        action: PlannedAction::ProtectedProject,
                        category: "Proyecto".into(),
                        matched_rule: Some(format!("project:{marker}")),
                        metadata: FileMetadata::default(),
                        reason: Some(format!("Proyecto ya organizado ({marker})")),
                        is_directory: true,
                    });
                }

                return Ok(FileOperation {
                    id: Uuid::new_v4(),
                    source: entry.path.clone(),
                    destination: dest,
                    action: PlannedAction::Move,
                    category: "Proyecto".into(),
                    matched_rule: Some(format!("project:{marker}")),
                    metadata: FileMetadata::default(),
                    reason: Some(format!("Movimiento atómico de proyecto ({marker})")),
                    is_directory: true,
                });
            }

            return Ok(FileOperation {
                id: Uuid::new_v4(),
                source: entry.path.clone(),
                destination: entry.path.clone(),
                action: PlannedAction::ProtectedProject,
                category: "Proyecto Protegido".into(),
                matched_rule: Some(format!("project:{marker}")),
                metadata: FileMetadata::default(),
                reason: Some(format!(
                    "Directorio protegido como unidad atómica ({marker})"
                )),
                is_directory: true,
            });
        }

        // 2. Buscar regla declarativa por extensión
        let Some(ext) = entry.extension.as_deref() else {
            return Ok(FileOperation {
                id: Uuid::new_v4(),
                source: entry.path.clone(),
                destination: entry.path.clone(),
                action: PlannedAction::Skip,
                category: "Sin extensión".into(),
                matched_rule: None,
                metadata: FileMetadata::default(),
                reason: Some("Archivo sin extensión".into()),
                is_directory: false,
            });
        };

        let Some(rule) = profile.find_rule_for_extension(ext) else {
            return Ok(FileOperation {
                id: Uuid::new_v4(),
                source: entry.path.clone(),
                destination: entry.path.clone(),
                action: PlannedAction::Skip,
                category: "Sin regla".into(),
                matched_rule: None,
                metadata: FileMetadata::default(),
                reason: Some(format!(
                    "Extensión '.{ext}' sin regla en '{}'",
                    profile.name
                )),
                is_directory: false,
            });
        };

        // 3. Extraer metadatos y renderizar destino
        let metadata =
            self.extractor
                .extract(entry, rule.extractor, rule.filename_regex.as_deref())?;

        let relative_dest =
            render_destination_path(&rule.destination_template, &rule.category, entry, &metadata)?;
        let destination = root_dir.join(relative_dest);

        if destination == entry.path {
            return Ok(FileOperation {
                id: Uuid::new_v4(),
                source: entry.path.clone(),
                destination,
                action: PlannedAction::Skip,
                category: resolve_display_category(&rule.category, &metadata),
                matched_rule: Some(rule.id.clone()),
                metadata,
                reason: Some("Ya se encuentra en la ruta destino".into()),
                is_directory: false,
            });
        }

        Ok(FileOperation {
            id: Uuid::new_v4(),
            source: entry.path.clone(),
            destination,
            action: PlannedAction::Move,
            category: resolve_display_category(&rule.category, &metadata),
            matched_rule: Some(rule.id.clone()),
            metadata,
            reason: None,
            is_directory: false,
        })
    }

    /// Recalcula el destino y el estado de colisión de una operación cuando el usuario
    /// edita manualmente `Autor`, `Título` o `Categoría` desde el Inspector de la GUI.
    pub fn recompute_with_metadata(
        &self,
        plan: &mut OrganizationPlan,
        profile: &Profile,
        operation_id: Uuid,
        updated_metadata: FileMetadata,
    ) -> DomainResult<()> {
        let Some(index) = plan.operations.iter().position(|op| op.id == operation_id) else {
            return Ok(());
        };

        let op_source = plan.operations[index].source.clone();
        let entry = FileEntry::from_path(op_source.clone(), 0, None);
        let rule = plan.operations[index]
            .matched_rule
            .as_deref()
            .and_then(|rid| profile.rules.iter().find(|r| r.id == rid))
            .or_else(|| {
                entry
                    .extension
                    .as_deref()
                    .and_then(|ext| profile.find_rule_for_extension(ext))
            });

        if let Some(rule) = rule {
            let relative = render_destination_path(
                &rule.destination_template,
                &rule.category,
                &entry,
                &updated_metadata,
            )?;
            let new_dest = plan.root_dir.join(relative);
            let category = resolve_display_category(&rule.category, &updated_metadata);

            let op = &mut plan.operations[index];
            op.destination = new_dest;
            op.category = category;
            op.metadata = updated_metadata;
        }

        // Revalidar colisiones en todo el plan
        let mut claimed: HashSet<PathBuf> = HashSet::new();
        for op in &mut plan.operations {
            if op.action == PlannedAction::ProtectedProject
                || (op.action == PlannedAction::Skip && op.matched_rule.is_none())
            {
                continue;
            }
            if op.destination == op.source {
                op.action = PlannedAction::Skip;
                op.reason = Some("Ya se encuentra en la ruta destino".into());
                continue;
            }
            let collision =
                self.fs.exists(&op.destination) || !claimed.insert(normalize_key(&op.destination));
            if collision {
                op.action = PlannedAction::Collision;
                op.reason =
                    Some("El archivo destino ya existe o colisiona con otra operación".into());
            } else {
                op.action = PlannedAction::Move;
                op.reason = None;
            }
        }

        Ok(())
    }
}

fn resolve_display_category(rule_category: &str, metadata: &FileMetadata) -> String {
    if let Some(override_cat) = metadata
        .category_override
        .as_deref()
        .filter(|s| !s.trim().is_empty())
    {
        return override_cat.to_string();
    }
    if rule_category.contains("{tipo_pdf}") {
        let label = metadata
            .pdf_classification
            .map(|c| c.as_folder_label())
            .unwrap_or("PDF");
        return rule_category.replace("{tipo_pdf}", label);
    }
    rule_category.to_string()
}

fn normalize_key(path: &Path) -> PathBuf {
    #[cfg(windows)]
    {
        PathBuf::from(path.to_string_lossy().to_ascii_lowercase())
    }
    #[cfg(not(windows))]
    {
        path.to_path_buf()
    }
}

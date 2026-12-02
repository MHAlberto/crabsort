#![allow(clippy::literal_string_with_formatting_args)]

use crapsort_domain::{
    DomainResult, FileEntry, FileMetadata, FileOperation, FileScanner, FileSystemPort,
    MetadataExtractor, OrganizationPlan, PlanMetrics, PlannedAction, Profile, clean_download_stem,
    render_destination_path,
};
use rayon::prelude::*;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::time::Instant;
use uuid::Uuid;

/// Opciones de escaneo y planificación Dry-Run.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PlanOptions {
    /// Si es `false` (por defecto), solo analiza archivos sueltos en la raíz y respeta subcarpetas existentes.
    pub recursive: bool,
    /// Si es `true`, limpia basura típica de descargas como `(z-library.sk, 1lib.sk, z-lib.sk)`.
    pub clean_filenames: bool,
    /// Si es `true` (por defecto), detecta duplicados exactos por tamaño + hash BLAKE3 y los aparta en `Duplicados/`.
    pub detect_duplicates: bool,
}

impl Default for PlanOptions {
    fn default() -> Self {
        Self {
            recursive: false,
            clean_filenames: false,
            detect_duplicates: true,
        }
    }
}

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

    /// Escanea `root_dir` con opciones por defecto (`Solo archivos sueltos`, deduplicación BLAKE3 activa).
    pub fn build_plan(&self, root_dir: &Path, profile: &Profile) -> DomainResult<OrganizationPlan> {
        self.build_plan_with_options(root_dir, profile, PlanOptions::default())
    }

    /// Escanea `root_dir` y construye un `OrganizationPlan` (Dry-Run Diff) en paralelo con `rayon`.
    pub fn build_plan_with_options(
        &self,
        root_dir: &Path,
        profile: &Profile,
        options: PlanOptions,
    ) -> DomainResult<OrganizationPlan> {
        let total_start = Instant::now();

        let scan_start = Instant::now();
        let entries = self.scanner.scan(
            root_dir,
            &profile.project_markers,
            profile.protect_projects,
            options.recursive,
        )?;
        let scan_duration_ms = scan_start.elapsed().as_millis() as u64;
        let total_bytes: u64 = entries.iter().map(|e| e.size_bytes).sum();

        let plan_start = Instant::now();

        // Pre-detección ultrarrápida de duplicados exactos (BLAKE3 solo cuando 2+ archivos comparten tamaño exacto)
        let duplicate_paths = if options.detect_duplicates {
            self.find_exact_duplicates(&entries)
        } else {
            HashSet::new()
        };

        // Fase paralela: extracción de metadatos y renderizado de destino
        let mut operations: Vec<FileOperation> = entries
            .par_iter()
            .map(|entry| {
                self.plan_entry_without_collision(
                    root_dir,
                    profile,
                    entry,
                    options.clean_filenames,
                    duplicate_paths.contains(&entry.path),
                )
            })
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

    fn find_exact_duplicates(&self, entries: &[FileEntry]) -> HashSet<PathBuf> {
        let mut by_size: HashMap<u64, Vec<&FileEntry>> = HashMap::new();
        for e in entries {
            if !e.is_project_dir && e.size_bytes > 0 {
                by_size.entry(e.size_bytes).or_default().push(e);
            }
        }

        let mut candidates: Vec<&FileEntry> = by_size
            .into_values()
            .filter(|group| group.len() > 1)
            .flatten()
            .collect();

        if candidates.is_empty() {
            return HashSet::new();
        }

        // Orden determinista: priorizar siempre el archivo original más limpio y corto
        // (sin sufijos como "(1)", "copia", "copy") para que los duplicados sean las copias.
        candidates.sort_by_key(|a| duplicate_priority_key(a));

        let hashed: Vec<(&PathBuf, Option<String>)> = candidates
            .par_iter()
            .map(|e| (&e.path, self.fs.content_hash(&e.path)))
            .collect();

        let mut seen_hashes: HashSet<String> = HashSet::new();
        let mut duplicates: HashSet<PathBuf> = HashSet::new();
        for (path, hash_opt) in hashed {
            if let Some(hash) = hash_opt
                && !seen_hashes.insert(hash)
            {
                duplicates.insert(path.clone());
            }
        }
        duplicates
    }

    fn plan_entry_without_collision(
        &self,
        root_dir: &Path,
        profile: &Profile,
        entry: &FileEntry,
        clean_filenames: bool,
        is_duplicate: bool,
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

        // 2. Duplicado exacto detectado por BLAKE3
        if is_duplicate {
            let dest_rel = render_destination_path(
                "Duplicados/{nombre_original}.{ext}",
                "Duplicados",
                entry,
                &FileMetadata::default(),
            )?;
            let dest = root_dir.join(dest_rel);
            if normalize_key(&dest) == normalize_key(&entry.path) {
                return Ok(FileOperation {
                    id: Uuid::new_v4(),
                    source: entry.path.clone(),
                    destination: dest,
                    action: PlannedAction::Skip,
                    category: "Duplicados".into(),
                    matched_rule: Some("blake3_duplicate".into()),
                    metadata: FileMetadata::default(),
                    reason: Some("Ya se encuentra en Duplicados".into()),
                    is_directory: false,
                });
            }
            return Ok(FileOperation {
                id: Uuid::new_v4(),
                source: entry.path.clone(),
                destination: dest,
                action: PlannedAction::Move,
                category: "Duplicados".into(),
                matched_rule: Some("blake3_duplicate".into()),
                metadata: FileMetadata::default(),
                reason: Some("Duplicado exacto (BLAKE3)".into()),
                is_directory: false,
            });
        }

        // 3. Buscar regla declarativa por extensión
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

        // 4. Extraer metadatos y renderizar destino (con limpieza opcional de nombre)
        let metadata =
            self.extractor
                .extract(entry, rule.extractor, rule.filename_regex.as_deref())?;

        let effective_entry = if clean_filenames {
            let mut copy = entry.clone();
            copy.stem = clean_download_stem(&entry.stem);
            copy
        } else {
            entry.clone()
        };

        let relative_dest = render_destination_path(
            &rule.destination_template,
            &rule.category,
            &effective_entry,
            &metadata,
        )?;
        let destination = root_dir.join(relative_dest);

        if normalize_key(&destination) == normalize_key(&entry.path) {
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

        // Revalidar colisiones en todo el plan preservando exclusiones manuales y proyectos protegidos
        let mut claimed: HashSet<PathBuf> = HashSet::new();
        for op in &mut plan.operations {
            let manually_excluded = op.action == PlannedAction::Skip
                && op.reason.as_deref() == Some("Excluido manualmente");
            if op.action == PlannedAction::ProtectedProject
                || manually_excluded
                || (op.action == PlannedAction::Skip && op.matched_rule.is_none())
            {
                continue;
            }
            if normalize_key(&op.destination) == normalize_key(&op.source) {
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

fn duplicate_priority_key(entry: &FileEntry) -> (bool, usize, usize, String) {
    let lower_stem = entry.stem.to_ascii_lowercase();
    let looks_like_copy = lower_stem.contains(" - copia")
        || lower_stem.contains(" copy")
        || lower_stem.ends_with(')')
            && lower_stem
                .rfind('(')
                .and_then(|idx| lower_stem.get(idx + 1..lower_stem.len() - 1))
                .is_some_and(|inside| {
                    !inside.is_empty() && inside.chars().all(|c| c.is_ascii_digit())
                });
    let depth = entry.path.components().count();
    (
        looks_like_copy,
        depth,
        entry.file_name.len(),
        entry.path.to_string_lossy().to_ascii_lowercase(),
    )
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

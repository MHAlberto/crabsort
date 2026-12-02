use crapsort_application::{ExecutePlanUseCase, PlanUseCase, RollbackUseCase};
use crapsort_domain::{PlannedAction, default_config};
use crapsort_infrastructure::{
    CompositeMetadataExtractor, LocalFileScanner, LocalFileSystem, SqliteHistoryRepository,
};
use std::fs;
use tempfile::tempdir;

#[test]
fn full_dry_run_inspector_edit_execute_and_rollback_workflow() {
    let dir = tempdir().unwrap();
    let root = dir.path();

    // 1. Preparar archivos y un proyecto protegido
    let typ_file = root.join("Tao-2023-AnalisisReal.typ");
    fs::write(&typ_file, "= Análisis Real").unwrap();

    let proj_dir = root.join("crab_project");
    fs::create_dir_all(proj_dir.join("src")).unwrap();
    fs::write(proj_dir.join("Cargo.toml"), "[package]").unwrap();
    fs::write(proj_dir.join("src/lib.rs"), "// protected").unwrap();

    let config = default_config();
    let profile = config
        .profile("biblioteca_matematica")
        .expect("perfil biblioteca_matematica");

    // 2. Dry-Run (sin tocar disco)
    let planner = PlanUseCase::new(
        LocalFileScanner::new(),
        CompositeMetadataExtractor::new(),
        LocalFileSystem::new(),
    );
    let mut plan = planner.build_plan(root, profile).expect("plan Dry-Run");

    assert_eq!(plan.movable_count(), 1);
    assert_eq!(plan.protected_count(), 1);
    assert!(typ_file.exists(), "Dry-Run nunca debe tocar el disco");

    // 3. Edición manual desde el Inspector antes de ejecutar
    let typ_op = plan
        .operations
        .iter()
        .find(|op| op.action == PlannedAction::Move)
        .unwrap();
    let op_id = typ_op.id;
    let mut edited_meta = typ_op.metadata.clone();
    edited_meta.author = Some("Terence Tao".into());
    edited_meta.category_override = Some("Analisis".into());

    planner
        .recompute_with_metadata(&mut plan, profile, op_id, edited_meta)
        .expect("recálculo en vivo");

    let updated_dest = plan
        .operations
        .iter()
        .find(|op| op.id == op_id)
        .unwrap()
        .destination
        .clone();
    assert!(updated_dest.to_string_lossy().contains("Analisis"));

    // 4. Ejecutar lote con persistencia en SQLite
    let history = SqliteHistoryRepository::open_in_memory().unwrap();
    let executor = ExecutePlanUseCase::new(LocalFileSystem::new(), &history);
    let batch = executor.execute(&plan).expect("ejecución exitosa");

    assert!(!typ_file.exists());
    assert!(updated_dest.exists());
    assert!(
        proj_dir.join("src/lib.rs").exists(),
        "El proyecto protegido nunca debe desarmarse"
    );

    // 5. Rollback exacto del lote
    let rollback = RollbackUseCase::new(LocalFileSystem::new(), &history);
    let reverted = rollback.rollback(batch.id).expect("rollback exitoso");
    assert!(reverted.rolled_back);
    assert!(typ_file.exists(), "El archivo debe regresar a su origen");
    assert!(!updated_dest.exists(), "El destino debe quedar limpio");
}

#[test]
fn detects_exact_blake3_duplicates_and_routes_to_duplicados() {
    let dir = tempdir().unwrap();
    let root = dir.path();

    let payload = b"contenido identico de un libro matematico";
    fs::write(root.join("analisis_a.txt"), payload).unwrap();
    fs::write(root.join("analisis_copia.txt"), payload).unwrap();

    let config = default_config();
    let profile = config.profile("universal").unwrap();
    let planner = PlanUseCase::new(
        LocalFileScanner::new(),
        CompositeMetadataExtractor::new(),
        LocalFileSystem::new(),
    );
    let plan = planner.build_plan(root, profile).unwrap();

    let dup_count = plan
        .operations
        .iter()
        .filter(|op| op.category == "Duplicados")
        .count();
    assert_eq!(
        dup_count, 1,
        "Debe apartar exactamente 1 copia en Duplicados/"
    );
}

#[test]
fn duplicate_detector_deterministically_keeps_clean_original_over_numbered_copy() {
    let dir = tempdir().unwrap();
    let root = dir.path();

    let payload = b"teorema fundamental del calculo v0.5.3";
    fs::write(root.join("Algebra (1).txt"), payload).unwrap();
    fs::write(root.join("Algebra.txt"), payload).unwrap();
    fs::write(root.join("Algebra - copia.txt"), payload).unwrap();

    let config = default_config();
    let profile = config.profile("universal").unwrap();
    let planner = PlanUseCase::new(
        LocalFileScanner::new(),
        CompositeMetadataExtractor::new(),
        LocalFileSystem::new(),
    );
    let plan = planner.build_plan(root, profile).unwrap();

    let dup_names: Vec<String> = plan
        .operations
        .iter()
        .filter(|op| op.category == "Duplicados")
        .filter_map(|op| {
            op.source
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
        })
        .collect();

    assert_eq!(dup_names.len(), 2);
    assert!(dup_names.contains(&"Algebra (1).txt".to_string()));
    assert!(dup_names.contains(&"Algebra - copia.txt".to_string()));
    assert!(
        !dup_names.contains(&"Algebra.txt".to_string()),
        "El archivo original limpio debe conservarse fuera de Duplicados"
    );
}

#[test]
fn manual_exclusion_survives_inspector_recomputation() {
    let dir = tempdir().unwrap();
    let root = dir.path();

    fs::write(root.join("libro_a.txt"), b"contenido A").unwrap();
    fs::write(root.join("libro_b.txt"), b"contenido B distinto").unwrap();

    let config = default_config();
    let profile = config.profile("universal").unwrap();
    let planner = PlanUseCase::new(
        LocalFileScanner::new(),
        CompositeMetadataExtractor::new(),
        LocalFileSystem::new(),
    );
    let mut plan = planner.build_plan(root, profile).unwrap();
    assert_eq!(plan.movable_count(), 2);

    // Excluir manualmente libro_a.txt
    let excluded_id = plan
        .operations
        .iter()
        .find(|op| op.source.ends_with("libro_a.txt"))
        .unwrap()
        .id;
    let edited_id = plan
        .operations
        .iter()
        .find(|op| op.source.ends_with("libro_b.txt"))
        .unwrap()
        .id;

    let excluded_op = plan
        .operations
        .iter_mut()
        .find(|op| op.id == excluded_id)
        .unwrap();
    excluded_op.action = PlannedAction::Skip;
    excluded_op.reason = Some("Excluido manualmente".into());

    // Editar libro_b.txt desde el Inspector
    let mut meta = plan
        .operations
        .iter()
        .find(|op| op.id == edited_id)
        .unwrap()
        .metadata
        .clone();
    meta.category_override = Some("NotasEspeciales".into());
    planner
        .recompute_with_metadata(&mut plan, profile, edited_id, meta)
        .unwrap();

    let still_excluded = plan
        .operations
        .iter()
        .find(|op| op.id == excluded_id)
        .unwrap();
    assert_eq!(still_excluded.action, PlannedAction::Skip);
    assert_eq!(
        still_excluded.reason.as_deref(),
        Some("Excluido manualmente")
    );
}

#[test]
fn partial_execution_failure_still_saves_rollback_history() {
    use crapsort_domain::{DomainError, DomainResult, FileSystemPort, HistoryRepository};
    use std::path::Path;
    use std::sync::atomic::{AtomicUsize, Ordering};

    struct FailOnSecondMoveFs {
        inner: LocalFileSystem,
        moves: AtomicUsize,
    }

    impl FileSystemPort for FailOnSecondMoveFs {
        fn exists(&self, path: &Path) -> bool {
            self.inner.exists(path)
        }
        fn create_dir_all(&self, path: &Path) -> DomainResult<()> {
            self.inner.create_dir_all(path)
        }
        fn move_entry(&self, from: &Path, to: &Path) -> DomainResult<()> {
            let n = self.moves.fetch_add(1, Ordering::SeqCst);
            if n == 1 {
                return Err(DomainError::FileSystem {
                    path: from.to_path_buf(),
                    message: "Archivo bloqueado por otro proceso".into(),
                });
            }
            self.inner.move_entry(from, to)
        }
        fn remove_empty_dir(&self, path: &Path) -> DomainResult<()> {
            self.inner.remove_empty_dir(path)
        }
        fn content_hash(&self, path: &Path) -> Option<String> {
            self.inner.content_hash(path)
        }
    }

    let dir = tempdir().unwrap();
    let root = dir.path();
    fs::write(root.join("primero.txt"), b"uno").unwrap();
    fs::write(root.join("segundo.txt"), b"dos distinto").unwrap();

    let config = default_config();
    let profile = config.profile("universal").unwrap();
    let planner = PlanUseCase::new(
        LocalFileScanner::new(),
        CompositeMetadataExtractor::new(),
        LocalFileSystem::new(),
    );
    let plan = planner.build_plan(root, profile).unwrap();
    assert_eq!(plan.movable_count(), 2);

    let history = SqliteHistoryRepository::open_in_memory().unwrap();
    let flaky_fs = FailOnSecondMoveFs {
        inner: LocalFileSystem::new(),
        moves: AtomicUsize::new(0),
    };
    let executor = ExecutePlanUseCase::new(flaky_fs, &history);
    assert!(executor.execute(&plan).is_err());

    // Aunque el segundo archivo falló, el primer movimiento DEBE quedar guardado en SQLite
    let batches = history.list_batches(5).unwrap();
    assert_eq!(batches.len(), 1);
    assert_eq!(batches[0].moves.len(), 1);

    // Y Rollback debe restaurar ese primer archivo a su origen
    let rollback = RollbackUseCase::new(LocalFileSystem::new(), &history);
    rollback.rollback(batches[0].id).unwrap();
    assert!(root.join("primero.txt").exists());
    assert!(root.join("segundo.txt").exists());
}

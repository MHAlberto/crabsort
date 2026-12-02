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

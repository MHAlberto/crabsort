use crapsort_application::{ExecutePlanUseCase, PlanUseCase, RollbackUseCase};
use crapsort_domain::default_config;
use crapsort_infrastructure::{
    CompositeMetadataExtractor, LocalFileScanner, LocalFileSystem, SqliteHistoryRepository,
};
use std::fs;
use std::time::Instant;
use tempfile::tempdir;

#[test]
fn benchmarks_1000_mixed_files_parallel_plan_execute_and_rollback() {
    let dir = tempdir().unwrap();
    let root = dir.path();

    let extensions = [
        "txt", "md", "png", "jpg", "mp3", "flac", "mp4", "mkv", "json", "parquet", "rs", "py",
        "stl", "blend", "ttf", "otf", "iso", "deb", "zip", "7z",
    ];

    let total_files = 1000usize;
    for i in 0..total_files {
        let ext = extensions[i % extensions.len()];
        let file_path = root.join(format!("item_{i:04}_202604.{ext}"));
        fs::write(file_path, b"crapsort-bench").unwrap();
    }

    let config = default_config();
    let universal = config.profile("universal").expect("perfil universal");

    // 1. Medir Dry-Run paralelo (rayon)
    let planner = PlanUseCase::new(
        LocalFileScanner::new(),
        CompositeMetadataExtractor::new(),
        LocalFileSystem::new(),
    );
    let plan = planner
        .build_plan(root, universal)
        .expect("plan 1000 archivos");

    assert_eq!(plan.total_count(), total_files);
    assert_eq!(plan.movable_count(), total_files);
    assert_eq!(plan.collision_count(), 0);
    assert!(plan.metrics.files_per_second > 0.0);

    // 2. Medir ejecución + iconos nativos de carpeta + registro en SQLite
    let exec_start = Instant::now();
    let history = SqliteHistoryRepository::open_in_memory().unwrap();
    let executor = ExecutePlanUseCase::new(LocalFileSystem::new(), &history);
    let batch = executor.execute(&plan).expect("ejecutar 1000 archivos");
    let exec_ms = exec_start.elapsed().as_millis();
    assert_eq!(batch.moves.len(), total_files);

    // Verificar que las carpetas numeradas con iconos fueron creadas
    assert!(root.join("01_Documentos").exists());
    assert!(root.join("02_Imagenes").exists());
    assert!(root.join("03_Audio").exists());
    assert!(root.join("04_Video").exists());
    assert!(root.join("05_Datos_y_BI").exists());
    assert!(root.join("06_Codigo_y_Scripts").exists());
    assert!(root.join("07_Diseno_y_3D").exists());
    assert!(root.join("08_Fuentes").exists());
    assert!(root.join("09_Paquetes_e_Instaladores").exists());
    assert!(root.join("10_Comprimidos").exists());

    // 3. Medir Rollback exacto de los 1000 archivos
    let rb_start = Instant::now();
    let rollback = RollbackUseCase::new(LocalFileSystem::new(), &history);
    let reverted = rollback.rollback(batch.id).expect("rollback 1000 archivos");
    let rb_ms = rb_start.elapsed().as_millis();
    assert!(reverted.rolled_back);
    assert!(root.join("item_0000_202604.txt").exists());
    assert!(root.join("item_0999_202604.7z").exists());

    eprintln!(
        "[PERF 1000 files] scan={}ms plan={}ms total={}ms ({:.0} files/s) | exec={}ms | rollback={}ms",
        plan.metrics.scan_duration_ms,
        plan.metrics.plan_duration_ms,
        plan.metrics.total_duration_ms,
        plan.metrics.files_per_second,
        exec_ms,
        rb_ms
    );
}

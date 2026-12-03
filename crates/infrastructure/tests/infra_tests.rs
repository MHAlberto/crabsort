use crapsort_domain::{
    BatchRecord, FileScanner, HistoryRepository, MoveRecord, PageOrientation, PdfClassification,
};
use crapsort_infrastructure::{
    GitHubUpdateChecker, LocalFileScanner, SqliteHistoryRepository, decode_pdf_string,
    extract_office_metadata, extract_pdf_metadata, parse_pdf_date,
};
use lopdf::{Dictionary, Document, Object, StringFormat, dictionary};
use std::fs;
use std::io::Write;
use std::path::PathBuf;
use tempfile::tempdir;
use uuid::Uuid;
use zip::ZipWriter;
use zip::write::SimpleFileOptions;

#[test]
fn decodes_utf16be_bom_and_utf8_pdf_strings() {
    // "Álgebra" en UTF-16BE con BOM 0xFE 0xFF
    let mut utf16be = vec![0xFE, 0xFF];
    for unit in "Álgebra Lineal".encode_utf16() {
        utf16be.extend_from_slice(&unit.to_be_bytes());
    }
    assert_eq!(
        decode_pdf_string(&utf16be).as_deref(),
        Some("Álgebra Lineal")
    );
    assert_eq!(
        decode_pdf_string("Análisis Real".as_bytes()).as_deref(),
        Some("Análisis Real")
    );
    assert_eq!(parse_pdf_date("D:20241115103000Z"), Some((2024, Some(11))));
}

#[test]
fn extracts_real_pdf_with_utf16be_metadata_and_landscape_mediabox() {
    let dir = tempdir().unwrap();
    let pdf_path = dir.path().join("slides_beamer.pdf");

    let mut doc = Document::with_version("1.5");
    let pages_id = doc.new_object_id();
    let page_id = doc.add_object(dictionary! {
        "Type" => "Page",
        "Parent" => pages_id,
        "MediaBox" => vec![0.into(), 0.into(), 720.into(), 405.into()],
    });
    let pages = dictionary! {
        "Type" => "Pages",
        "Kids" => vec![page_id.into()],
        "Count" => 1,
    };
    doc.objects.insert(pages_id, Object::Dictionary(pages));
    let catalog_id = doc.add_object(dictionary! {
        "Type" => "Catalog",
        "Pages" => pages_id,
    });
    doc.trailer.set("Root", catalog_id);

    let mut title_utf16 = vec![0xFE, 0xFF];
    for u in "Teoría de Grupos".encode_utf16() {
        title_utf16.extend_from_slice(&u.to_be_bytes());
    }
    let mut info = Dictionary::new();
    info.set(
        "Title",
        Object::String(title_utf16, StringFormat::Hexadecimal),
    );
    info.set(
        "Author",
        Object::String(b"Emmy Noether".to_vec(), StringFormat::Literal),
    );
    info.set(
        "Creator",
        Object::String(b"LaTeX with Beamer".to_vec(), StringFormat::Literal),
    );
    info.set(
        "CreationDate",
        Object::String(b"D:20250410120000Z".to_vec(), StringFormat::Literal),
    );
    let info_id = doc.add_object(info);
    doc.trailer.set("Info", info_id);
    doc.save(&pdf_path).unwrap();

    let meta = extract_pdf_metadata(&pdf_path).expect("extracción PDF");
    assert_eq!(meta.title.as_deref(), Some("Teoría de Grupos"));
    assert_eq!(meta.author.as_deref(), Some("Emmy Noether"));
    assert_eq!(meta.year, Some(2025));
    assert_eq!(meta.month, Some(4));
    assert_eq!(meta.page_count, Some(1));
    assert_eq!(meta.orientation, Some(PageOrientation::Landscape));
    assert_eq!(
        meta.pdf_classification,
        Some(PdfClassification::Presentation)
    );
}

#[test]
fn extracts_office_core_xml_from_zip_container() {
    let dir = tempdir().unwrap();
    let docx_path = dir.path().join("informe.docx");

    let file = fs::File::create(&docx_path).unwrap();
    let mut zip = ZipWriter::new(file);
    zip.start_file("docProps/core.xml", SimpleFileOptions::default())
        .unwrap();
    zip.write_all(
        br#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<cp:coreProperties xmlns:cp="http://schemas.openxmlformats.org/package/2006/metadata/core-properties"
                   xmlns:dc="http://purl.org/dc/elements/1.1/"
                   xmlns:dcterms="http://purl.org/dc/terms/">
  <dc:title>Reporte Trimestral Q4</dc:title>
  <dc:creator>Mario Alberto</dc:creator>
  <dcterms:created>2026-09-21T14:30:00Z</dcterms:created>
</cp:coreProperties>"#,
    )
    .unwrap();
    zip.finish().unwrap();

    let meta = extract_office_metadata(&docx_path).expect("extracción Office XML");
    assert_eq!(meta.title.as_deref(), Some("Reporte Trimestral Q4"));
    assert_eq!(meta.author.as_deref(), Some("Mario Alberto"));
    assert_eq!(meta.year, Some(2026));
    assert_eq!(meta.month, Some(9));
}

#[test]
fn scanner_protects_project_directories_atomically() {
    let dir = tempdir().unwrap();
    let root = dir.path();

    // Archivo suelto
    fs::write(root.join("suelto.txt"), "hola").unwrap();

    // Proyecto Rust con Cargo.toml y archivos internos
    let rust_proj = root.join("mi_crate");
    fs::create_dir_all(rust_proj.join("src")).unwrap();
    fs::write(rust_proj.join("Cargo.toml"), "[package]").unwrap();
    fs::write(rust_proj.join("src/main.rs"), "fn main() {}").unwrap();

    // Proyecto Typst con main.typ
    let typst_proj = root.join("tesis_typst");
    fs::create_dir_all(&typst_proj).unwrap();
    fs::write(typst_proj.join("main.typ"), "= Tesis").unwrap();
    fs::write(typst_proj.join("refs.bib"), "@article{a}").unwrap();

    let markers = vec!["Cargo.toml".into(), "main.typ".into()];
    let entries = LocalFileScanner::new()
        .scan(root, &markers, true, true)
        .expect("escaneo exitoso");

    assert_eq!(entries.len(), 3);
    assert!(
        entries
            .iter()
            .any(|e| e.file_name == "suelto.txt" && !e.is_project_dir)
    );
    assert!(
        entries
            .iter()
            .any(|e| e.file_name == "mi_crate" && e.is_project_dir)
    );
    assert!(
        entries
            .iter()
            .any(|e| e.file_name == "tesis_typst" && e.is_project_dir)
    );
    // Ningún archivo interno de los proyectos debe haber sido listado
    assert!(!entries.iter().any(|e| e.file_name == "main.rs"));
    assert!(!entries.iter().any(|e| e.file_name == "refs.bib"));
}

#[test]
fn sqlite_history_persists_and_marks_rollback() {
    let repo = SqliteHistoryRepository::open_in_memory().expect("SQLite en memoria");
    let batch = BatchRecord {
        id: Uuid::new_v4(),
        timestamp: chrono::Utc::now(),
        profile_id: "oficina".into(),
        root_dir: PathBuf::from("/tmp/root"),
        moves: vec![MoveRecord {
            source: PathBuf::from("/tmp/root/a.pdf"),
            destination: PathBuf::from("/tmp/root/PDF/a.pdf"),
            is_directory: false,
        }],
        rolled_back: false,
    };

    repo.save_batch(&batch).expect("guardar lote");
    let loaded = repo.get_batch(batch.id).unwrap().expect("lote existente");
    assert_eq!(loaded.moves.len(), 1);
    assert!(!loaded.rolled_back);

    repo.mark_rolled_back(batch.id).expect("marcar rollback");
    let after = repo.get_batch(batch.id).unwrap().unwrap();
    assert!(after.rolled_back);
}

#[test]
fn semver_updater_compares_versions_correctly() {
    assert!(GitHubUpdateChecker::is_newer_version("0.1.0", "v0.2.0"));
    assert!(GitHubUpdateChecker::is_newer_version("0.1.0", "1.0.0"));
    assert!(!GitHubUpdateChecker::is_newer_version("0.1.0", "v0.1.0"));
    assert!(!GitHubUpdateChecker::is_newer_version("0.2.0", "v0.1.9"));
}

#[test]
fn updater_computes_and_verifies_sha256_manifest() {
    let dir = tempdir().unwrap();
    let installer = dir.path().join("crapsort-v0.5.2-windows-x64-setup.exe");
    fs::write(&installer, b"crapsort-installer-binary-payload").unwrap();

    let digest = GitHubUpdateChecker::compute_file_sha256(&installer).expect("sha256");
    assert_eq!(digest.len(), 64);

    let manifest = format!(
        "0000000000000000000000000000000000000000000000000000000000000000  otro.zip\n{digest}  *crapsort-v0.5.2-windows-x64-setup.exe\n"
    );

    assert!(GitHubUpdateChecker::verify_sha256_manifest(
        &manifest,
        "crapsort-v0.5.2-windows-x64-setup.exe",
        &digest,
    ));
    assert!(!GitHubUpdateChecker::verify_sha256_manifest(
        &manifest,
        "crapsort-v0.5.2-windows-x64-setup.exe",
        "ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff",
    ));
    assert!(!GitHubUpdateChecker::verify_sha256_manifest(
        &manifest,
        "inexistente.exe",
        &digest,
    ));

    let prefixed_manifest = format!("{digest}  ./dist/crapsort-v0.5.2-windows-x64-setup.exe\n");
    assert!(GitHubUpdateChecker::verify_sha256_manifest(
        &prefixed_manifest,
        "crapsort-v0.5.2-windows-x64-setup.exe",
        &digest,
    ));
    assert!(!GitHubUpdateChecker::verify_sha256_manifest(
        &prefixed_manifest,
        "crapsort-v0.5.2-windows-x64-setup.exe",
        "not-a-valid-sha256",
    ));
}

#[test]
fn sqlite_metadata_cache_avoids_reextracting_unchanged_files() {
    use crapsort_domain::{ExtractorKind, FileEntry, FileMetadata, MetadataExtractor};
    use crapsort_infrastructure::CachedMetadataExtractor;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};

    struct CountingExtractor(Arc<AtomicUsize>);
    impl MetadataExtractor for CountingExtractor {
        fn extract(
            &self,
            _entry: &FileEntry,
            _kind: ExtractorKind,
            _regex: Option<&str>,
        ) -> crapsort_domain::DomainResult<FileMetadata> {
            self.0.fetch_add(1, Ordering::SeqCst);
            Ok(FileMetadata {
                title: Some("Cached Paper".into()),
                author: Some("Gauss".into()),
                year: Some(1801),
                ..Default::default()
            })
        }
    }

    let counter = Arc::new(AtomicUsize::new(0));
    let cached = CachedMetadataExtractor::open_in_memory(CountingExtractor(counter.clone()))
        .expect("cache en memoria");
    let entry = FileEntry::from_path(PathBuf::from("disquisitiones.pdf"), 1024, None);

    let first = cached
        .extract(&entry, ExtractorKind::PdfMeta, None)
        .unwrap();
    let second = cached
        .extract(&entry, ExtractorKind::PdfMeta, None)
        .unwrap();

    assert_eq!(first, second);
    assert_eq!(
        counter.load(Ordering::SeqCst),
        1,
        "El segundo escaneo debe leer de SQLite"
    );
}

#[test]
fn extracts_epub_metadata_from_container_and_opf() {
    use crapsort_infrastructure::extract_epub_metadata;

    let dir = tempdir().unwrap();
    let epub_path = dir.path().join("orgullo.epub");

    let file = fs::File::create(&epub_path).unwrap();
    let mut zip = ZipWriter::new(file);
    zip.start_file("META-INF/container.xml", SimpleFileOptions::default())
        .unwrap();
    zip.write_all(
        br#"<?xml version="1.0"?>
<container version="1.0" xmlns="urn:oasis:names:tc:opendocument:xmlns:container">
  <rootfiles>
    <rootfile full-path="OEBPS/content.opf" media-type="application/oebps-package+xml"/>
  </rootfiles>
</container>"#,
    )
    .unwrap();
    zip.start_file("OEBPS/content.opf", SimpleFileOptions::default())
        .unwrap();
    zip.write_all(
        r#"<?xml version="1.0" encoding="utf-8"?>
<package xmlns="http://www.idpf.org/2007/opf" version="3.0">
  <metadata xmlns:dc="http://purl.org/dc/elements/1.1/">
    <dc:title>Orgullo y prejuicio</dc:title>
    <dc:creator>Jane Austen</dc:creator>
    <dc:subject>Literatura Clásica</dc:subject>
  </metadata>
</package>"#
            .as_bytes(),
    )
    .unwrap();
    zip.finish().unwrap();

    let mut meta = extract_epub_metadata(&epub_path).expect("extracción EPUB");
    assert_eq!(meta.title.as_deref(), Some("Orgullo y prejuicio"));
    assert_eq!(meta.author.as_deref(), Some("Jane Austen"));
    assert_eq!(meta.classify_topic("orgullo"), "Literatura");
}

#[test]
fn auto_migrates_old_date_config_while_preserving_custom_rules() {
    use crapsort_domain::{CURRENT_SCHEMA_VERSION, ConfigRepository, ExtensionRule, ExtractorKind};
    use crapsort_infrastructure::{LocalFileScanner, TomlConfigRepository};

    let dir = tempdir().unwrap();
    let cfg_path = dir.path().join("reglas.toml");
    let repo = TomlConfigRepository::new(cfg_path.clone());

    let mut old = crapsort_domain::default_config();
    old.schema_version = 1;
    old.add_custom_rule(
        "oficina",
        ExtensionRule {
            id: "custom_mnota".into(),
            name: "Notas Custom".into(),
            extensions: vec!["mnota".into()],
            category: "MisNotas".into(),
            extractor: ExtractorKind::None,
            destination_template: "{categoria}/{nombre_original}.{ext}".into(),
            filename_regex: None,
            enabled: true,
            priority: 50,
        },
    )
    .unwrap();
    repo.save_config(&old).unwrap();

    let migrated = repo.load_config().expect("auto-migración");
    assert_eq!(migrated.schema_version, CURRENT_SCHEMA_VERSION);
    let office = migrated.profile("oficina").unwrap();
    assert!(office.find_rule_for_extension("mnota").is_some());
    assert!(!office.default_template.contains("{anio}"));

    assert!(LocalFileScanner::is_protected_system_dir(
        std::path::Path::new("C:\\Windows\\System32")
    ));
    assert!(LocalFileScanner::is_protected_system_dir(
        std::path::Path::new("\\\\?\\C:\\Windows")
    ));
    assert!(LocalFileScanner::is_protected_system_dir(
        std::path::Path::new("C:\\Users")
    ));
    assert!(LocalFileScanner::is_protected_system_dir(
        std::path::Path::new("/usr/bin")
    ));
    assert!(!LocalFileScanner::is_protected_system_dir(
        std::path::Path::new("C:\\Users\\Mario\\Downloads")
    ));

    // Ignorar descargas incompletas y archivos de metadatos del sistema operativo
    assert!(LocalFileScanner::should_ignore_file_name(
        "libro.pdf.crdownload"
    ));
    assert!(LocalFileScanner::should_ignore_file_name(
        "archivo.zip.part"
    ));
    assert!(LocalFileScanner::should_ignore_file_name("Thumbs.db"));
    assert!(LocalFileScanner::should_ignore_file_name(".DS_Store"));
    assert!(!LocalFileScanner::should_ignore_file_name(
        "Diophantine Equations.pdf"
    ));
}

#[test]
fn user_preferences_persist_dark_mode_and_options() {
    use crapsort_infrastructure::UserPreferences;

    let dir = tempdir().unwrap();
    let prefs_path = dir.path().join("preferences.toml");

    let saved = UserPreferences {
        dark_mode: true,
        last_folder: Some(PathBuf::from("C:\\Users\\Mario\\Downloads")),
        recursive: true,
        clean_filenames: true,
        detect_duplicates: false,
    };
    saved.save(&prefs_path).expect("guardar preferences.toml");

    let loaded = UserPreferences::load(&prefs_path);
    assert_eq!(loaded, saved);
}

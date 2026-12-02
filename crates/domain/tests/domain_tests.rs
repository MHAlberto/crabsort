#![allow(clippy::literal_string_with_formatting_args)]

use chrono::{TimeZone, Utc};
use crapsort_domain::{
    DomainError, ExtensionRule, ExtractorKind, FileEntry, FileMetadata, PageOrientation,
    PdfClassification, RulesConfig, default_config, extract_from_filename_regex,
    render_destination_path, sanitize_segment,
};
use std::path::PathBuf;

#[test]
fn default_config_roundtrips_toml_and_json() {
    let config = default_config();
    config.validate().expect("default_config debe ser válida");

    let toml_text = config.to_toml().expect("serialización TOML");
    let from_toml = RulesConfig::from_toml(&toml_text).expect("deserialización TOML");
    assert_eq!(config, from_toml);

    let json_text = config.to_json().expect("serialización JSON");
    let from_json = RulesConfig::from_json(&json_text).expect("deserialización JSON");
    assert_eq!(config, from_json);
}

#[test]
fn office_profile_covers_full_basic_and_advanced_taxonomy() {
    let config = default_config();
    let office = config.profile("oficina").expect("perfil oficina");

    let expected_extensions = [
        // Básicos
        "pdf", "xps", "docx", "doc", "odt", "rtf", "txt", "md", "xlsx", "xls", "ods", "csv", "tsv",
        "pptx", "ppt", "odp", "msg", "eml", "ics", "vcf", "zip", "rar", "7z", "tar", "gz",
        // Avanzados
        "typ", "tex", "bib", "epub", "djvu", "sqlite", "db", "parquet", "pbix", "twbx", "vsdx",
        "drawio", "dwg", "svg", "xml", "json", "yaml", "toml",
    ];

    for ext in expected_extensions {
        assert!(
            office.find_rule_for_extension(ext).is_some(),
            "La extensión '.{ext}' debería tener regla en el perfil oficina"
        );
    }
}

#[test]
fn supports_custom_non_existent_extensions_declaratively() {
    let mut config = default_config();
    config
        .add_custom_rule(
            "biblioteca_matematica",
            ExtensionRule {
                id: "custom_mnota".into(),
                name: "Notas Custom".into(),
                extensions: vec![".MNOTA".into(), "crap".into(), ".apunte".into()],
                category: "Apuntes_Custom".into(),
                extractor: ExtractorKind::FilenameRegex,
                destination_template: "{categoria}/{curso}/{anio} - {titulo}.{ext}".into(),
                filename_regex: Some(r"^(?P<curso>[^-_]+)-(?P<anio>\d{4})-(?P<titulo>.+)$".into()),
                enabled: true,
                priority: 50,
            },
        )
        .expect("debe aceptar extensiones arbitrarias");

    let profile = config
        .profile("biblioteca_matematica")
        .expect("perfil biblioteca_matematica");
    let rule = profile
        .find_rule_for_extension("mnota")
        .expect("regla personalizada para .mnota");
    assert_eq!(rule.category, "Apuntes_Custom");
    assert!(profile.find_rule_for_extension(".APUNTE").is_some());
    assert!(profile.find_rule_for_extension("crap").is_some());

    let entry = FileEntry::from_path(
        PathBuf::from("Topologia-2025-EspaciosMetricos.mnota"),
        128,
        None,
    );
    let meta = extract_from_filename_regex(rule.filename_regex.as_deref().unwrap(), &entry.stem)
        .expect("regex válida");
    let dest = render_destination_path(&rule.destination_template, &rule.category, &entry, &meta)
        .expect("plantilla válida");

    assert_eq!(
        dest,
        PathBuf::from("Apuntes_Custom")
            .join("Topologia")
            .join("2025 - EspaciosMetricos.mnota")
    );
}

#[test]
fn rejects_invalid_regex_in_rule() {
    let mut config = default_config();
    let err = config
        .add_custom_rule(
            "oficina",
            ExtensionRule {
                id: "broken_regex".into(),
                name: "Broken".into(),
                extensions: vec!["foo".into()],
                category: "Foo".into(),
                extractor: ExtractorKind::FilenameRegex,
                destination_template: "{categoria}/{nombre_original}.{ext}".into(),
                filename_regex: Some("(?P<unclosed".into()),
                enabled: true,
                priority: 1,
            },
        )
        .unwrap_err();

    assert!(matches!(err, DomainError::InvalidRegex { .. }));
}

#[test]
fn pdf_classification_heuristics_cover_all_types() {
    // 1. Libro / Manual (>= 80 páginas)
    let mut book = FileMetadata {
        title: Some("Principles of Mathematical Analysis".into()),
        page_count: Some(342),
        orientation: Some(PageOrientation::Portrait),
        ..Default::default()
    };
    assert_eq!(book.classify_pdf(), PdfClassification::BookOrManual);

    // 2. Artículo / Notas (LaTeX/Typst)
    let mut paper = FileMetadata {
        title: Some("On Prime Gaps".into()),
        creator: Some("Typst 0.13".into()),
        page_count: Some(14),
        orientation: Some(PageOrientation::Portrait),
        ..Default::default()
    };
    assert_eq!(paper.classify_pdf(), PdfClassification::ArticleOrNotes);

    // 3. Presentación (Beamer / landscape)
    let mut slides = FileMetadata {
        creator: Some("LaTeX with Beamer".into()),
        orientation: Some(PageOrientation::from_dimensions(720.0, 405.0)),
        page_count: Some(25),
        ..Default::default()
    };
    assert_eq!(slides.classify_pdf(), PdfClassification::Presentation);

    // 4. Factura / Recibo
    let mut invoice = FileMetadata {
        title: Some("Factura CFDI 2026-0042".into()),
        page_count: Some(2),
        ..Default::default()
    };
    assert_eq!(invoice.classify_pdf(), PdfClassification::InvoiceOrReceipt);

    // 5. Escaneado
    let mut scan = FileMetadata {
        producer: Some("NAPS2 Scanner Engine".into()),
        page_count: Some(5),
        ..Default::default()
    };
    assert_eq!(scan.classify_pdf(), PdfClassification::Scanned);
}

#[test]
fn template_rendering_for_math_library_and_office_and_sanitization() {
    let dt = Utc.with_ymd_and_hms(2025, 3, 15, 10, 0, 0).unwrap();
    let entry = FileEntry::from_path(PathBuf::from("rudin_analysis.pdf"), 4096, Some(dt));

    let mut meta = FileMetadata {
        title: Some("Real & Complex: Analysis?".into()),
        author: Some("Walter/Rudin".into()),
        year: Some(1987),
        page_count: Some(416),
        orientation: Some(PageOrientation::Portrait),
        ..Default::default()
    };
    meta.classify_pdf();

    let math_dest = render_destination_path(
        "{categoria}/{autor}/{anio} - {titulo}.{ext}",
        "{tipo_pdf}",
        &entry,
        &meta,
    )
    .expect("render biblioteca matemática");

    assert_eq!(
        math_dest,
        PathBuf::from("Libros y Manuales")
            .join("Walter_Rudin")
            .join("1987 - Real & Complex_ Analysis_.pdf")
    );

    // Override manual de categoría desde el Inspector
    meta.category_override = Some("Analisis Real".into());
    let office_dest = render_destination_path(
        "{categoria}/{anio}/{mes}/{nombre_original}.{ext}",
        "PDF",
        &entry,
        &meta,
    )
    .expect("render oficina con override");

    assert_eq!(
        office_dest,
        PathBuf::from("Analisis Real")
            .join("1987")
            .join("03")
            .join("rudin_analysis.pdf")
    );

    // Sanitización de nombres reservados en Windows y path traversal
    assert_eq!(sanitize_segment("CON"), "_CON");
    assert_eq!(sanitize_segment(".."), "Sin_Nombre");
    assert_eq!(sanitize_segment("aux.txt"), "_aux.txt");
    assert_eq!(sanitize_segment("archivo... "), "archivo");
}

#[test]
fn regex_fallback_merges_only_missing_metadata() {
    let mut existing = FileMetadata {
        title: Some("Título Embebido".into()),
        ..Default::default()
    };
    let fallback = extract_from_filename_regex(
        r"^(?P<autor>[^-]+)-(?P<anio>\d{4})-(?P<titulo>.+)$",
        "Terence Tao-2022-Analysis I",
    )
    .expect("regex válida");

    existing.merge_fallback(fallback);
    assert_eq!(existing.title.as_deref(), Some("Título Embebido"));
    assert_eq!(existing.author.as_deref(), Some("Terence Tao"));
    assert_eq!(existing.year, Some(2022));
}

#[test]
fn can_remove_custom_rule_from_profile() {
    let mut config = default_config();
    config
        .add_custom_rule(
            "oficina",
            ExtensionRule {
                id: "temp_custom".into(),
                name: "Temporal".into(),
                extensions: vec!["tmpext".into()],
                category: "Temp".into(),
                extractor: ExtractorKind::None,
                destination_template: "{categoria}/{nombre_original}.{ext}".into(),
                filename_regex: None,
                enabled: true,
                priority: 10,
            },
        )
        .unwrap();

    let office = config.profile_mut("oficina").unwrap();
    assert!(office.find_rule_for_extension("tmpext").is_some());
    assert!(office.remove_rule("temp_custom"));
    assert!(office.find_rule_for_extension("tmpext").is_none());
}

#[test]
fn universal_profile_covers_all_file_categories_and_folder_icons() {
    use crapsort_domain::FolderIconKind;

    let config = default_config();
    let universal = config.profile("universal").expect("perfil universal");

    let sample_exts = [
        "pdf", "docx", "epub", "cbz", "png", "heic", "raw", "mp3", "flac", "mp4", "mkv", "srt",
        "parquet", "ipynb", "geojson", "rs", "py", "ts", "stl", "blend", "psd", "ttf", "woff2",
        "exe", "deb", "iso", "zip", "zst",
    ];
    for ext in sample_exts {
        assert!(
            universal.find_rule_for_extension(ext).is_some(),
            "Universal debe cubrir '.{ext}'"
        );
    }

    assert_eq!(
        FolderIconKind::from_category("01_Documentos"),
        FolderIconKind::Documents
    );
    assert_eq!(
        FolderIconKind::from_category("02_Imagenes"),
        FolderIconKind::Images
    );
    assert_eq!(
        FolderIconKind::from_category("03_Audio"),
        FolderIconKind::Audio
    );
    assert_eq!(
        FolderIconKind::from_category("04_Video"),
        FolderIconKind::Video
    );
    assert_eq!(
        FolderIconKind::from_category("06_Codigo_y_Scripts"),
        FolderIconKind::Code
    );
    assert_eq!(
        FolderIconKind::from_category("07_Diseno_y_3D"),
        FolderIconKind::Design3D
    );
    assert_eq!(
        FolderIconKind::from_category("10_Comprimidos"),
        FolderIconKind::Archives
    );
}

#[test]
fn physics_science_and_creative_profiles_and_depth_cloning_work() {
    use crapsort_domain::FolderDepthPreset;

    let config = default_config();
    let physics = config
        .profile("fisica_ciencias")
        .expect("perfil fisica_ciencias");
    assert!(physics.find_rule_for_extension("fits").is_some());
    assert!(physics.find_rule_for_extension("h5").is_some());
    assert!(physics.find_rule_for_extension("ipynb").is_some());
    assert!(physics.find_rule_for_extension("jl").is_some());

    let creative = config
        .profile("creativos_multimedia")
        .expect("perfil creativos_multimedia");
    assert!(creative.find_rule_for_extension("dng").is_some());
    assert!(creative.find_rule_for_extension("blend").is_some());
    assert!(creative.find_rule_for_extension("woff2").is_some());

    let mut cloned = physics.clone_as("mi_lab", "Mi Laboratorio");
    cloned.apply_depth_preset(FolderDepthPreset::Flat);
    assert_eq!(cloned.id, "mi_lab");
    assert!(
        cloned
            .rules
            .iter()
            .all(|r| r.destination_template == "{categoria}/{nombre_original}.{ext}")
    );
}

#[test]
fn classifies_topics_without_dates_and_falls_back_to_otros() {
    let cases = [
        ("Diophantine Equations (L.J. Mordell)", "Matematicas"),
        ("Computer Systems A Programmers Perspective", "Programacion"),
        (
            "A History of Portugal and the Portuguese Empire",
            "Historia",
        ),
        ("Macroeconomics (Olivier Blanchard)", "Economia y Politica"),
        ("Enciclopedia Visual de la Ecología", "Ciencias"),
        ("Orgullo y prejuicio (Jane Austen)", "Literatura"),
        ("New HSK Course 1", "Idiomas y Redaccion"),
        ("QUI MORITURUS TE SALUTAT", "Otros"),
    ];

    for (name, expected) in cases {
        let mut meta = FileMetadata::default();
        let topic = meta.classify_topic(name);
        assert_eq!(topic, expected, "Tema incorrecto para '{name}'");
    }
}

#[test]
fn cleans_noisy_download_suffixes_from_filenames() {
    use crapsort_domain::clean_download_stem;

    assert_eq!(
        clean_download_stem("Ana Karenina (Tolstoi Leon) (z-library.sk, 1lib.sk, z-lib.sk)"),
        "Ana Karenina (Tolstoi Leon)"
    );
    assert_eq!(
        clean_download_stem("Differential Geometry (Z-Library) "),
        "Differential Geometry"
    );
    assert_eq!(
        clean_download_stem("Linear Algebra (b-ok.org) [dokumen.pub]"),
        "Linear Algebra [dokumen.pub]"
    );
    assert_eq!(
        clean_download_stem("Calculo (dokumen.pub) (PDFDrive)"),
        "Calculo"
    );
}

#[test]
fn neutralizes_path_traversal_and_reserved_names_in_metadata() {
    let entry = FileEntry::from_path(PathBuf::from("normal.pdf"), 1024, None);
    let meta = FileMetadata {
        author: Some("../../etc/passwd".into()),
        title: Some("CON".into()),
        category_override: Some("..\\Windows\\System32".into()),
        ..Default::default()
    };

    let dest = render_destination_path("{categoria}/{autor}/{titulo}.{ext}", "PDF", &entry, &meta)
        .expect("plantilla sanitizada");

    for comp in dest.components() {
        assert_ne!(
            comp,
            std::path::Component::ParentDir,
            "Nunca debe emitir '..' en la ruta destino: {dest:?}"
        );
    }
    assert!(
        dest.to_string_lossy().contains("_CON.pdf"),
        "Debe prefijar nombres reservados de Windows: {dest:?}"
    );
}

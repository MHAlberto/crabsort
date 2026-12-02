#![allow(clippy::literal_string_with_formatting_args)]

use crate::rules::{
    DEFAULT_PROJECT_MARKERS, ExtensionRule, ExtractorKind, Profile, ProfileMode, RulesConfig,
};

fn default_markers() -> Vec<String> {
    DEFAULT_PROJECT_MARKERS
        .iter()
        .map(|m| (*m).to_string())
        .collect()
}

struct RuleSpec<'a> {
    id: &'a str,
    name: &'a str,
    extensions: &'a [&'a str],
    category: &'a str,
    extractor: ExtractorKind,
    template: &'a str,
    regex: Option<&'a str>,
    priority: i32,
}

fn rule(spec: RuleSpec<'_>) -> ExtensionRule {
    ExtensionRule {
        id: spec.id.to_string(),
        name: spec.name.to_string(),
        extensions: spec.extensions.iter().map(|e| (*e).to_string()).collect(),
        category: spec.category.to_string(),
        extractor: spec.extractor,
        destination_template: spec.template.to_string(),
        filename_regex: spec.regex.map(ToString::to_string),
        enabled: true,
        priority: spec.priority,
    }
}

/// Versión actual del esquema de presets declarativos (`reglas.toml`).
/// Incrementar este valor dispara la migración automática de perfiles base sin borrar reglas custom.
pub const CURRENT_SCHEMA_VERSION: u32 = 6;

/// Genera la configuración declarativa inicial (`reglas.toml` por defecto) enfocada en
/// clasificación temática real por metadatos (`PDF/{tema}/`, `EPUB/{tema}/`, `Office/Word/`,
/// `Office/Excel/`, `Office/PowerPoint/`, etc.) — sin fechas ni años innecesarios.
pub fn default_config() -> RulesConfig {
    RulesConfig {
        schema_version: CURRENT_SCHEMA_VERSION,
        active_profile_id: "universal".to_string(),
        profiles: vec![
            universal_profile(),
            oficina_profile(),
            biblioteca_matematica_profile(),
            fisica_ciencias_profile(),
            creativos_multimedia_profile(),
            descargas_profile(),
            proyectos_profile(),
        ],
    }
}

/// Perfil principal: Todo (Universal) — clasifica PDFs y EPUBs por tema usando metadatos
/// (`PDF/Matematicas/`, `PDF/Programacion/`, `PDF/Historia/`, `PDF/Otros/`, `EPUB/Literatura/`, ...)
/// y agrupa Office en `Office/Word/`, `Office/Excel/`, `Office/PowerPoint/`. Cero fechas.
pub fn universal_profile() -> Profile {
    let flat = "{categoria}/{nombre_original}.{ext}";
    let by_topic = "{categoria}/{tema}/{nombre_original}.{ext}";

    Profile {
        id: "universal".to_string(),
        name: "Biblioteca y Descargas".to_string(),
        description: "Ordena PDF y EPUB por tema (Matemáticas, Historia, Programación, Literatura, Otros), Office (Word/Excel/PowerPoint) y demás archivos.".to_string(),
        mode: ProfileMode::Basic,
        default_template: flat.to_string(),
        project_markers: default_markers(),
        protect_projects: true,
        apply_folder_icons: false,
        project_template: "Proyectos/{nombre_original}".to_string(),
        rules: vec![
            rule(RuleSpec {
                id: "uni_pdf",
                name: "PDF por tema",
                extensions: &["pdf", "xps"],
                category: "PDF",
                extractor: ExtractorKind::PdfMeta,
                template: by_topic,
                regex: None,
                priority: 25,
            }),
            rule(RuleSpec {
                id: "uni_epub",
                name: "EPUB y Libros por tema",
                extensions: &["epub", "mobi", "azw3", "djvu", "cbz", "cbr"],
                category: "EPUB",
                extractor: ExtractorKind::EpubMeta,
                template: by_topic,
                regex: None,
                priority: 24,
            }),
            rule(RuleSpec {
                id: "uni_word",
                name: "Office — Word",
                extensions: &["docx", "doc", "odt", "rtf", "pages"],
                category: "Word",
                extractor: ExtractorKind::OfficeXml,
                template: "Office/Word/{nombre_original}.{ext}",
                regex: None,
                priority: 22,
            }),
            rule(RuleSpec {
                id: "uni_excel",
                name: "Office — Excel",
                extensions: &["xlsx", "xls", "ods", "csv", "tsv", "numbers"],
                category: "Excel",
                extractor: ExtractorKind::OfficeXml,
                template: "Office/Excel/{nombre_original}.{ext}",
                regex: None,
                priority: 22,
            }),
            rule(RuleSpec {
                id: "uni_ppt",
                name: "Office — PowerPoint",
                extensions: &["pptx", "ppt", "odp", "key"],
                category: "PowerPoint",
                extractor: ExtractorKind::OfficeXml,
                template: "Office/PowerPoint/{nombre_original}.{ext}",
                regex: None,
                priority: 22,
            }),
            rule(RuleSpec {
                id: "uni_notes",
                name: "Notas y Texto",
                extensions: &["txt", "md", "typ", "tex", "bib", "msg", "eml", "ics", "vcf"],
                category: "Notas y Texto",
                extractor: ExtractorKind::None,
                template: flat,
                regex: None,
                priority: 18,
            }),
            rule(RuleSpec {
                id: "uni_images",
                name: "Imágenes",
                extensions: &[
                    "png", "jpg", "jpeg", "webp", "gif", "bmp", "tif", "tiff", "avif", "heic",
                    "ico", "svg", "raw", "cr2", "nef", "arw", "dng",
                ],
                category: "Imagenes",
                extractor: ExtractorKind::None,
                template: flat,
                regex: None,
                priority: 16,
            }),
            rule(RuleSpec {
                id: "uni_audio",
                name: "Audio",
                extensions: &[
                    "mp3", "flac", "wav", "ogg", "m4a", "aac", "opus", "wma", "mid", "midi",
                ],
                category: "Audio",
                extractor: ExtractorKind::None,
                template: flat,
                regex: None,
                priority: 15,
            }),
            rule(RuleSpec {
                id: "uni_video",
                name: "Video",
                extensions: &[
                    "mp4", "mkv", "avi", "mov", "webm", "wmv", "flv", "m4v", "srt", "vtt", "ass",
                ],
                category: "Video",
                extractor: ExtractorKind::None,
                template: flat,
                regex: None,
                priority: 15,
            }),
            rule(RuleSpec {
                id: "uni_data_bi",
                name: "Datos y BI",
                extensions: &[
                    "sqlite", "db", "parquet", "feather", "arrow", "pbix", "twbx", "ipynb", "h5",
                    "hdf5", "nc", "mat", "sav", "dta", "geojson", "shp", "kml", "gpx", "xml",
                    "json", "yaml", "yml", "toml",
                ],
                category: "Datos y BI",
                extractor: ExtractorKind::None,
                template: flat,
                regex: None,
                priority: 14,
            }),
            rule(RuleSpec {
                id: "uni_code",
                name: "Código",
                extensions: &[
                    "rs", "py", "js", "ts", "tsx", "jsx", "c", "cpp", "cc", "h", "hpp", "go",
                    "java", "kt", "cs", "sh", "ps1", "bat", "sql", "html", "css", "lua", "r", "jl",
                ],
                category: "Codigo",
                extractor: ExtractorKind::None,
                template: flat,
                regex: None,
                priority: 14,
            }),
            rule(RuleSpec {
                id: "uni_design_3d",
                name: "Diseño y 3D",
                extensions: &[
                    "psd", "ai", "xcf", "fig", "vsdx", "drawio", "dwg", "dxf", "stl", "obj", "fbx",
                    "glb", "gltf", "blend", "step", "stp", "iges",
                ],
                category: "Diseno y 3D",
                extractor: ExtractorKind::None,
                template: flat,
                regex: None,
                priority: 14,
            }),
            rule(RuleSpec {
                id: "uni_fonts",
                name: "Fuentes",
                extensions: &["ttf", "otf", "woff", "woff2"],
                category: "Fuentes",
                extractor: ExtractorKind::None,
                template: flat,
                regex: None,
                priority: 12,
            }),
            rule(RuleSpec {
                id: "uni_packages",
                name: "Instaladores",
                extensions: &[
                    "exe", "msi", "msix", "deb", "rpm", "appimage", "dmg", "pkg", "iso", "img",
                    "apk",
                ],
                category: "Instaladores",
                extractor: ExtractorKind::None,
                template: flat,
                regex: None,
                priority: 12,
            }),
            rule(RuleSpec {
                id: "uni_archives",
                name: "Comprimidos",
                extensions: &["zip", "rar", "7z", "tar", "gz", "xz", "bz2", "zst"],
                category: "Comprimidos",
                extractor: ExtractorKind::None,
                template: flat,
                regex: None,
                priority: 10,
            }),
        ],
    }
}

/// Perfil: Oficina — `Office/Word/`, `Office/Excel/`, `Office/PowerPoint/`, `PDF/{tema}/`, `Comprimidos/`, etc.
pub fn oficina_profile() -> Profile {
    let flat = "{categoria}/{nombre_original}.{ext}";

    Profile {
        id: "oficina".to_string(),
        name: "Oficina".to_string(),
        description:
            "Agrupa Office (Word, Excel, PowerPoint), PDF por tema, Comprimidos y Datos sin fechas."
                .to_string(),
        mode: ProfileMode::Basic,
        default_template: flat.to_string(),
        project_markers: default_markers(),
        protect_projects: true,
        apply_folder_icons: false,
        project_template: "Proyectos/{nombre_original}".to_string(),
        rules: vec![
            rule(RuleSpec {
                id: "office_pdf",
                name: "PDF por tema",
                extensions: &["pdf", "xps"],
                category: "PDF",
                extractor: ExtractorKind::PdfMeta,
                template: "PDF/{tema}/{nombre_original}.{ext}",
                regex: None,
                priority: 20,
            }),
            rule(RuleSpec {
                id: "office_word",
                name: "Office — Word",
                extensions: &["docx", "doc", "odt", "rtf", "pages"],
                category: "Word",
                extractor: ExtractorKind::OfficeXml,
                template: "Office/Word/{nombre_original}.{ext}",
                regex: None,
                priority: 18,
            }),
            rule(RuleSpec {
                id: "office_excel",
                name: "Office — Excel",
                extensions: &["xlsx", "xls", "ods", "csv", "tsv", "numbers"],
                category: "Excel",
                extractor: ExtractorKind::OfficeXml,
                template: "Office/Excel/{nombre_original}.{ext}",
                regex: None,
                priority: 18,
            }),
            rule(RuleSpec {
                id: "office_ppt",
                name: "Office — PowerPoint",
                extensions: &["pptx", "ppt", "odp", "key"],
                category: "PowerPoint",
                extractor: ExtractorKind::OfficeXml,
                template: "Office/PowerPoint/{nombre_original}.{ext}",
                regex: None,
                priority: 18,
            }),
            rule(RuleSpec {
                id: "office_text",
                name: "Texto y Notas",
                extensions: &["txt", "md"],
                category: "Texto",
                extractor: ExtractorKind::None,
                template: flat,
                regex: None,
                priority: 12,
            }),
            rule(RuleSpec {
                id: "office_mail",
                name: "Correo y Contactos",
                extensions: &["msg", "eml", "ics", "vcf"],
                category: "Correo y Contactos",
                extractor: ExtractorKind::None,
                template: flat,
                regex: None,
                priority: 12,
            }),
            rule(RuleSpec {
                id: "office_archives",
                name: "Comprimidos",
                extensions: &["zip", "rar", "7z", "tar", "gz", "xz", "zst"],
                category: "Comprimidos",
                extractor: ExtractorKind::None,
                template: flat,
                regex: None,
                priority: 10,
            }),
            rule(RuleSpec {
                id: "adv_publishing",
                name: "Publicación y Libros",
                extensions: &["typ", "tex", "bib", "epub", "djvu"],
                category: "Publicacion y Libros",
                extractor: ExtractorKind::EpubMeta,
                template: flat,
                regex: None,
                priority: 12,
            }),
            rule(RuleSpec {
                id: "adv_data_bi",
                name: "Datos y BI",
                extensions: &["sqlite", "db", "parquet", "pbix", "twbx"],
                category: "Datos y BI",
                extractor: ExtractorKind::None,
                template: flat,
                regex: None,
                priority: 12,
            }),
            rule(RuleSpec {
                id: "adv_diagrams_cad",
                name: "Diagramas y CAD",
                extensions: &["vsdx", "drawio", "dwg", "svg"],
                category: "Diagramas y CAD",
                extractor: ExtractorKind::None,
                template: flat,
                regex: None,
                priority: 12,
            }),
            rule(RuleSpec {
                id: "adv_structured_data",
                name: "Datos Estructurados",
                extensions: &["xml", "json", "yaml", "yml", "toml"],
                category: "Datos Estructurados",
                extractor: ExtractorKind::None,
                template: flat,
                regex: None,
                priority: 10,
            }),
        ],
    }
}

/// Perfil: Biblioteca Matemática (libros, papers, presentaciones Beamer y apuntes sin fechas).
pub fn biblioteca_matematica_profile() -> Profile {
    Profile {
        id: "biblioteca_matematica".to_string(),
        name: "Biblioteca Matemática".to_string(),
        description:
            "Organiza PDFs y EPUBs académicos por tema y tipo (Libros, Artículos, Presentaciones)."
                .to_string(),
        mode: ProfileMode::Basic,
        default_template: "{categoria}/{tema}/{nombre_original}.{ext}".to_string(),
        project_markers: default_markers(),
        protect_projects: true,
        apply_folder_icons: false,
        project_template: "Proyectos/{nombre_original}".to_string(),
        rules: vec![
            rule(RuleSpec {
                id: "math_pdf",
                name: "PDF Académicos",
                extensions: &["pdf", "xps"],
                category: "{tipo_pdf}",
                extractor: ExtractorKind::PdfMeta,
                template: "{categoria}/{tema}/{nombre_original}.{ext}",
                regex: None,
                priority: 20,
            }),
            rule(RuleSpec {
                id: "math_pub",
                name: "Publicación y Libros",
                extensions: &["typ", "tex", "bib", "epub", "djvu", "mobi", "azw3"],
                category: "Libros y Fuentes",
                extractor: ExtractorKind::EpubMeta,
                template: "{categoria}/{tema}/{nombre_original}.{ext}",
                regex: None,
                priority: 15,
            }),
            rule(RuleSpec {
                id: "math_notes",
                name: "Notas",
                extensions: &["md", "txt", "rtf", "docx", "odt", "ipynb"],
                category: "Notas",
                extractor: ExtractorKind::OfficeXml,
                template: "{categoria}/{nombre_original}.{ext}",
                regex: None,
                priority: 10,
            }),
        ],
    }
}

/// Perfil: Física y Ciencias.
pub fn fisica_ciencias_profile() -> Profile {
    let flat = "{categoria}/{nombre_original}.{ext}";

    Profile {
        id: "fisica_ciencias".to_string(),
        name: "Física y Ciencias".to_string(),
        description: "Separa papers por tema, datasets (.fits, .h5, .nc), notebooks y gráficas."
            .to_string(),
        mode: ProfileMode::Basic,
        default_template: flat.to_string(),
        project_markers: default_markers(),
        protect_projects: true,
        apply_folder_icons: false,
        project_template: "Proyectos/{nombre_original}".to_string(),
        rules: vec![
            rule(RuleSpec {
                id: "sci_papers",
                name: "Papers y Libros",
                extensions: &["pdf", "djvu", "epub"],
                category: "Papers",
                extractor: ExtractorKind::PdfMeta,
                template: "Papers/{tema}/{nombre_original}.{ext}",
                regex: None,
                priority: 25,
            }),
            rule(RuleSpec {
                id: "sci_datasets",
                name: "Datasets",
                extensions: &[
                    "fits", "fit", "h5", "hdf5", "nc", "cdf", "mat", "dat", "csv", "tsv",
                    "parquet", "feather", "arrow", "root", "vtk", "vtu", "sav", "dta", "geojson",
                ],
                category: "Datasets",
                extractor: ExtractorKind::None,
                template: flat,
                regex: None,
                priority: 20,
            }),
            rule(RuleSpec {
                id: "sci_notebooks",
                name: "Notebooks y Código",
                extensions: &[
                    "ipynb", "py", "jl", "r", "m", "f90", "f95", "c", "cpp", "rs",
                ],
                category: "Notebooks y Codigo",
                extractor: ExtractorKind::None,
                template: flat,
                regex: None,
                priority: 18,
            }),
            rule(RuleSpec {
                id: "sci_manuscripts",
                name: "Manuscritos",
                extensions: &["tex", "typ", "bib", "cls", "sty", "docx", "md", "org"],
                category: "Manuscritos",
                extractor: ExtractorKind::OfficeXml,
                template: flat,
                regex: None,
                priority: 15,
            }),
            rule(RuleSpec {
                id: "sci_figures",
                name: "Gráficas",
                extensions: &["svg", "eps", "ps", "png", "tiff", "tif", "jpg", "webp"],
                category: "Graficas",
                extractor: ExtractorKind::None,
                template: flat,
                regex: None,
                priority: 12,
            }),
        ],
    }
}

/// Perfil: Creativos y Multimedia.
pub fn creativos_multimedia_profile() -> Profile {
    let flat = "{categoria}/{nombre_original}.{ext}";

    Profile {
        id: "creativos_multimedia".to_string(),
        name: "Creativos y Multimedia".to_string(),
        description: "Organiza fotografía RAW, diseño, video, audio, 3D y tipografías.".to_string(),
        mode: ProfileMode::Basic,
        default_template: flat.to_string(),
        project_markers: default_markers(),
        protect_projects: true,
        apply_folder_icons: false,
        project_template: "Proyectos/{nombre_original}".to_string(),
        rules: vec![
            rule(RuleSpec {
                id: "crea_raw",
                name: "Fotografía",
                extensions: &[
                    "raw", "cr2", "nef", "arw", "dng", "png", "jpg", "jpeg", "webp", "heic",
                    "avif", "tiff",
                ],
                category: "Fotografia",
                extractor: ExtractorKind::None,
                template: flat,
                regex: None,
                priority: 20,
            }),
            rule(RuleSpec {
                id: "crea_design",
                name: "Diseño",
                extensions: &[
                    "psd", "ai", "xcf", "fig", "svg", "eps", "indd", "afdesign", "afphoto",
                ],
                category: "Diseno",
                extractor: ExtractorKind::None,
                template: flat,
                regex: None,
                priority: 18,
            }),
            rule(RuleSpec {
                id: "crea_video",
                name: "Video",
                extensions: &[
                    "mp4", "mov", "mkv", "webm", "avi", "prores", "srt", "vtt", "ass",
                ],
                category: "Video",
                extractor: ExtractorKind::None,
                template: flat,
                regex: None,
                priority: 16,
            }),
            rule(RuleSpec {
                id: "crea_audio",
                name: "Audio",
                extensions: &[
                    "wav", "flac", "mp3", "m4a", "ogg", "aac", "opus", "mid", "midi",
                ],
                category: "Audio",
                extractor: ExtractorKind::None,
                template: flat,
                regex: None,
                priority: 15,
            }),
            rule(RuleSpec {
                id: "crea_3d",
                name: "3D y CAD",
                extensions: &[
                    "blend", "fbx", "glb", "gltf", "obj", "stl", "step", "stp", "dwg", "dxf",
                ],
                category: "3D y CAD",
                extractor: ExtractorKind::None,
                template: flat,
                regex: None,
                priority: 14,
            }),
            rule(RuleSpec {
                id: "crea_fonts",
                name: "Fuentes",
                extensions: &["ttf", "otf", "woff", "woff2"],
                category: "Fuentes",
                extractor: ExtractorKind::None,
                template: flat,
                regex: None,
                priority: 12,
            }),
        ],
    }
}

/// Perfil: Descargas rápidas (1 nivel plano sin subcarpetas de tema).
pub fn descargas_profile() -> Profile {
    let flat = "{categoria}/{nombre_original}.{ext}";

    Profile {
        id: "descargas".to_string(),
        name: "Descargas (1 nivel)".to_string(),
        description:
            "Todo en carpetas simples de un solo nivel: PDF, EPUB, Office, Imágenes, Comprimidos."
                .to_string(),
        mode: ProfileMode::Basic,
        default_template: flat.to_string(),
        project_markers: default_markers(),
        protect_projects: true,
        apply_folder_icons: false,
        project_template: "Proyectos/{nombre_original}".to_string(),
        rules: vec![
            rule(RuleSpec {
                id: "dl_pdf",
                name: "PDF",
                extensions: &["pdf", "xps"],
                category: "PDF",
                extractor: ExtractorKind::PdfMeta,
                template: flat,
                regex: None,
                priority: 16,
            }),
            rule(RuleSpec {
                id: "dl_epub",
                name: "EPUB y Libros",
                extensions: &["epub", "mobi", "azw3", "djvu", "cbz", "cbr"],
                category: "EPUB",
                extractor: ExtractorKind::EpubMeta,
                template: flat,
                regex: None,
                priority: 15,
            }),
            rule(RuleSpec {
                id: "dl_office",
                name: "Office",
                extensions: &["docx", "doc", "odt", "xlsx", "xls", "csv", "pptx", "ppt"],
                category: "Office",
                extractor: ExtractorKind::OfficeXml,
                template: flat,
                regex: None,
                priority: 14,
            }),
            rule(RuleSpec {
                id: "dl_installers",
                name: "Instaladores",
                extensions: &["msi", "exe", "deb", "appimage", "iso", "dmg", "apk"],
                category: "Instaladores",
                extractor: ExtractorKind::None,
                template: flat,
                regex: None,
                priority: 10,
            }),
            rule(RuleSpec {
                id: "dl_archives",
                name: "Comprimidos",
                extensions: &["zip", "rar", "7z", "tar", "gz", "xz", "zst"],
                category: "Comprimidos",
                extractor: ExtractorKind::None,
                template: flat,
                regex: None,
                priority: 10,
            }),
            rule(RuleSpec {
                id: "dl_media",
                name: "Imágenes",
                extensions: &[
                    "png", "jpg", "jpeg", "webp", "svg", "gif", "heic", "avif", "ico",
                ],
                category: "Imagenes",
                extractor: ExtractorKind::None,
                template: flat,
                regex: None,
                priority: 8,
            }),
            rule(RuleSpec {
                id: "dl_audio_video",
                name: "Multimedia",
                extensions: &[
                    "mp3", "flac", "wav", "m4a", "ogg", "mp4", "mkv", "mov", "webm", "avi",
                ],
                category: "Multimedia",
                extractor: ExtractorKind::None,
                template: flat,
                regex: None,
                priority: 8,
            }),
        ],
    }
}

/// Perfil: Proyectos.
pub fn proyectos_profile() -> Profile {
    let flat = "{categoria}/{nombre_original}.{ext}";

    Profile {
        id: "proyectos".to_string(),
        name: "Proyectos".to_string(),
        description:
            "Agrupa repositorios (.git, Cargo.toml, package.json, main.typ) sin desarmarlos."
                .to_string(),
        mode: ProfileMode::Basic,
        default_template: flat.to_string(),
        project_markers: default_markers(),
        protect_projects: true,
        apply_folder_icons: false,
        project_template: "Proyectos/{nombre_original}".to_string(),
        rules: vec![
            rule(RuleSpec {
                id: "proj_configs",
                name: "Configuraciones",
                extensions: &["toml", "yaml", "yml", "json", "xml"],
                category: "Configuraciones",
                extractor: ExtractorKind::None,
                template: flat,
                regex: None,
                priority: 10,
            }),
            rule(RuleSpec {
                id: "proj_docs",
                name: "Documentación",
                extensions: &["pdf", "md", "typ", "tex"],
                category: "Documentacion",
                extractor: ExtractorKind::PdfMeta,
                template: flat,
                regex: None,
                priority: 10,
            }),
        ],
    }
}

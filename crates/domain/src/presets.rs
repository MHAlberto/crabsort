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

/// Genera la configuración declarativa inicial (`reglas.toml` por defecto) con perfiles
/// para TODOS los tipos de archivo, oficina, biblioteca matemática, descargas y proyectos.
///
/// Nota arquitectónica: el motor no hardcodea extensiones; este generador únicamente produce
/// un `RulesConfig` editable y persistible por el usuario.
pub fn default_config() -> RulesConfig {
    RulesConfig {
        schema_version: 2,
        active_profile_id: "universal".to_string(),
        profiles: vec![
            universal_profile(),
            biblioteca_matematica_profile(),
            oficina_profile(),
            descargas_profile(),
            proyectos_profile(),
        ],
    }
}

/// Perfil v0.2: Universal — organiza TODOS los tipos de archivo en carpetas numeradas limpias
/// con soporte para iconos nativos de carpeta en Windows y Linux.
pub fn universal_profile() -> Profile {
    let std_template = "{categoria}/{anio}/{nombre_original}.{ext}";
    let date_regex = Some(r"(?P<anio>(?:19|20)\d{2})[-_]?(?P<mes>0[1-9]|1[0-2])");

    Profile {
        id: "universal".to_string(),
        name: "Universal (Todos los archivos)".to_string(),
        description: "Organiza documentos, imágenes, audio, video, datos, código, 3D, fuentes, instaladores y comprimidos en carpetas numeradas con iconos.".to_string(),
        mode: ProfileMode::Basic,
        default_template: std_template.to_string(),
        project_markers: default_markers(),
        protect_projects: true,
        apply_folder_icons: true,
        project_template: "00_Proyectos/{nombre_original}".to_string(),
        rules: vec![
            rule(RuleSpec {
                id: "uni_pdf",
                name: "PDF y Libros Electrónicos",
                extensions: &["pdf", "xps", "epub", "djvu", "mobi", "azw3", "cbz", "cbr"],
                category: "01_Documentos",
                extractor: ExtractorKind::PdfMeta,
                template: "{categoria}/{tipo_pdf}/{anio}/{nombre_original}.{ext}",
                regex: date_regex,
                priority: 25,
            }),
            rule(RuleSpec {
                id: "uni_office_xml",
                name: "Documentos Office XML",
                extensions: &["docx", "xlsx", "pptx"],
                category: "01_Documentos",
                extractor: ExtractorKind::OfficeXml,
                template: "{categoria}/Office/{anio}/{mes}/{nombre_original}.{ext}",
                regex: date_regex,
                priority: 22,
            }),
            rule(RuleSpec {
                id: "uni_docs_text",
                name: "Documentos, Publicación y Correo",
                extensions: &[
                    "doc", "odt", "rtf", "txt", "md", "xls", "ods", "csv", "tsv", "ppt", "odp",
                    "pages", "numbers", "key", "typ", "tex", "bib", "msg", "eml", "ics", "vcf",
                ],
                category: "01_Documentos",
                extractor: ExtractorKind::FilenameRegex,
                template: "{categoria}/Texto_y_Notas/{anio}/{nombre_original}.{ext}",
                regex: date_regex,
                priority: 18,
            }),
            rule(RuleSpec {
                id: "uni_images",
                name: "Imágenes, Fotos y RAW",
                extensions: &[
                    "png", "jpg", "jpeg", "webp", "gif", "bmp", "tif", "tiff", "avif", "heic",
                    "ico", "svg", "raw", "cr2", "nef", "arw", "dng",
                ],
                category: "02_Imagenes",
                extractor: ExtractorKind::FilenameRegex,
                template: "{categoria}/{anio}/{mes}/{nombre_original}.{ext}",
                regex: date_regex,
                priority: 16,
            }),
            rule(RuleSpec {
                id: "uni_audio",
                name: "Audio y Música",
                extensions: &[
                    "mp3", "flac", "wav", "ogg", "m4a", "aac", "opus", "wma", "mid", "midi",
                ],
                category: "03_Audio",
                extractor: ExtractorKind::None,
                template: std_template,
                regex: None,
                priority: 15,
            }),
            rule(RuleSpec {
                id: "uni_video",
                name: "Video y Subtítulos",
                extensions: &[
                    "mp4", "mkv", "avi", "mov", "webm", "wmv", "flv", "m4v", "srt", "vtt", "ass",
                ],
                category: "04_Video",
                extractor: ExtractorKind::None,
                template: std_template,
                regex: None,
                priority: 15,
            }),
            rule(RuleSpec {
                id: "uni_data_bi",
                name: "Datos, BI, Notebooks y GIS",
                extensions: &[
                    "sqlite", "db", "parquet", "feather", "arrow", "pbix", "twbx", "ipynb", "h5",
                    "hdf5", "nc", "mat", "sav", "dta", "geojson", "shp", "kml", "gpx", "xml",
                    "json", "yaml", "yml", "toml",
                ],
                category: "05_Datos_y_BI",
                extractor: ExtractorKind::None,
                template: std_template,
                regex: None,
                priority: 14,
            }),
            rule(RuleSpec {
                id: "uni_code",
                name: "Código y Scripts Sueltos",
                extensions: &[
                    "rs", "py", "js", "ts", "tsx", "jsx", "c", "cpp", "cc", "h", "hpp", "go",
                    "java", "kt", "cs", "sh", "ps1", "bat", "sql", "html", "css", "lua", "r", "jl",
                ],
                category: "06_Codigo_y_Scripts",
                extractor: ExtractorKind::None,
                template: "{categoria}/{ext}/{nombre_original}.{ext}",
                regex: None,
                priority: 14,
            }),
            rule(RuleSpec {
                id: "uni_design_3d",
                name: "Diseño, Diagramas, 3D y CAD",
                extensions: &[
                    "psd", "ai", "xcf", "fig", "vsdx", "drawio", "dwg", "dxf", "stl", "obj", "fbx",
                    "glb", "gltf", "blend", "step", "stp", "iges",
                ],
                category: "07_Diseno_y_3D",
                extractor: ExtractorKind::None,
                template: std_template,
                regex: None,
                priority: 14,
            }),
            rule(RuleSpec {
                id: "uni_fonts",
                name: "Fuentes Tipográficas",
                extensions: &["ttf", "otf", "woff", "woff2"],
                category: "08_Fuentes",
                extractor: ExtractorKind::None,
                template: "{categoria}/{nombre_original}.{ext}",
                regex: None,
                priority: 12,
            }),
            rule(RuleSpec {
                id: "uni_packages",
                name: "Instaladores e Imágenes de Disco",
                extensions: &[
                    "exe", "msi", "msix", "deb", "rpm", "appimage", "dmg", "pkg", "iso", "img",
                    "apk",
                ],
                category: "09_Paquetes_e_Instaladores",
                extractor: ExtractorKind::None,
                template: std_template,
                regex: None,
                priority: 12,
            }),
            rule(RuleSpec {
                id: "uni_archives",
                name: "Archivos Comprimidos",
                extensions: &["zip", "rar", "7z", "tar", "gz", "xz", "bz2", "zst"],
                category: "10_Comprimidos",
                extractor: ExtractorKind::None,
                template: std_template,
                regex: None,
                priority: 10,
            }),
        ],
    }
}

/// Perfil: Biblioteca Matemática (libros, papers, apuntes LaTeX/Typst, ebooks).
pub fn biblioteca_matematica_profile() -> Profile {
    let math_regex = Some(r"^(?P<autor>[^-_]+?)\s*[-_]\s*(?P<anio>\d{4})\s*[-_]\s*(?P<titulo>.+)$");

    Profile {
        id: "biblioteca_matematica".to_string(),
        name: "Biblioteca Matemática".to_string(),
        description: "Organiza libros, papers, notas LaTeX/Typst y ebooks usando metadatos y clasificación PDF.".to_string(),
        mode: ProfileMode::Basic,
        default_template: "{categoria}/{autor}/{anio} - {titulo}.{ext}".to_string(),
        project_markers: default_markers(),
        protect_projects: true,
        apply_folder_icons: true,
        project_template: "Proyectos/{nombre_original}".to_string(),
        rules: vec![
            rule(RuleSpec {
                id: "math_pdf",
                name: "PDF Académicos y Libros",
                extensions: &["pdf", "xps"],
                category: "{tipo_pdf}",
                extractor: ExtractorKind::PdfMeta,
                template: "{categoria}/{autor}/{anio} - {titulo}.{ext}",
                regex: math_regex,
                priority: 20,
            }),
            rule(RuleSpec {
                id: "math_pub",
                name: "Publicación y Matemáticas",
                extensions: &["typ", "tex", "bib", "epub", "djvu", "mobi", "azw3"],
                category: "Publicacion_Matematicas",
                extractor: ExtractorKind::FilenameRegex,
                template: "{categoria}/{autor}/{anio} - {titulo}.{ext}",
                regex: math_regex,
                priority: 15,
            }),
            rule(RuleSpec {
                id: "math_notes",
                name: "Notas y Markdown",
                extensions: &["md", "txt", "rtf", "docx", "odt", "ipynb"],
                category: "Notas",
                extractor: ExtractorKind::OfficeXml,
                template: "{categoria}/{anio}/{titulo}.{ext}",
                regex: math_regex,
                priority: 10,
            }),
        ],
    }
}

/// Perfil: Oficina (taxonomía completa Básica + Avanzada).
pub fn oficina_profile() -> Profile {
    let office_template = "{categoria}/{anio}/{mes}/{nombre_original}.{ext}";
    let date_regex = Some(r"(?P<anio>(?:19|20)\d{2})[-_]?(?P<mes>0[1-9]|1[0-2])");

    Profile {
        id: "oficina".to_string(),
        name: "Oficina".to_string(),
        description: "Taxonomía completa de documentos de oficina, datos, BI, diagramas y archivos estructurados.".to_string(),
        mode: ProfileMode::Basic,
        default_template: office_template.to_string(),
        project_markers: default_markers(),
        protect_projects: true,
        apply_folder_icons: true,
        project_template: "Proyectos/{nombre_original}".to_string(),
        rules: vec![
            rule(RuleSpec {
                id: "office_pdf",
                name: "Documentos PDF",
                extensions: &["pdf", "xps"],
                category: "PDF",
                extractor: ExtractorKind::PdfMeta,
                template: "{categoria}/{tipo_pdf}/{anio}/{mes}/{nombre_original}.{ext}",
                regex: date_regex,
                priority: 20,
            }),
            rule(RuleSpec {
                id: "office_text_xml",
                name: "Texto (Office XML)",
                extensions: &["docx"],
                category: "Texto",
                extractor: ExtractorKind::OfficeXml,
                template: office_template,
                regex: date_regex,
                priority: 15,
            }),
            rule(RuleSpec {
                id: "office_text_other",
                name: "Texto y Documentos",
                extensions: &["doc", "odt", "rtf", "txt", "md", "pages"],
                category: "Texto",
                extractor: ExtractorKind::FilenameRegex,
                template: office_template,
                regex: date_regex,
                priority: 10,
            }),
            rule(RuleSpec {
                id: "office_sheets_xml",
                name: "Hojas de Cálculo (Office XML)",
                extensions: &["xlsx"],
                category: "Hojas_de_Calculo",
                extractor: ExtractorKind::OfficeXml,
                template: office_template,
                regex: date_regex,
                priority: 15,
            }),
            rule(RuleSpec {
                id: "office_sheets_other",
                name: "Hojas de Cálculo y Tablas",
                extensions: &["xls", "ods", "csv", "tsv", "numbers"],
                category: "Hojas_de_Calculo",
                extractor: ExtractorKind::FilenameRegex,
                template: office_template,
                regex: date_regex,
                priority: 10,
            }),
            rule(RuleSpec {
                id: "office_slides_xml",
                name: "Presentaciones (Office XML)",
                extensions: &["pptx"],
                category: "Presentaciones",
                extractor: ExtractorKind::OfficeXml,
                template: office_template,
                regex: date_regex,
                priority: 15,
            }),
            rule(RuleSpec {
                id: "office_slides_other",
                name: "Presentaciones",
                extensions: &["ppt", "odp", "key"],
                category: "Presentaciones",
                extractor: ExtractorKind::FilenameRegex,
                template: office_template,
                regex: date_regex,
                priority: 10,
            }),
            rule(RuleSpec {
                id: "office_mail",
                name: "Correo y Contactos",
                extensions: &["msg", "eml", "ics", "vcf"],
                category: "Correo_y_Contactos",
                extractor: ExtractorKind::FilenameRegex,
                template: office_template,
                regex: date_regex,
                priority: 10,
            }),
            rule(RuleSpec {
                id: "office_archives",
                name: "Comprimidos",
                extensions: &["zip", "rar", "7z", "tar", "gz", "xz", "zst"],
                category: "Comprimidos",
                extractor: ExtractorKind::None,
                template: office_template,
                regex: None,
                priority: 5,
            }),
            rule(RuleSpec {
                id: "adv_publishing",
                name: "Publicación y Matemáticas",
                extensions: &["typ", "tex", "bib", "epub", "djvu"],
                category: "Publicacion_y_Matematicas",
                extractor: ExtractorKind::FilenameRegex,
                template: office_template,
                regex: date_regex,
                priority: 12,
            }),
            rule(RuleSpec {
                id: "adv_data_bi",
                name: "Datos y BI",
                extensions: &["sqlite", "db", "parquet", "pbix", "twbx"],
                category: "Datos_y_BI",
                extractor: ExtractorKind::None,
                template: office_template,
                regex: None,
                priority: 12,
            }),
            rule(RuleSpec {
                id: "adv_diagrams_cad",
                name: "Diagramas y CAD",
                extensions: &["vsdx", "drawio", "dwg", "svg"],
                category: "Diagramas_y_CAD",
                extractor: ExtractorKind::None,
                template: office_template,
                regex: None,
                priority: 12,
            }),
            rule(RuleSpec {
                id: "adv_structured_data",
                name: "Datos Estructurados",
                extensions: &["xml", "json", "yaml", "yml", "toml"],
                category: "Datos_Estructurados",
                extractor: ExtractorKind::None,
                template: office_template,
                regex: None,
                priority: 10,
            }),
        ],
    }
}

/// Perfil: Descargas (clasificación rápida por categoría y año).
pub fn descargas_profile() -> Profile {
    let dl_template = "{categoria}/{anio}/{nombre_original}.{ext}";

    Profile {
        id: "descargas".to_string(),
        name: "Descargas".to_string(),
        description:
            "Limpieza rápida de carpetas de descargas mezcladas con protección de proyectos."
                .to_string(),
        mode: ProfileMode::Basic,
        default_template: dl_template.to_string(),
        project_markers: default_markers(),
        protect_projects: true,
        apply_folder_icons: true,
        project_template: "Proyectos/{nombre_original}".to_string(),
        rules: vec![
            rule(RuleSpec {
                id: "dl_docs",
                name: "Documentos",
                extensions: &[
                    "pdf", "docx", "doc", "odt", "txt", "md", "epub", "pptx", "typ", "tex",
                ],
                category: "Documentos",
                extractor: ExtractorKind::PdfMeta,
                template: dl_template,
                regex: None,
                priority: 15,
            }),
            rule(RuleSpec {
                id: "dl_sheets",
                name: "Datos y Hojas",
                extensions: &[
                    "xlsx", "xls", "csv", "tsv", "parquet", "json", "xml", "sqlite", "db",
                ],
                category: "Datos",
                extractor: ExtractorKind::OfficeXml,
                template: dl_template,
                regex: None,
                priority: 12,
            }),
            rule(RuleSpec {
                id: "dl_archives",
                name: "Instaladores y Comprimidos",
                extensions: &[
                    "zip", "rar", "7z", "tar", "gz", "msi", "exe", "deb", "appimage", "iso", "dmg",
                    "apk",
                ],
                category: "Paquetes",
                extractor: ExtractorKind::None,
                template: dl_template,
                regex: None,
                priority: 10,
            }),
            rule(RuleSpec {
                id: "dl_media",
                name: "Imágenes y Gráficos",
                extensions: &[
                    "png", "jpg", "jpeg", "webp", "svg", "gif", "heic", "avif", "ico",
                ],
                category: "Imagenes",
                extractor: ExtractorKind::None,
                template: dl_template,
                regex: None,
                priority: 8,
            }),
            rule(RuleSpec {
                id: "dl_audio_video",
                name: "Audio y Video",
                extensions: &[
                    "mp3", "flac", "wav", "m4a", "ogg", "mp4", "mkv", "mov", "webm", "avi",
                ],
                category: "Multimedia",
                extractor: ExtractorKind::None,
                template: dl_template,
                regex: None,
                priority: 8,
            }),
        ],
    }
}

/// Perfil: Proyectos (agrupación atómica de repositorios y proyectos de código/publicación).
pub fn proyectos_profile() -> Profile {
    Profile {
        id: "proyectos".to_string(),
        name: "Proyectos".to_string(),
        description: "Detecta y protege directorios de proyecto (.git, Cargo.toml, pyproject.toml, package.json, main.typ, main.tex) como unidades atómicas.".to_string(),
        mode: ProfileMode::Basic,
        default_template: "Sueltos/{categoria}/{nombre_original}.{ext}".to_string(),
        project_markers: default_markers(),
        protect_projects: true,
        apply_folder_icons: true,
        project_template: "Proyectos/{nombre_original}".to_string(),
        rules: vec![
            rule(RuleSpec {
                id: "proj_configs",
                name: "Configuraciones Sueltas",
                extensions: &["toml", "yaml", "yml", "json", "xml"],
                category: "Configuraciones",
                extractor: ExtractorKind::None,
                template: "Sueltos/{categoria}/{nombre_original}.{ext}",
                regex: None,
                priority: 10,
            }),
            rule(RuleSpec {
                id: "proj_docs",
                name: "Documentación Suelta",
                extensions: &["pdf", "md", "typ", "tex"],
                category: "Documentacion",
                extractor: ExtractorKind::PdfMeta,
                template: "Sueltos/{categoria}/{nombre_original}.{ext}",
                regex: None,
                priority: 10,
            }),
        ],
    }
}

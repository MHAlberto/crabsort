use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fmt;
use std::path::PathBuf;
use uuid::Uuid;

/// Representa un archivo o directorio de proyecto atómico descubierto en el escaneo.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileEntry {
    pub path: PathBuf,
    pub file_name: String,
    pub stem: String,
    /// Extensión normalizada en minúsculas y sin punto inicial (ej. `"pdf"`, `"mnota"`).
    pub extension: Option<String>,
    pub size_bytes: u64,
    pub modified_at: Option<DateTime<Utc>>,
    /// Indica si esta entrada es un directorio protegido como proyecto atómico.
    pub is_project_dir: bool,
    /// Marcador que detonó la protección de proyecto (ej. `".git"`, `"Cargo.toml"`, `"main.typ"`).
    pub project_marker: Option<String>,
}

impl FileEntry {
    /// Crea una entrada de archivo normal a partir de su ruta.
    pub fn from_path(path: PathBuf, size_bytes: u64, modified_at: Option<DateTime<Utc>>) -> Self {
        let file_name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or_default()
            .to_string();
        let stem = path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or(&file_name)
            .to_string();
        let extension = path
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| e.trim_start_matches('.').to_ascii_lowercase())
            .filter(|e| !e.is_empty());

        Self {
            path,
            file_name,
            stem,
            extension,
            size_bytes,
            modified_at,
            is_project_dir: false,
            project_marker: None,
        }
    }

    /// Crea una entrada de directorio protegido como proyecto atómico.
    pub fn project_dir(
        path: PathBuf,
        marker: impl Into<String>,
        modified_at: Option<DateTime<Utc>>,
    ) -> Self {
        let file_name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or_default()
            .to_string();
        Self {
            path,
            stem: file_name.clone(),
            file_name,
            extension: None,
            size_bytes: 0,
            modified_at,
            is_project_dir: true,
            project_marker: Some(marker.into()),
        }
    }
}

/// Orientación de la primera página de un documento (ej. `MediaBox` en PDF).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PageOrientation {
    Portrait,
    Landscape,
    Square,
    Unknown,
}

impl PageOrientation {
    /// Calcula la orientación a partir del ancho y alto de un `MediaBox`.
    pub fn from_dimensions(width: f64, height: f64) -> Self {
        if width <= 0.0 || height <= 0.0 {
            return Self::Unknown;
        }
        let ratio = width / height;
        if (ratio - 1.0).abs() < 0.05 {
            Self::Square
        } else if width > height {
            Self::Landscape
        } else {
            Self::Portrait
        }
    }
}

/// Clasificación semántica automática para documentos PDF.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PdfClassification {
    BookOrManual,
    ArticleOrNotes,
    Presentation,
    InvoiceOrReceipt,
    Scanned,
    Unclassified,
}

impl PdfClassification {
    /// Etiqueta legible para rutas y UI.
    pub fn as_folder_label(self) -> &'static str {
        match self {
            Self::BookOrManual => "Libros y Manuales",
            Self::ArticleOrNotes => "Articulos y Notas",
            Self::Presentation => "Presentaciones",
            Self::InvoiceOrReceipt => "Facturas y Recibos",
            Self::Scanned => "Escaneados",
            Self::Unclassified => "PDF",
        }
    }
}

impl fmt::Display for PdfClassification {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_folder_label())
    }
}

/// Metadatos normalizados extraídos de un archivo (PDF, Office XML o Regex).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileMetadata {
    pub title: Option<String>,
    pub author: Option<String>,
    pub subject: Option<String>,
    pub keywords: Vec<String>,
    pub creator: Option<String>,
    pub producer: Option<String>,
    pub creation_date: Option<String>,
    pub year: Option<u16>,
    pub month: Option<u8>,
    pub page_count: Option<u32>,
    pub orientation: Option<PageOrientation>,
    pub pdf_classification: Option<PdfClassification>,
    /// Tema/materia inferido a partir de metadatos embebidos (Title, Subject, Keywords, Author) y nombre.
    pub topic: Option<String>,
    /// Categoría sobrescrita manualmente por el usuario desde el Inspector.
    pub category_override: Option<String>,
    /// Campos adicionales (ej. grupos nombrados de una regex personalizada).
    #[serde(default)]
    pub extra: BTreeMap<String, String>,
}

impl FileMetadata {
    /// Heurística pura de clasificación de PDF a partir de sus metadatos extraídos.
    pub fn classify_pdf(&mut self) -> PdfClassification {
        let joined_text = [
            self.title.as_deref().unwrap_or_default(),
            self.subject.as_deref().unwrap_or_default(),
            &self.keywords.join(" "),
        ]
        .join(" ")
        .to_ascii_lowercase();

        let creator_producer = [
            self.creator.as_deref().unwrap_or_default(),
            self.producer.as_deref().unwrap_or_default(),
        ]
        .join(" ")
        .to_ascii_lowercase();

        // 1. Facturas / Recibos (alta prioridad por palabras clave)
        let invoice_terms = [
            "factura",
            "recibo",
            "invoice",
            "receipt",
            "cfdi",
            "comprobante",
            "boleta",
        ];
        if invoice_terms.iter().any(|term| joined_text.contains(term)) {
            self.pdf_classification = Some(PdfClassification::InvoiceOrReceipt);
            return PdfClassification::InvoiceOrReceipt;
        }

        // 2. Escaneados (herramientas típicas de escáner / OCR sin autor ni título)
        let scanner_terms = [
            "scan",
            "scanner",
            "camscanner",
            "naps2",
            "epson",
            "hp scan",
            "canon",
            "abbyy",
            "adobe scan",
            "paperscan",
        ];
        if scanner_terms
            .iter()
            .any(|term| creator_producer.contains(term))
        {
            self.pdf_classification = Some(PdfClassification::Scanned);
            return PdfClassification::Scanned;
        }

        // 3. Presentaciones (landscape o Beamer / PowerPoint / Impress / Keynote)
        let slide_terms = [
            "beamer",
            "powerpoint",
            "impress",
            "keynote",
            "slides",
            "reveal.js",
            "marp",
        ];
        let is_slide_tool = slide_terms
            .iter()
            .any(|term| creator_producer.contains(term) || joined_text.contains(term));
        if is_slide_tool || self.orientation == Some(PageOrientation::Landscape) {
            self.pdf_classification = Some(PdfClassification::Presentation);
            return PdfClassification::Presentation;
        }

        // 4. Libros / Manuales (>= 80 páginas o palabras clave explícitas)
        let book_terms = [
            "manual", "handbook", "textbook", "edition", "libro", "curso",
        ];
        if self.page_count.is_some_and(|p| p >= 80)
            || book_terms.iter().any(|term| joined_text.contains(term))
        {
            self.pdf_classification = Some(PdfClassification::BookOrManual);
            return PdfClassification::BookOrManual;
        }

        // 5. Artículos / Notas (LaTeX, Typst, arXiv, TeX, o documentos cortos con metadatos)
        let academic_terms = [
            "latex", "tex", "typst", "pdftex", "xetex", "luatex", "arxiv", "overleaf",
        ];
        if academic_terms
            .iter()
            .any(|term| creator_producer.contains(term) || joined_text.contains(term))
            || self.page_count.is_some_and(|p| (1..80).contains(&p))
        {
            self.pdf_classification = Some(PdfClassification::ArticleOrNotes);
            return PdfClassification::ArticleOrNotes;
        }

        self.pdf_classification = Some(PdfClassification::Unclassified);
        PdfClassification::Unclassified
    }

    /// Clasifica la temática/materia del documento usando metadatos (Title, Subject, Keywords,
    /// Author) y el nombre del archivo — sin usar fechas ni años. Si no hay señales suficientes,
    /// devuelve `"Otros"`.
    pub fn classify_topic(&mut self, file_stem: &str) -> String {
        let raw = [
            file_stem,
            self.title.as_deref().unwrap_or_default(),
            self.subject.as_deref().unwrap_or_default(),
            self.author.as_deref().unwrap_or_default(),
            &self.keywords.join(" "),
        ]
        .join(" ");
        let text = fold_ascii_lower(&raw);

        let rules: &[(&str, &[&str])] = &[
            (
                "Matematicas",
                &[
                    "matemat",
                    "math",
                    "algebra",
                    "calculo",
                    "calculus",
                    "analisis real",
                    "analisis complejo",
                    "complex analysis",
                    "variable compleja",
                    "topologia",
                    "topology",
                    "geometria",
                    "geometry",
                    "geomtry",
                    "differential",
                    "diophantine",
                    "number theory",
                    "teoria de numeros",
                    "continued fractions",
                    "pell",
                    "probabilidad",
                    "probability",
                    "estadistica",
                    "statistics",
                    "forecasting",
                    "ecuaciones",
                    "equations",
                    "combinatoria",
                    "linear algebra",
                    "rudin",
                    "spivak",
                    "apostol",
                    "khinchin",
                    "do carmo",
                    "mordell",
                    "churchill",
                    "syllabus",
                    "matg",
                    "trigonometria",
                    "teorema",
                ],
            ),
            (
                "Programacion",
                &[
                    "programacion",
                    "programming",
                    "programmer",
                    "computer systems",
                    "computacion",
                    "computer science",
                    "algoritmos",
                    "algorithms",
                    "python",
                    "rust",
                    "sql",
                    "javascript",
                    "typescript",
                    "c++",
                    "golang",
                    "java ",
                    "linux",
                    "git ",
                    "docker",
                    "kubernetes",
                    "compilador",
                    "compiler",
                    "software",
                    "o'reilly",
                    "oreilly",
                    "data analysis",
                    "machine learning",
                    "deep learning",
                    "inteligencia artificial",
                    "bases de datos",
                    "database",
                    "estructuras de datos",
                    "ingenieria de software",
                ],
            ),
            (
                "Economia y Politica",
                &[
                    "economia",
                    "economy",
                    "economics",
                    "econometria",
                    "econometrics",
                    "macroeconomia",
                    "macroeconomics",
                    "microeconomia",
                    "microeconomics",
                    "politica",
                    "politics",
                    "political",
                    "public finance",
                    "public policy",
                    "finanzas",
                    "finance",
                    "narconomics",
                    "narco",
                    "derecho",
                    "sociologia",
                    "gobierno",
                    "constitucion",
                    "estado",
                    "blanchard",
                    "wooldridge",
                    "gruber",
                ],
            ),
            (
                "Historia",
                &[
                    "historia",
                    "history",
                    "historico",
                    "empire",
                    "imperio",
                    "batallas",
                    "battles",
                    "ancient",
                    "mundo antiguo",
                    "medieval",
                    "guerra",
                    "war ",
                    "greek world",
                    "romano",
                    "portugal",
                    "revolucion",
                    "civilizacion",
                    "biografia",
                    "biography",
                    "siglo ",
                    "arqueologia",
                ],
            ),
            (
                "Ciencias",
                &[
                    "fisica",
                    "physics",
                    "cuantica",
                    "quantum",
                    "mecanica",
                    "electromagnet",
                    "termodinamica",
                    "relatividad",
                    "astronomia",
                    "astrofisica",
                    "space ",
                    "espacio",
                    "quimica",
                    "chemistry",
                    "biologia",
                    "biology",
                    "ecologia",
                    "ecology",
                    "geografia",
                    "geography",
                    "geologia",
                    "ciencia ",
                    "science",
                    "neurociencia",
                    "genetica",
                ],
            ),
            (
                "Literatura",
                &[
                    "novela",
                    "novel",
                    "cuento",
                    "cuentos",
                    "poesia",
                    "poetry",
                    "teatro",
                    "clasicos",
                    "penguin clasicos",
                    "ed. alma",
                    "ilustrada",
                    "ilustrado",
                    "fiction",
                    "literature",
                    "literatura",
                    "karenina",
                    "tolstoi",
                    "tolstoy",
                    "cumbres borrascosas",
                    "bronte",
                    "austen",
                    "orgullo y prejuicio",
                    "persuasion",
                    "northanger",
                    "jane eyre",
                    "werther",
                    "goethe",
                    "madame bovary",
                    "flaubert",
                    "noches blancas",
                    "dostoievski",
                    "dostoevsky",
                    "colera",
                    "garcia marquez",
                    "borges",
                    "cortazar",
                    "cervantes",
                    "quijote",
                    "shakespeare",
                    "kafka",
                    "fantasia",
                ],
            ),
            (
                "Idiomas y Redaccion",
                &[
                    "hsk",
                    "redaccion",
                    "ortografia",
                    "gramatica",
                    "diccionario",
                    "dictionary",
                    "idioma",
                    "language",
                    "ingles",
                    "english",
                    "frances",
                    "french",
                    "aleman",
                    "german",
                    "japones",
                    "chino",
                    "chinese",
                    "espanol",
                    "writing",
                ],
            ),
            (
                "Desarrollo Personal",
                &[
                    "ganar amigos",
                    "influir",
                    "habitos",
                    "habits",
                    "productividad",
                    "liderazgo",
                    "leadership",
                    "psicologia",
                    "psychology",
                    "autoayuda",
                    "negociacion",
                    "comunicacion",
                    "carnegie",
                ],
            ),
        ];

        for (topic, keywords) in rules {
            if keywords.iter().any(|kw| text.contains(kw)) {
                let found = (*topic).to_string();
                self.topic = Some(found.clone());
                return found;
            }
        }

        let fallback = "Otros".to_string();
        self.topic = Some(fallback.clone());
        fallback
    }

    /// Fusiona metadatos de respaldo (ej. regex) únicamente en campos vacíos.
    pub fn merge_fallback(&mut self, fallback: FileMetadata) {
        if self.title.is_none() {
            self.title = fallback.title;
        }
        if self.author.is_none() {
            self.author = fallback.author;
        }
        if self.subject.is_none() {
            self.subject = fallback.subject;
        }
        if self.keywords.is_empty() {
            self.keywords = fallback.keywords;
        }
        if self.year.is_none() {
            self.year = fallback.year;
        }
        if self.month.is_none() {
            self.month = fallback.month;
        }
        for (k, v) in fallback.extra {
            self.extra.entry(k).or_insert(v);
        }
    }
}

/// Acción planificada durante el Dry-Run.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PlannedAction {
    /// Mover el archivo o proyecto al destino calculado.
    Move,
    /// Omitido (ya está en el destino o no coincide con ninguna regla).
    Skip,
    /// Conflicto: el destino ya existe en disco o colisiona con otra operación del mismo plan.
    Collision,
    /// Directorio detectado como proyecto atómico (protegido contra desarmado interno).
    ProtectedProject,
}

/// Operación individual dentro de un plan Dry-Run.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileOperation {
    pub id: Uuid,
    pub source: PathBuf,
    pub destination: PathBuf,
    pub action: PlannedAction,
    pub category: String,
    pub matched_rule: Option<String>,
    pub metadata: FileMetadata,
    pub reason: Option<String>,
    pub is_directory: bool,
}

/// Tipo de icono nativo asignado a cada carpeta organizada (Windows `desktop.ini` / Linux `.directory` / GUI).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum FolderIconKind {
    Documents,
    Images,
    Audio,
    Video,
    Data,
    Code,
    Design3D,
    Fonts,
    Archives,
    Packages,
    Projects,
    #[default]
    Generic,
}

impl FolderIconKind {
    /// Infiera el tipo de icono a partir del nombre de categoría o carpeta.
    pub fn from_category(category: &str) -> Self {
        let lower = category.to_ascii_lowercase();
        if lower.contains("proyect") {
            Self::Projects
        } else if lower.contains("imagen") || lower.contains("foto") || lower.contains("picture") {
            Self::Images
        } else if lower.contains("audio") || lower.contains("music") {
            Self::Audio
        } else if lower.contains("video") || lower.contains("cine") {
            Self::Video
        } else if lower.contains("codigo") || lower.contains("script") || lower.contains("code") {
            Self::Code
        } else if lower.contains("dato") || lower.contains("hoja") || lower.contains("bi") {
            Self::Data
        } else if lower.contains("3d")
            || lower.contains("cad")
            || lower.contains("diseno")
            || lower.contains("diagram")
        {
            Self::Design3D
        } else if lower.contains("fuente") || lower.contains("font") {
            Self::Fonts
        } else if lower.contains("comprimid") || lower.contains("archiv") {
            Self::Archives
        } else if lower.contains("paquete") || lower.contains("instalador") {
            Self::Packages
        } else if lower.contains("doc")
            || lower.contains("pdf")
            || lower.contains("libro")
            || lower.contains("texto")
            || lower.contains("nota")
            || lower.contains("articulo")
            || lower.contains("presentacion")
            || lower.contains("factura")
            || lower.contains("publicacion")
            || lower.contains("correo")
        {
            Self::Documents
        } else {
            Self::Generic
        }
    }

    /// Etiqueta visual compacta para la interfaz Precision HUD.
    pub const fn ui_badge(self) -> &'static str {
        match self {
            Self::Documents => "[DOC]",
            Self::Images => "[IMG]",
            Self::Audio => "[AUD]",
            Self::Video => "[VID]",
            Self::Data => "[DAT]",
            Self::Code => "[DEV]",
            Self::Design3D => "[3D]",
            Self::Fonts => "[FNT]",
            Self::Archives => "[ZIP]",
            Self::Packages => "[PKG]",
            Self::Projects => "[PRJ]",
            Self::Generic => "[DIR]",
        }
    }

    /// Nombre estándar de icono Freedesktop (Linux KDE/GNOME/XFCE `.directory`).
    pub const fn freedesktop_icon(self) -> &'static str {
        match self {
            Self::Documents => "folder-documents",
            Self::Images => "folder-pictures",
            Self::Audio => "folder-music",
            Self::Video => "folder-videos",
            Self::Data => "folder-database",
            Self::Code | Self::Projects => "folder-development",
            Self::Design3D => "folder-drawing",
            Self::Fonts => "folder-templates",
            Self::Archives => "folder-tar",
            Self::Packages => "folder-download",
            Self::Generic => "folder",
        }
    }

    /// Índice de icono nativo en `%SystemRoot%\System32\imageres.dll` (Windows Explorer).
    pub const fn windows_imageres_index(self) -> i32 {
        match self {
            Self::Documents => -112, // Carpeta Documentos
            Self::Images => -113,    // Carpeta Imágenes
            Self::Audio => -108,     // Carpeta Música
            Self::Video => -189,     // Carpeta Videos
            Self::Packages => -184,  // Carpeta Descargas
            Self::Archives => -174,  // Carpeta Comprimidos
            Self::Code | Self::Projects => -185,
            Self::Data => -112,
            Self::Design3D => -113,
            Self::Fonts => -112,
            Self::Generic => -3,
        }
    }
}

/// Métricas reales de rendimiento medidas durante el escaneo y la planificación Dry-Run.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct PlanMetrics {
    pub scan_duration_ms: u64,
    pub plan_duration_ms: u64,
    pub total_duration_ms: u64,
    pub total_bytes: u64,
    pub files_per_second: f64,
}

/// Plan completo de cambios (Dry-Run Diff) generado antes de tocar el disco.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OrganizationPlan {
    pub profile_id: String,
    pub root_dir: PathBuf,
    pub operations: Vec<FileOperation>,
    #[serde(default)]
    pub metrics: PlanMetrics,
}

impl OrganizationPlan {
    pub fn total_count(&self) -> usize {
        self.operations.len()
    }

    pub fn movable_count(&self) -> usize {
        self.operations
            .iter()
            .filter(|op| op.action == PlannedAction::Move)
            .count()
    }

    pub fn collision_count(&self) -> usize {
        self.operations
            .iter()
            .filter(|op| op.action == PlannedAction::Collision)
            .count()
    }

    pub fn skipped_count(&self) -> usize {
        self.operations
            .iter()
            .filter(|op| op.action == PlannedAction::Skip)
            .count()
    }

    pub fn protected_count(&self) -> usize {
        self.operations
            .iter()
            .filter(|op| op.action == PlannedAction::ProtectedProject)
            .count()
    }
}

/// Registro individual de un movimiento ejecutado para permitir Rollback exacto.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MoveRecord {
    pub source: PathBuf,
    pub destination: PathBuf,
    pub is_directory: bool,
}

/// Lote ejecutado y almacenado en el historial (SQLite) para deshacer cambios.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BatchRecord {
    pub id: Uuid,
    pub timestamp: DateTime<Utc>,
    pub profile_id: String,
    pub root_dir: PathBuf,
    pub moves: Vec<MoveRecord>,
    pub rolled_back: bool,
}

/// Información de actualización obtenida desde GitHub Releases.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReleaseInfo {
    pub version: String,
    pub download_url: String,
    pub installer_url: Option<String>,
    pub installer_name: Option<String>,
    pub installer_sha256: Option<String>,
    pub installer_size: Option<u64>,
    pub checksums_url: Option<String>,
    pub release_notes: Option<String>,
}

/// Normaliza texto a minúsculas ASCII eliminando acentos comunes en español/francés/alemán
/// para clasificación temática robusta.
fn fold_ascii_lower(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        let mapped = match ch {
            'á' | 'à' | 'ä' | 'â' | 'Á' | 'À' | 'Ä' | 'Â' => 'a',
            'é' | 'è' | 'ë' | 'ê' | 'É' | 'È' | 'Ë' | 'Ê' => 'e',
            'í' | 'ì' | 'ï' | 'î' | 'Í' | 'Ì' | 'Ï' | 'Î' => 'i',
            'ó' | 'ò' | 'ö' | 'ô' | 'Ó' | 'Ò' | 'Ö' | 'Ô' => 'o',
            'ú' | 'ù' | 'ü' | 'û' | 'Ú' | 'Ù' | 'Ü' | 'Û' => 'u',
            'ñ' | 'Ñ' => 'n',
            'ç' | 'Ç' => 'c',
            '_' | '-' | '.' | ',' | '(' | ')' | '[' | ']' => ' ',
            other => other.to_ascii_lowercase(),
        };
        out.push(mapped);
    }
    out
}

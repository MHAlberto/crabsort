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

/// Plan completo de cambios (Dry-Run Diff) generado antes de tocar el disco.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OrganizationPlan {
    pub profile_id: String,
    pub root_dir: PathBuf,
    pub operations: Vec<FileOperation>,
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
    pub release_notes: Option<String>,
}

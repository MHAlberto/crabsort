//! # `crapsort-domain`
//!
//! Núcleo de dominio puro de **CrapSort** (Arquitectura Hexagonal).
//!
//! Este crate no depende de UI, SQLite ni del sistema de archivos real:
//! contiene únicamente entidades de dominio, reglas declarativas (`reglas.toml`/JSON),
//! motor de plantillas seguras, clasificación semántica y puertos (traits).

pub mod error;
pub mod model;
pub mod ports;
pub mod presets;
pub mod rules;
pub mod template;

pub use error::{DomainError, DomainResult};
pub use model::{
    BatchRecord, FileEntry, FileMetadata, FileOperation, FolderIconKind, MoveRecord,
    OrganizationPlan, PageOrientation, PdfClassification, PlanMetrics, PlannedAction, ReleaseInfo,
};
pub use ports::{
    ConfigRepository, FileScanner, FileSystemPort, HistoryRepository, MetadataExtractor,
    UpdateChecker,
};
pub use presets::{CURRENT_SCHEMA_VERSION, default_config};
pub use rules::{
    DEFAULT_PROJECT_MARKERS, ExtensionRule, ExtractorKind, FolderDepthPreset, Profile, ProfileMode,
    RulesConfig,
};
pub use template::{
    clean_download_stem, extract_from_filename_regex, render_destination_path, sanitize_segment,
};

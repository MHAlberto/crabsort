//! # `crapsort-infrastructure`
//!
//! Adaptadores concretos de infraestructura para los puertos de `crapsort-domain`:
//! - Extractor de PDF con `lopdf` (UTF-16BE/UTF-8, MediaBox, clasificación)
//! - Extractor de Office XML (`.docx`, `.xlsx`, `.pptx` vía `zip` + `quick-xml`)
//! - Escáner de sistema de archivos con protección atómica de proyectos
//! - Adaptador de FS local
//! - Repositorio SQLite para historial de lotes y Rollback
//! - Repositorio de configuración `reglas.toml` / JSON
//! - Auto-Updater contra GitHub Releases API

pub mod config_store;
pub mod epub;
pub mod extractor;
pub mod fs;
pub mod metadata_cache;
pub mod office;
pub mod pdf;
pub mod scanner;
pub mod sqlite;
pub mod updater;

pub use config_store::{TomlConfigRepository, UserPreferences};
pub use epub::{extract_epub_metadata, parse_opf_xml};
pub use extractor::CompositeMetadataExtractor;
pub use fs::LocalFileSystem;
pub use metadata_cache::CachedMetadataExtractor;
pub use office::{extract_office_metadata, parse_core_xml};
pub use pdf::{decode_pdf_string, extract_pdf_metadata, parse_pdf_date};
pub use scanner::LocalFileScanner;
pub use sqlite::SqliteHistoryRepository;
pub use updater::{DEFAULT_GITHUB_REPO, GitHubUpdateChecker};

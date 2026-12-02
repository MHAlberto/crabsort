use crate::error::DomainResult;
use crate::model::{BatchRecord, FileEntry, FileMetadata, FolderIconKind, ReleaseInfo};
use crate::rules::{ExtractorKind, RulesConfig};
use std::path::Path;
use std::sync::Arc;
use uuid::Uuid;

/// Puerto de salida: escaneo de archivos y detección atómica de proyectos.
pub trait FileScanner: Send + Sync {
    /// Escanea `root` devolviendo archivos y directorios de proyecto atómicos.
    ///
    /// Si `recursive` es `false`, escanea únicamente los archivos sueltos en la raíz de `root`
    /// respetando las subcarpetas existentes.
    fn scan(
        &self,
        root: &Path,
        project_markers: &[String],
        protect_projects: bool,
        recursive: bool,
    ) -> DomainResult<Vec<FileEntry>>;
}

/// Puerto de salida: extracción de metadatos según el extractor configurado en la regla.
pub trait MetadataExtractor: Send + Sync {
    fn extract(
        &self,
        entry: &FileEntry,
        kind: ExtractorKind,
        filename_regex: Option<&str>,
    ) -> DomainResult<FileMetadata>;
}

/// Puerto de salida: operaciones de sistema de archivos real (o simulado en tests).
pub trait FileSystemPort: Send + Sync {
    fn exists(&self, path: &Path) -> bool;
    fn create_dir_all(&self, path: &Path) -> DomainResult<()>;
    fn move_entry(&self, from: &Path, to: &Path) -> DomainResult<()>;
    fn remove_empty_dir(&self, path: &Path) -> DomainResult<()>;
    /// Calcula el hash de contenido (BLAKE3) para detectar duplicados exactos.
    fn content_hash(&self, _path: &Path) -> Option<String> {
        None
    }
    /// Aplica un icono nativo a una carpeta creada (Windows `desktop.ini` / Linux `.directory`).
    fn apply_folder_icon(&self, _dir: &Path, _icon: FolderIconKind) -> DomainResult<()> {
        Ok(())
    }
}

/// Puerto de salida: persistencia del historial de lotes para Rollback (SQLite).
pub trait HistoryRepository: Send + Sync {
    fn save_batch(&self, batch: &BatchRecord) -> DomainResult<()>;
    fn list_batches(&self, limit: usize) -> DomainResult<Vec<BatchRecord>>;
    fn get_batch(&self, id: Uuid) -> DomainResult<Option<BatchRecord>>;
    fn mark_rolled_back(&self, id: Uuid) -> DomainResult<()>;
}

/// Puerto de salida: carga y guardado del archivo declarativo `reglas.toml` / JSON.
pub trait ConfigRepository: Send + Sync {
    fn load_config(&self) -> DomainResult<RulesConfig>;
    fn save_config(&self, config: &RulesConfig) -> DomainResult<()>;
}

/// Puerto de salida: comprobación de actualizaciones (GitHub Releases API).
pub trait UpdateChecker: Send + Sync {
    fn check_for_update(&self, current_version: &str) -> DomainResult<Option<ReleaseInfo>>;
}

impl<T: HistoryRepository + ?Sized> HistoryRepository for &T {
    fn save_batch(&self, batch: &BatchRecord) -> DomainResult<()> {
        (**self).save_batch(batch)
    }

    fn list_batches(&self, limit: usize) -> DomainResult<Vec<BatchRecord>> {
        (**self).list_batches(limit)
    }

    fn get_batch(&self, id: Uuid) -> DomainResult<Option<BatchRecord>> {
        (**self).get_batch(id)
    }

    fn mark_rolled_back(&self, id: Uuid) -> DomainResult<()> {
        (**self).mark_rolled_back(id)
    }
}

impl<T: HistoryRepository + ?Sized> HistoryRepository for Arc<T> {
    fn save_batch(&self, batch: &BatchRecord) -> DomainResult<()> {
        (**self).save_batch(batch)
    }

    fn list_batches(&self, limit: usize) -> DomainResult<Vec<BatchRecord>> {
        (**self).list_batches(limit)
    }

    fn get_batch(&self, id: Uuid) -> DomainResult<Option<BatchRecord>> {
        (**self).get_batch(id)
    }

    fn mark_rolled_back(&self, id: Uuid) -> DomainResult<()> {
        (**self).mark_rolled_back(id)
    }
}

use crapsort_domain::{
    DomainError, DomainResult, ExtractorKind, FileEntry, FileMetadata, MetadataExtractor,
};
use rusqlite::{Connection, params};
use std::path::Path;
use std::sync::Mutex;

/// Decorador de `MetadataExtractor` con caché persistente en SQLite
/// indexada por `(path, size_bytes, modified_secs, extractor_kind)` para acelerar re-escaneos
/// en bibliotecas grandes de PDFs y documentos Office sin releer archivos sin cambios.
pub struct CachedMetadataExtractor<E> {
    inner: E,
    conn: Mutex<Connection>,
}

impl<E: MetadataExtractor> CachedMetadataExtractor<E> {
    /// Abre (o crea) el caché SQLite en `path`.
    pub fn open(inner: E, path: &Path) -> DomainResult<Self> {
        if let Some(parent) = path.parent()
            && !parent.as_os_str().is_empty()
        {
            std::fs::create_dir_all(parent).map_err(|err| {
                DomainError::Storage(format!(
                    "No se pudo crear directorio de caché SQLite: {err}"
                ))
            })?;
        }
        let conn = Connection::open(path)
            .map_err(|err| DomainError::Storage(format!("Error al abrir caché SQLite: {err}")))?;
        let cache = Self {
            inner,
            conn: Mutex::new(conn),
        };
        cache.init_schema()?;
        Ok(cache)
    }

    /// Crea un caché SQLite en memoria (para pruebas).
    pub fn open_in_memory(inner: E) -> DomainResult<Self> {
        let conn = Connection::open_in_memory().map_err(|err| {
            DomainError::Storage(format!("Error al abrir caché SQLite en memoria: {err}"))
        })?;
        let cache = Self {
            inner,
            conn: Mutex::new(conn),
        };
        cache.init_schema()?;
        Ok(cache)
    }

    fn init_schema(&self) -> DomainResult<()> {
        let conn = self
            .conn
            .lock()
            .map_err(|_| DomainError::Storage("Mutex de caché SQLite envenenado".into()))?;
        conn.execute_batch(
            r#"
            CREATE TABLE IF NOT EXISTS metadata_cache (
                path TEXT NOT NULL,
                extractor TEXT NOT NULL,
                size_bytes INTEGER NOT NULL,
                modified_secs INTEGER NOT NULL,
                metadata_json TEXT NOT NULL,
                PRIMARY KEY (path, extractor)
            );
            "#,
        )
        .map_err(|err| DomainError::Storage(format!("Error al inicializar caché SQLite: {err}")))
    }

    fn extractor_key(kind: ExtractorKind, filename_regex: Option<&str>) -> String {
        format!("{kind:?}:{}", filename_regex.unwrap_or_default())
    }

    fn lookup(
        &self,
        path: &str,
        extractor_key: &str,
        size_bytes: i64,
        modified_secs: i64,
    ) -> Option<FileMetadata> {
        let conn = self.conn.lock().ok()?;
        let mut stmt = conn
            .prepare_cached(
                "SELECT metadata_json FROM metadata_cache
                 WHERE path = ?1 AND extractor = ?2 AND size_bytes = ?3 AND modified_secs = ?4",
            )
            .ok()?;
        let json: String = stmt
            .query_row(
                params![path, extractor_key, size_bytes, modified_secs],
                |r| r.get(0),
            )
            .ok()?;
        serde_json::from_str(&json).ok()
    }

    fn store(
        &self,
        path: &str,
        extractor_key: &str,
        size_bytes: i64,
        modified_secs: i64,
        metadata: &FileMetadata,
    ) {
        let Ok(json) = serde_json::to_string(metadata) else {
            return;
        };
        if let Ok(conn) = self.conn.lock() {
            let _ = conn.execute(
                "INSERT OR REPLACE INTO metadata_cache
                 (path, extractor, size_bytes, modified_secs, metadata_json)
                 VALUES (?1, ?2, ?3, ?4, ?5)",
                params![path, extractor_key, size_bytes, modified_secs, json],
            );
        }
    }
}

impl<E: MetadataExtractor> MetadataExtractor for CachedMetadataExtractor<E> {
    fn extract(
        &self,
        entry: &FileEntry,
        kind: ExtractorKind,
        filename_regex: Option<&str>,
    ) -> DomainResult<FileMetadata> {
        // Solo cachear extractores costosos de I/O (PDF, EPUB y Office XML)
        if !matches!(
            kind,
            ExtractorKind::PdfMeta | ExtractorKind::EpubMeta | ExtractorKind::OfficeXml
        ) {
            return self.inner.extract(entry, kind, filename_regex);
        }

        let path_str = entry.path.to_string_lossy();
        let key = Self::extractor_key(kind, filename_regex);
        let size = entry.size_bytes as i64;
        let mtime = entry.modified_at.map_or(0, |dt| dt.timestamp());

        if let Some(cached) = self.lookup(&path_str, &key, size, mtime) {
            return Ok(cached);
        }

        let extracted = self.inner.extract(entry, kind, filename_regex)?;
        self.store(&path_str, &key, size, mtime, &extracted);
        Ok(extracted)
    }
}

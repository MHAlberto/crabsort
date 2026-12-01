use chrono::{DateTime, Utc};
use crapsort_domain::{DomainError, DomainResult, FileEntry, FileScanner};
use std::path::Path;
use walkdir::WalkDir;

/// Escáner local de archivos con protección atómica de directorios de proyecto.
#[derive(Debug, Default, Clone)]
pub struct LocalFileScanner;

impl LocalFileScanner {
    pub fn new() -> Self {
        Self
    }

    fn detect_project_marker(dir: &Path, markers: &[String]) -> Option<String> {
        for marker in markers {
            if dir.join(marker).exists() {
                return Some(marker.clone());
            }
        }
        None
    }
}

impl FileScanner for LocalFileScanner {
    fn scan(
        &self,
        root: &Path,
        project_markers: &[String],
        protect_projects: bool,
    ) -> DomainResult<Vec<FileEntry>> {
        if !root.exists() || !root.is_dir() {
            return Err(DomainError::FileSystem {
                path: root.to_path_buf(),
                message: "La carpeta seleccionada no existe o no es un directorio".into(),
            });
        }

        let mut results = Vec::new();
        let mut iter = WalkDir::new(root).follow_links(false).into_iter();

        while let Some(next_entry) = iter.next() {
            let entry = match next_entry {
                Ok(e) => e,
                Err(_) => continue,
            };

            let path = entry.path();
            if path == root {
                continue;
            }

            let file_type = entry.file_type();
            if file_type.is_dir() {
                if protect_projects
                    && let Some(marker) = Self::detect_project_marker(path, project_markers)
                {
                    let modified_at = entry
                        .metadata()
                        .ok()
                        .and_then(|m| m.modified().ok())
                        .map(DateTime::<Utc>::from);
                    results.push(FileEntry::project_dir(
                        path.to_path_buf(),
                        marker,
                        modified_at,
                    ));
                    // Nunca descender dentro de un proyecto protegido
                    iter.skip_current_dir();
                }
                continue;
            }

            if file_type.is_file() {
                if let Some(name) = path.file_name().and_then(|n| n.to_str())
                    && (name.eq_ignore_ascii_case("desktop.ini") || name == ".directory")
                {
                    continue;
                }
                let meta = entry.metadata().ok();
                let size_bytes = meta.as_ref().map_or(0, |m| m.len());
                let modified_at = meta
                    .and_then(|m| m.modified().ok())
                    .map(DateTime::<Utc>::from);
                results.push(FileEntry::from_path(
                    path.to_path_buf(),
                    size_bytes,
                    modified_at,
                ));
            }
        }

        Ok(results)
    }
}

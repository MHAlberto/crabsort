use chrono::{DateTime, Utc};
use crapsort_domain::{DomainError, DomainResult, FileEntry, FileScanner};
use std::path::Path;
use walkdir::WalkDir;

/// Escáner local de archivos con modo "Solo archivos sueltos" por defecto,
/// protección atómica de proyectos y guardia contra directorios críticos del sistema.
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

    /// Evita organizar accidentalmente carpetas críticas del sistema operativo.
    pub fn is_protected_system_dir(root: &Path) -> bool {
        let raw = root.to_string_lossy().replace('\\', "/");
        let normalized = raw
            .trim_start_matches("//?/")
            .trim_end_matches('/')
            .to_ascii_lowercase();

        let exact_forbidden = ["", "c:", "c:/users", "/home", "/root"];
        if exact_forbidden.contains(&normalized.as_str()) {
            return true;
        }

        let prefix_forbidden = [
            "c:/windows",
            "c:/program files",
            "c:/program files (x86)",
            "c:/programdata",
            "/bin",
            "/boot",
            "/dev",
            "/etc",
            "/lib",
            "/lib64",
            "/proc",
            "/sbin",
            "/sys",
            "/system",
            "/library",
            "/usr",
            "/var",
        ];

        prefix_forbidden
            .iter()
            .any(|f| normalized == *f || normalized.starts_with(&format!("{f}/")))
    }

    /// Ignora metadatos del sistema operativo y descargas incompletas en curso.
    pub fn should_ignore_file_name(name: &str) -> bool {
        let lower = name.to_ascii_lowercase();
        matches!(
            lower.as_str(),
            "desktop.ini" | ".directory" | "thumbs.db" | ".ds_store"
        ) || lower.ends_with(".crdownload")
            || lower.ends_with(".part")
            || lower.ends_with(".tmp")
            || lower.ends_with(".download")
    }
}

impl FileScanner for LocalFileScanner {
    fn scan(
        &self,
        root: &Path,
        project_markers: &[String],
        protect_projects: bool,
        recursive: bool,
    ) -> DomainResult<Vec<FileEntry>> {
        if !root.exists() || !root.is_dir() {
            return Err(DomainError::FileSystem {
                path: root.to_path_buf(),
                message: "La carpeta seleccionada no existe o no es un directorio".into(),
            });
        }

        if Self::is_protected_system_dir(root) {
            return Err(DomainError::FileSystem {
                path: root.to_path_buf(),
                message: "Carpeta del sistema protegida: CrapSort no permite reorganizar directorios del sistema operativo.".into(),
            });
        }

        let mut results = Vec::new();
        let walker = if recursive {
            WalkDir::new(root).follow_links(false)
        } else {
            WalkDir::new(root).max_depth(1).follow_links(false)
        };
        let mut iter = walker.into_iter();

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
                    iter.skip_current_dir();
                }
                continue;
            }

            if file_type.is_file() {
                if let Some(name) = path.file_name().and_then(|n| n.to_str())
                    && Self::should_ignore_file_name(name)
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

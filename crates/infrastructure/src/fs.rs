use crapsort_domain::{DomainError, DomainResult, FileSystemPort};
use std::fs;
use std::path::Path;

/// Adaptador del sistema de archivos real (Windows y Linux).
#[derive(Debug, Default, Clone)]
pub struct LocalFileSystem;

impl LocalFileSystem {
    pub fn new() -> Self {
        Self
    }

    fn copy_dir_recursive(src: &Path, dst: &Path) -> std::io::Result<()> {
        fs::create_dir_all(dst)?;
        for entry in fs::read_dir(src)? {
            let entry = entry?;
            let ty = entry.file_type()?;
            let dst_path = dst.join(entry.file_name());
            if ty.is_dir() {
                Self::copy_dir_recursive(&entry.path(), &dst_path)?;
            } else {
                fs::copy(entry.path(), dst_path)?;
            }
        }
        Ok(())
    }
}

impl FileSystemPort for LocalFileSystem {
    fn exists(&self, path: &Path) -> bool {
        path.exists()
    }

    fn create_dir_all(&self, path: &Path) -> DomainResult<()> {
        fs::create_dir_all(path).map_err(|err| DomainError::FileSystem {
            path: path.to_path_buf(),
            message: format!("No se pudo crear el directorio: {err}"),
        })
    }

    fn move_entry(&self, from: &Path, to: &Path) -> DomainResult<()> {
        if let Some(parent) = to.parent()
            && !parent.exists()
        {
            self.create_dir_all(parent)?;
        }

        // Intento rápido atómico (mismo volumen)
        match fs::rename(from, to) {
            Ok(()) => Ok(()),
            Err(_) => {
                // Respaldo seguro para movimientos entre volúmenes/particiones
                if from.is_dir() {
                    Self::copy_dir_recursive(from, to).map_err(|err| DomainError::FileSystem {
                        path: from.to_path_buf(),
                        message: format!("No se pudo copiar directorio: {err}"),
                    })?;
                    fs::remove_dir_all(from).map_err(|err| DomainError::FileSystem {
                        path: from.to_path_buf(),
                        message: format!("No se pudo limpiar directorio origen: {err}"),
                    })
                } else {
                    fs::copy(from, to).map_err(|err| DomainError::FileSystem {
                        path: from.to_path_buf(),
                        message: format!("No se pudo copiar archivo: {err}"),
                    })?;
                    fs::remove_file(from).map_err(|err| DomainError::FileSystem {
                        path: from.to_path_buf(),
                        message: format!("No se pudo eliminar archivo origen: {err}"),
                    })
                }
            }
        }
    }

    fn remove_empty_dir(&self, path: &Path) -> DomainResult<()> {
        if path.exists() && path.is_dir() {
            // `remove_dir` solo borra si está vacío; ignoramos errores si aún tiene contenido
            let _ = fs::remove_dir(path);
        }
        Ok(())
    }
}

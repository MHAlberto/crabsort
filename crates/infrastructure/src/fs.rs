use crapsort_domain::{DomainError, DomainResult, FileSystemPort, FolderIconKind};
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
            // Limpiar metadata de icono si es el único archivo restante antes de borrar la carpeta vacía
            let desktop_ini = path.join("desktop.ini");
            let dot_dir = path.join(".directory");
            if let Ok(mut entries) = fs::read_dir(path) {
                let names: Vec<_> = entries
                    .by_ref()
                    .filter_map(Result::ok)
                    .map(|e| e.file_name())
                    .collect();
                if names.len() == 1
                    && (names[0].eq_ignore_ascii_case("desktop.ini") || names[0] == ".directory")
                {
                    let _ = fs::remove_file(&desktop_ini);
                    let _ = fs::remove_file(&dot_dir);
                }
            }
            let _ = fs::remove_dir(path);
        }
        Ok(())
    }

    fn content_hash(&self, path: &Path) -> Option<String> {
        let mut file = fs::File::open(path).ok()?;
        let mut hasher = blake3::Hasher::new();
        std::io::copy(&mut file, &mut hasher).ok()?;
        Some(hasher.finalize().to_hex().to_string())
    }

    fn apply_folder_icon(&self, dir: &Path, icon: FolderIconKind) -> DomainResult<()> {
        if !dir.exists() || !dir.is_dir() {
            return Ok(());
        }

        #[cfg(windows)]
        {
            let ini_path = dir.join("desktop.ini");
            if !ini_path.exists() {
                let idx = icon.windows_imageres_index();
                let content = format!(
                    "[.ShellClassInfo]\r\nIconResource=%SystemRoot%\\System32\\imageres.dll,{idx}\r\n"
                );
                if fs::write(&ini_path, content).is_ok() {
                    // Llamada directa Win32 SetFileAttributesW: cero subprocesos attrib.exe
                    const FILE_ATTRIBUTE_READONLY: u32 = 0x0000_0001;
                    const FILE_ATTRIBUTE_HIDDEN: u32 = 0x0000_0002;
                    const FILE_ATTRIBUTE_SYSTEM: u32 = 0x0000_0004;
                    set_windows_attributes(
                        &ini_path,
                        FILE_ATTRIBUTE_HIDDEN | FILE_ATTRIBUTE_SYSTEM,
                    );
                    set_windows_attributes(dir, FILE_ATTRIBUTE_READONLY);
                }
            }
        }

        #[cfg(not(windows))]
        {
            let dot_dir = dir.join(".directory");
            if !dot_dir.exists() {
                let content = format!("[Desktop Entry]\nIcon={}\n", icon.freedesktop_icon());
                let _ = fs::write(&dot_dir, content);
            }
        }

        Ok(())
    }
}

#[cfg(windows)]
fn set_windows_attributes(path: &Path, attrs: u32) {
    use std::os::windows::ffi::OsStrExt;

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn SetFileAttributesW(lp_file_name: *const u16, dw_file_attributes: u32) -> i32;
    }

    let wide: Vec<u16> = path
        .as_os_str()
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    // SAFETY: `wide` es una cadena UTF-16 terminada en nulo válida durante toda la llamada FFI.
    unsafe {
        let _ = SetFileAttributesW(wide.as_ptr(), attrs);
    }
}

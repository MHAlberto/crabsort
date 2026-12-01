use crapsort_domain::{ConfigRepository, DomainError, DomainResult, RulesConfig, default_config};
use directories::ProjectDirs;
use std::fs;
use std::path::{Path, PathBuf};

/// Repositorio de configuración declarativa (`reglas.toml`) persistido en disco.
#[derive(Debug, Clone)]
pub struct TomlConfigRepository {
    path: PathBuf,
}

impl TomlConfigRepository {
    pub fn new(path: PathBuf) -> Self {
        Self { path }
    }

    /// Devuelve la ruta estándar del archivo `reglas.toml` y `history.sqlite` del usuario.
    pub fn default_app_dir() -> PathBuf {
        ProjectDirs::from("io", "MHAlberto", "CrapSort")
            .map(|dirs| dirs.config_dir().to_path_buf())
            .unwrap_or_else(|| PathBuf::from(".crapsort"))
    }

    pub fn default_config_path() -> PathBuf {
        Self::default_app_dir().join("reglas.toml")
    }

    pub fn default_history_path() -> PathBuf {
        Self::default_app_dir().join("history.sqlite")
    }

    pub fn default_metadata_cache_path() -> PathBuf {
        Self::default_app_dir().join("metadata_cache.sqlite")
    }

    pub fn path(&self) -> &Path {
        &self.path
    }
}

impl ConfigRepository for TomlConfigRepository {
    fn load_config(&self) -> DomainResult<RulesConfig> {
        if !self.path.exists() {
            let config = default_config();
            let _ = self.save_config(&config);
            return Ok(config);
        }

        let content = fs::read_to_string(&self.path).map_err(|err| DomainError::FileSystem {
            path: self.path.clone(),
            message: format!("No se pudo leer reglas.toml: {err}"),
        })?;

        if self
            .path
            .extension()
            .and_then(|e| e.to_str())
            .is_some_and(|e| e.eq_ignore_ascii_case("json"))
        {
            RulesConfig::from_json(&content)
        } else {
            RulesConfig::from_toml(&content)
        }
    }

    fn save_config(&self, config: &RulesConfig) -> DomainResult<()> {
        config.validate()?;
        if let Some(parent) = self.path.parent()
            && !parent.as_os_str().is_empty()
        {
            fs::create_dir_all(parent).map_err(|err| DomainError::FileSystem {
                path: parent.to_path_buf(),
                message: format!("No se pudo crear directorio de configuración: {err}"),
            })?;
        }

        let serialized = if self
            .path
            .extension()
            .and_then(|e| e.to_str())
            .is_some_and(|e| e.eq_ignore_ascii_case("json"))
        {
            config.to_json()?
        } else {
            config.to_toml()?
        };

        fs::write(&self.path, serialized).map_err(|err| DomainError::FileSystem {
            path: self.path.clone(),
            message: format!("No se pudo guardar reglas.toml: {err}"),
        })
    }
}

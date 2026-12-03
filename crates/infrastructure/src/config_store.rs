use crapsort_domain::{
    CURRENT_SCHEMA_VERSION, ConfigRepository, DomainError, DomainResult, RulesConfig,
    default_config,
};
use directories::ProjectDirs;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

/// Preferencias persistentes de la aplicación (`preferences.toml`):
/// tema claro/oscuro, última carpeta seleccionada y switches de organización.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct UserPreferences {
    pub dark_mode: bool,
    pub last_folder: Option<PathBuf>,
    pub recursive: bool,
    pub clean_filenames: bool,
    pub detect_duplicates: bool,
}

impl Default for UserPreferences {
    fn default() -> Self {
        Self {
            dark_mode: false,
            last_folder: None,
            recursive: false,
            clean_filenames: false,
            detect_duplicates: true,
        }
    }
}

impl UserPreferences {
    pub fn load(path: &Path) -> Self {
        let Ok(content) = fs::read_to_string(path) else {
            return Self::default();
        };
        toml::from_str(&content).unwrap_or_default()
    }

    pub fn save(&self, path: &Path) -> DomainResult<()> {
        if let Some(parent) = path.parent()
            && !parent.as_os_str().is_empty()
        {
            fs::create_dir_all(parent).map_err(|err| DomainError::FileSystem {
                path: parent.to_path_buf(),
                message: format!("No se pudo crear carpeta de preferencias: {err}"),
            })?;
        }
        let text = toml::to_string_pretty(self).map_err(|err| {
            DomainError::InvalidConfig(format!("Error serializando preferences.toml: {err}"))
        })?;
        fs::write(path, text).map_err(|err| DomainError::FileSystem {
            path: path.to_path_buf(),
            message: format!("No se pudo guardar preferences.toml: {err}"),
        })
    }
}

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

    pub fn default_preferences_path() -> PathBuf {
        Self::default_app_dir().join("preferences.toml")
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

        let parsed = if self
            .path
            .extension()
            .and_then(|e| e.to_str())
            .is_some_and(|e| e.eq_ignore_ascii_case("json"))
        {
            RulesConfig::from_json(&content)?
        } else {
            RulesConfig::from_toml(&content)?
        };

        // Auto-migración: si reglas.toml viene de una versión anterior (con fechas/años),
        // actualizamos los perfiles base preservando cualquier perfil clonado o regla custom_* del usuario.
        if parsed.schema_version < CURRENT_SCHEMA_VERSION {
            let migrated = migrate_config(parsed);
            let _ = self.save_config(&migrated);
            return Ok(migrated);
        }

        Ok(parsed)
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

fn migrate_config(old: RulesConfig) -> RulesConfig {
    let mut fresh = default_config();

    for old_profile in old.profiles {
        if let Some(target) = fresh.profiles.iter_mut().find(|p| p.id == old_profile.id) {
            // Preservar únicamente reglas personalizadas añadidas por el usuario
            for rule in old_profile.rules {
                if rule.id.starts_with("custom_") {
                    let _ = target.upsert_rule(rule);
                }
            }
        } else {
            // Preservar perfiles clonados o creados por el usuario
            fresh.profiles.push(old_profile);
        }
    }

    if fresh.profiles.iter().any(|p| p.id == old.active_profile_id) {
        fresh.active_profile_id = old.active_profile_id;
    }

    fresh
}

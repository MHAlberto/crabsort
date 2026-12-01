#![allow(clippy::literal_string_with_formatting_args)]

use crate::error::{DomainError, DomainResult};
use regex::Regex;
use serde::{Deserialize, Serialize};

/// Marcadores por defecto para detección y protección atómica de proyectos.
pub const DEFAULT_PROJECT_MARKERS: &[&str] = &[
    ".git",
    "Cargo.toml",
    "pyproject.toml",
    "package.json",
    "main.typ",
    "main.tex",
];

/// Tipo de extractor declarativo asociado a una regla de extensión.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum ExtractorKind {
    PdfMeta,
    OfficeXml,
    FilenameRegex,
    #[default]
    None,
}

/// Nivel de profundidad/diseño de carpetas que el usuario puede aplicar en 1 clic desde Studio.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FolderDepthPreset {
    /// 1 nivel: `{categoria}/{nombre_original}.{ext}`
    Flat,
    /// 2 niveles: `{categoria}/{anio}/{nombre_original}.{ext}`
    ByYear,
    /// 3 niveles: `{categoria}/{anio}/{mes}/{nombre_original}.{ext}`
    ByYearMonth,
    /// Académico: `{categoria}/{autor}/{anio} - {titulo}.{ext}`
    ByAuthorYear,
}

impl FolderDepthPreset {
    pub const fn template(self) -> &'static str {
        match self {
            Self::Flat => "{categoria}/{nombre_original}.{ext}",
            Self::ByYear => "{categoria}/{anio}/{nombre_original}.{ext}",
            Self::ByYearMonth => "{categoria}/{anio}/{mes}/{nombre_original}.{ext}",
            Self::ByAuthorYear => "{categoria}/{autor}/{anio} - {titulo}.{ext}",
        }
    }
}

/// Modo de perfil mostrado en la columna izquierda de la interfaz.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum ProfileMode {
    #[default]
    Basic,
    Advanced,
}

/// Regla declarativa que asocia una o más extensiones a una categoría, extractor y plantilla.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExtensionRule {
    pub id: String,
    pub name: String,
    /// Extensiones asociadas (se normalizan a minúsculas y sin punto inicial).
    pub extensions: Vec<String>,
    pub category: String,
    #[serde(default)]
    pub extractor: ExtractorKind,
    /// Plantilla de ruta destino con tokens dinámicos, ej.:
    /// `{categoria}/{autor}/{anio} - {titulo}.{ext}`
    pub destination_template: String,
    /// Expresión regular opcional sobre el nombre de archivo como respaldo o extractor principal.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub filename_regex: Option<String>,
    #[serde(default = "default_true")]
    pub enabled: bool,
    #[serde(default)]
    pub priority: i32,
}

fn default_true() -> bool {
    true
}

impl ExtensionRule {
    /// Normaliza una extensión (elimina espacios y puntos iniciales, pasa a minúsculas).
    pub fn normalize_extension(ext: &str) -> String {
        ext.trim().trim_start_matches('.').to_ascii_lowercase()
    }

    /// Comprueba si la regla coincide con una extensión dada.
    pub fn matches_extension(&self, ext: &str) -> bool {
        if !self.enabled {
            return false;
        }
        let target = Self::normalize_extension(ext);
        self.extensions
            .iter()
            .any(|candidate| Self::normalize_extension(candidate) == target)
    }

    /// Valida la regla (extensiones no vacías, plantilla válida y regex compilable si existe).
    pub fn validate(&self) -> DomainResult<()> {
        if self.id.trim().is_empty() {
            return Err(DomainError::InvalidRule(
                "El campo 'id' de la regla no puede estar vacío".into(),
            ));
        }
        if self.extensions.is_empty() {
            return Err(DomainError::InvalidRule(format!(
                "La regla '{}' debe declarar al menos una extensión",
                self.id
            )));
        }
        if self.destination_template.trim().is_empty() {
            return Err(DomainError::InvalidTemplate(format!(
                "La plantilla de destino de la regla '{}' no puede estar vacía",
                self.id
            )));
        }
        if let Some(pattern) = &self.filename_regex {
            Regex::new(pattern).map_err(|err| DomainError::InvalidRegex {
                pattern: pattern.clone(),
                message: err.to_string(),
            })?;
        }
        Ok(())
    }
}

/// Perfil de organización completo (ej. Biblioteca Matemática, Oficina, Descargas, Proyectos).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Profile {
    pub id: String,
    pub name: String,
    pub description: String,
    #[serde(default)]
    pub mode: ProfileMode,
    pub default_template: String,
    #[serde(default = "default_project_markers")]
    pub project_markers: Vec<String>,
    #[serde(default = "default_true")]
    pub protect_projects: bool,
    #[serde(default = "default_true")]
    pub apply_folder_icons: bool,
    #[serde(default = "default_project_template")]
    pub project_template: String,
    #[serde(default)]
    pub rules: Vec<ExtensionRule>,
}

fn default_project_markers() -> Vec<String> {
    DEFAULT_PROJECT_MARKERS
        .iter()
        .map(|s| (*s).to_string())
        .collect()
}

fn default_project_template() -> String {
    "Proyectos/{nombre_original}".to_string()
}

impl Profile {
    /// Busca la regla habilitada de mayor prioridad que coincida con una extensión.
    pub fn find_rule_for_extension(&self, ext: &str) -> Option<&ExtensionRule> {
        self.rules
            .iter()
            .filter(|rule| rule.matches_extension(ext))
            .max_by_key(|rule| rule.priority)
    }

    /// Añade o actualiza una regla personalizada (permite soportar extensiones arbitrarias o nuevas).
    pub fn upsert_rule(&mut self, mut rule: ExtensionRule) -> DomainResult<()> {
        rule.extensions = rule
            .extensions
            .into_iter()
            .map(|e| ExtensionRule::normalize_extension(&e))
            .filter(|e| !e.is_empty())
            .collect();
        rule.validate()?;

        if let Some(existing) = self.rules.iter_mut().find(|r| r.id == rule.id) {
            *existing = rule;
        } else {
            self.rules.push(rule);
        }
        Ok(())
    }

    /// Elimina una regla por ID. Retorna `true` si existía.
    pub fn remove_rule(&mut self, rule_id: &str) -> bool {
        let len_before = self.rules.len();
        self.rules.retain(|r| r.id != rule_id);
        self.rules.len() < len_before
    }

    /// Cambia el diseño/profundidad de carpetas de todas las reglas del perfil en 1 clic.
    pub fn apply_depth_preset(&mut self, preset: FolderDepthPreset) {
        let tpl = preset.template().to_string();
        self.default_template = tpl.clone();
        for rule in &mut self.rules {
            rule.destination_template = tpl.clone();
        }
    }

    /// Clona este perfil con un nuevo ID y nombre para personalización libre.
    pub fn clone_as(&self, new_id: impl Into<String>, new_name: impl Into<String>) -> Self {
        let mut cloned = self.clone();
        cloned.id = new_id.into();
        cloned.name = new_name.into();
        cloned.mode = ProfileMode::Advanced;
        cloned
    }
}

/// Configuración raíz declarativa (`reglas.toml` o JSON).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RulesConfig {
    #[serde(default = "default_schema_version")]
    pub schema_version: u32,
    pub active_profile_id: String,
    pub profiles: Vec<Profile>,
}

fn default_schema_version() -> u32 {
    1
}

impl RulesConfig {
    /// Deserializa y valida una configuración desde texto TOML.
    pub fn from_toml(input: &str) -> DomainResult<Self> {
        let config: Self =
            toml::from_str(input).map_err(|e| DomainError::ConfigParseToml(e.to_string()))?;
        config.validate()?;
        Ok(config)
    }

    /// Serializa la configuración a texto TOML legible.
    pub fn to_toml(&self) -> DomainResult<String> {
        toml::to_string_pretty(self).map_err(|e| DomainError::ConfigSerialize(e.to_string()))
    }

    /// Deserializa y valida una configuración desde texto JSON.
    pub fn from_json(input: &str) -> DomainResult<Self> {
        let config: Self =
            serde_json::from_str(input).map_err(|e| DomainError::ConfigParseJson(e.to_string()))?;
        config.validate()?;
        Ok(config)
    }

    /// Serializa la configuración a texto JSON legible.
    pub fn to_json(&self) -> DomainResult<String> {
        serde_json::to_string_pretty(self).map_err(|e| DomainError::ConfigSerialize(e.to_string()))
    }

    /// Valida la integridad de la configuración completa.
    pub fn validate(&self) -> DomainResult<()> {
        if self.profiles.is_empty() {
            return Err(DomainError::InvalidConfig(
                "La configuración debe incluir al menos un perfil".into(),
            ));
        }
        if !self.profiles.iter().any(|p| p.id == self.active_profile_id) {
            return Err(DomainError::ProfileNotFound(self.active_profile_id.clone()));
        }
        for profile in &self.profiles {
            if profile.id.trim().is_empty() {
                return Err(DomainError::InvalidConfig(
                    "Un perfil no puede tener 'id' vacío".into(),
                ));
            }
            for rule in &profile.rules {
                rule.validate()?;
            }
        }
        Ok(())
    }

    /// Devuelve el perfil actualmente activo.
    pub fn active_profile(&self) -> DomainResult<&Profile> {
        self.profile(&self.active_profile_id)
    }

    /// Busca un perfil por su ID.
    pub fn profile(&self, profile_id: &str) -> DomainResult<&Profile> {
        self.profiles
            .iter()
            .find(|p| p.id == profile_id)
            .ok_or_else(|| DomainError::ProfileNotFound(profile_id.to_string()))
    }

    /// Busca un perfil mutable por su ID.
    pub fn profile_mut(&mut self, profile_id: &str) -> DomainResult<&mut Profile> {
        self.profiles
            .iter_mut()
            .find(|p| p.id == profile_id)
            .ok_or_else(|| DomainError::ProfileNotFound(profile_id.to_string()))
    }

    /// Añade o actualiza una extensión personalizada en un perfil concreto.
    pub fn add_custom_rule(&mut self, profile_id: &str, rule: ExtensionRule) -> DomainResult<()> {
        let profile = self.profile_mut(profile_id)?;
        profile.upsert_rule(rule)
    }
}

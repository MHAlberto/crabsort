use std::path::PathBuf;
use thiserror::Error;
use uuid::Uuid;

/// Resultado estándar del núcleo de dominio de CrapSort.
pub type DomainResult<T> = Result<T, DomainError>;

/// Errores puros del dominio y contratos de puertos.
#[derive(Debug, Error)]
pub enum DomainError {
    #[error("Configuración inválida: {0}")]
    InvalidConfig(String),

    #[error("Error al parsear configuración TOML: {0}")]
    ConfigParseToml(String),

    #[error("Error al parsear configuración JSON: {0}")]
    ConfigParseJson(String),

    #[error("Error al serializar configuración: {0}")]
    ConfigSerialize(String),

    #[error("Perfil no encontrado: '{0}'")]
    ProfileNotFound(String),

    #[error("Regla duplicada o inválida: {0}")]
    InvalidRule(String),

    #[error("Plantilla de ruta inválida: {0}")]
    InvalidTemplate(String),

    #[error("Expresión regular inválida '{pattern}': {message}")]
    InvalidRegex { pattern: String, message: String },

    #[error("Error al extraer metadatos de '{path}': {message}")]
    MetadataExtraction { path: PathBuf, message: String },

    #[error("Error del sistema de archivos en '{path}': {message}")]
    FileSystem { path: PathBuf, message: String },

    #[error("Error de almacenamiento/historial: {0}")]
    Storage(String),

    #[error("Colisión de destino detectada: '{0}' ya existe o está duplicado en el plan")]
    Collision(PathBuf),

    #[error("El plan de organización no contiene operaciones ejecutables")]
    EmptyPlan,

    #[error("Lote de historial no encontrado: {0}")]
    BatchNotFound(Uuid),

    #[error("El lote {0} ya fue revertido previamente")]
    BatchAlreadyRolledBack(Uuid),

    #[error("Error al revertir lote {batch_id}: {message}")]
    RollbackFailed { batch_id: Uuid, message: String },
}

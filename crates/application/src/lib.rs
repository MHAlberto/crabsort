//! # `crapsort-application`
//!
//! Casos de uso de **CrapSort**:
//! - [`PlanUseCase`]: escaneo, extracción de metadatos y planificación Dry-Run (Diff) con detección de colisiones y recálculo en vivo desde el Inspector.
//! - [`ExecutePlanUseCase`]: ejecución segura y registro de lote en historial.
//! - [`RollbackUseCase`]: reversión exacta de lotes ejecutados.

pub mod executor;
pub mod planner;

pub use executor::{ExecutePlanUseCase, RollbackUseCase};
pub use planner::{PlanOptions, PlanUseCase};

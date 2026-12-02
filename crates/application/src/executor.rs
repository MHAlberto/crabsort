use chrono::Utc;
use crapsort_domain::{
    BatchRecord, DomainError, DomainResult, FileSystemPort, HistoryRepository, MoveRecord,
    OrganizationPlan, PlannedAction,
};
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use uuid::Uuid;

/// Caso de uso: Ejecución segura de un plan Dry-Run con registro de lote en historial (SQLite).
pub struct ExecutePlanUseCase<F, H> {
    fs: F,
    history: H,
}

impl<F, H> ExecutePlanUseCase<F, H>
where
    F: FileSystemPort,
    H: HistoryRepository,
{
    pub fn new(fs: F, history: H) -> Self {
        Self { fs, history }
    }

    /// Aplica únicamente las operaciones `PlannedAction::Move` y registra el lote para Rollback.
    pub fn execute(&self, plan: &OrganizationPlan) -> DomainResult<BatchRecord> {
        let movable: Vec<_> = plan
            .operations
            .iter()
            .filter(|op| op.action == PlannedAction::Move)
            .collect();

        if movable.is_empty() {
            return Err(DomainError::EmptyPlan);
        }

        let mut completed_moves = Vec::with_capacity(movable.len());
        let mut created_dirs: HashSet<PathBuf> = HashSet::new();

        for op in movable {
            if self.fs.exists(&op.destination) {
                // Evita sobreescribir archivos que hayan aparecido después del Dry-Run
                continue;
            }
            if let Some(parent) = op.destination.parent()
                && created_dirs.insert(parent.to_path_buf())
                && let Err(err) = self.fs.create_dir_all(parent)
            {
                self.save_partial_batch(plan, completed_moves);
                return Err(err);
            }
            if let Err(err) = self.fs.move_entry(&op.source, &op.destination) {
                // Si un archivo estaba bloqueado o falló a mitad del lote,
                // guardar lo ya movido en SQLite para no perder el Rollback.
                self.save_partial_batch(plan, completed_moves);
                return Err(err);
            }
            completed_moves.push(MoveRecord {
                source: op.source.clone(),
                destination: op.destination.clone(),
                is_directory: op.is_directory,
            });
        }

        if completed_moves.is_empty() {
            return Err(DomainError::EmptyPlan);
        }

        let batch = BatchRecord {
            id: Uuid::new_v4(),
            timestamp: Utc::now(),
            profile_id: plan.profile_id.clone(),
            root_dir: plan.root_dir.clone(),
            moves: completed_moves,
            rolled_back: false,
        };

        self.history.save_batch(&batch)?;
        Ok(batch)
    }

    fn save_partial_batch(&self, plan: &OrganizationPlan, completed_moves: Vec<MoveRecord>) {
        if completed_moves.is_empty() {
            return;
        }
        let partial = BatchRecord {
            id: Uuid::new_v4(),
            timestamp: Utc::now(),
            profile_id: plan.profile_id.clone(),
            root_dir: plan.root_dir.clone(),
            moves: completed_moves,
            rolled_back: false,
        };
        let _ = self.history.save_batch(&partial);
    }
}

/// Caso de uso: Deshacer lote (Rollback exacto en orden inverso).
pub struct RollbackUseCase<F, H> {
    fs: F,
    history: H,
}

impl<F, H> RollbackUseCase<F, H>
where
    F: FileSystemPort,
    H: HistoryRepository,
{
    pub fn new(fs: F, history: H) -> Self {
        Self { fs, history }
    }

    /// Revierte exactamente todos los movimientos de un lote guardado en SQLite.
    pub fn rollback(&self, batch_id: Uuid) -> DomainResult<BatchRecord> {
        let mut batch = self
            .history
            .get_batch(batch_id)?
            .ok_or(DomainError::BatchNotFound(batch_id))?;

        if batch.rolled_back {
            return Err(DomainError::BatchAlreadyRolledBack(batch_id));
        }

        let mut restored_parents: HashSet<PathBuf> = HashSet::new();
        let mut dirty_dest_dirs: HashSet<PathBuf> = HashSet::new();

        for mv in batch.moves.iter().rev() {
            if !self.fs.exists(&mv.destination) {
                return Err(DomainError::RollbackFailed {
                    batch_id,
                    message: format!(
                        "No se encontró '{}' para restaurar a '{}'",
                        mv.destination.display(),
                        mv.source.display()
                    ),
                });
            }
            if let Some(parent) = mv.source.parent()
                && restored_parents.insert(parent.to_path_buf())
            {
                self.fs.create_dir_all(parent)?;
            }
            self.fs.move_entry(&mv.destination, &mv.source)?;
            if let Some(dest_parent) = mv.destination.parent() {
                dirty_dest_dirs.insert(dest_parent.to_path_buf());
            }
        }

        for dir in dirty_dest_dirs {
            cleanup_empty_parents(&self.fs, Some(&dir), &batch.root_dir);
        }

        self.history.mark_rolled_back(batch_id)?;
        batch.rolled_back = true;
        Ok(batch)
    }
}

fn cleanup_empty_parents<F: FileSystemPort>(fs: &F, start: Option<&Path>, stop_at: &Path) {
    let mut current = start;
    while let Some(dir) = current {
        if dir == stop_at || !dir.starts_with(stop_at) {
            break;
        }
        let _ = fs.remove_empty_dir(dir);
        current = dir.parent();
    }
}

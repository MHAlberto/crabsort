use chrono::{DateTime, Utc};
use crapsort_domain::{BatchRecord, DomainError, DomainResult, HistoryRepository, MoveRecord};
use rusqlite::{Connection, params};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use uuid::Uuid;

/// Repositorio de historial de lotes respaldado por SQLite para Rollback exacto.
pub struct SqliteHistoryRepository {
    conn: Mutex<Connection>,
}

impl SqliteHistoryRepository {
    /// Abre (o crea) la base de datos SQLite en la ruta especificada.
    pub fn open(path: &Path) -> DomainResult<Self> {
        if let Some(parent) = path.parent()
            && !parent.as_os_str().is_empty()
        {
            std::fs::create_dir_all(parent).map_err(|err| {
                DomainError::Storage(format!("No se pudo crear directorio de SQLite: {err}"))
            })?;
        }
        let conn = Connection::open(path)
            .map_err(|err| DomainError::Storage(format!("Error al abrir SQLite: {err}")))?;
        let repo = Self {
            conn: Mutex::new(conn),
        };
        repo.init_schema()?;
        Ok(repo)
    }

    /// Crea una base de datos SQLite en memoria (ideal para pruebas unitarias e integración).
    pub fn open_in_memory() -> DomainResult<Self> {
        let conn = Connection::open_in_memory().map_err(|err| {
            DomainError::Storage(format!("Error al abrir SQLite en memoria: {err}"))
        })?;
        let repo = Self {
            conn: Mutex::new(conn),
        };
        repo.init_schema()?;
        Ok(repo)
    }

    fn init_schema(&self) -> DomainResult<()> {
        let conn = self
            .conn
            .lock()
            .map_err(|_| DomainError::Storage("Mutex de SQLite envenenado".into()))?;
        conn.execute_batch(
            r#"
            CREATE TABLE IF NOT EXISTS batches (
                id TEXT PRIMARY KEY,
                timestamp TEXT NOT NULL,
                profile_id TEXT NOT NULL,
                root_dir TEXT NOT NULL,
                rolled_back INTEGER NOT NULL DEFAULT 0
            );
            CREATE TABLE IF NOT EXISTS batch_moves (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                batch_id TEXT NOT NULL,
                seq INTEGER NOT NULL,
                source TEXT NOT NULL,
                destination TEXT NOT NULL,
                is_directory INTEGER NOT NULL DEFAULT 0,
                FOREIGN KEY (batch_id) REFERENCES batches(id) ON DELETE CASCADE
            );
            CREATE INDEX IF NOT EXISTS idx_batch_moves_batch_id ON batch_moves(batch_id, seq);
            "#,
        )
        .map_err(|err| DomainError::Storage(format!("Error al inicializar esquema SQLite: {err}")))
    }

    fn load_moves(conn: &Connection, batch_id: &str) -> DomainResult<Vec<MoveRecord>> {
        let mut stmt = conn
            .prepare(
                "SELECT source, destination, is_directory
                 FROM batch_moves
                 WHERE batch_id = ?1
                 ORDER BY seq ASC",
            )
            .map_err(|err| DomainError::Storage(err.to_string()))?;

        let rows = stmt
            .query_map(params![batch_id], |row| {
                let source: String = row.get(0)?;
                let destination: String = row.get(1)?;
                let is_dir: i64 = row.get(2)?;
                Ok(MoveRecord {
                    source: PathBuf::from(source),
                    destination: PathBuf::from(destination),
                    is_directory: is_dir != 0,
                })
            })
            .map_err(|err| DomainError::Storage(err.to_string()))?;

        let mut moves = Vec::new();
        for row in rows {
            moves.push(row.map_err(|err| DomainError::Storage(err.to_string()))?);
        }
        Ok(moves)
    }
}

impl HistoryRepository for SqliteHistoryRepository {
    fn save_batch(&self, batch: &BatchRecord) -> DomainResult<()> {
        let mut conn = self
            .conn
            .lock()
            .map_err(|_| DomainError::Storage("Mutex de SQLite envenenado".into()))?;
        let tx = conn
            .transaction()
            .map_err(|err| DomainError::Storage(err.to_string()))?;

        let batch_id = batch.id.to_string();
        tx.execute(
            "INSERT INTO batches (id, timestamp, profile_id, root_dir, rolled_back)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            params![
                batch_id,
                batch.timestamp.to_rfc3339(),
                batch.profile_id,
                batch.root_dir.to_string_lossy().to_string(),
                i64::from(batch.rolled_back),
            ],
        )
        .map_err(|err| DomainError::Storage(err.to_string()))?;

        for (seq, mv) in batch.moves.iter().enumerate() {
            tx.execute(
                "INSERT INTO batch_moves (batch_id, seq, source, destination, is_directory)
                 VALUES (?1, ?2, ?3, ?4, ?5)",
                params![
                    batch_id,
                    seq as i64,
                    mv.source.to_string_lossy().to_string(),
                    mv.destination.to_string_lossy().to_string(),
                    i64::from(mv.is_directory),
                ],
            )
            .map_err(|err| DomainError::Storage(err.to_string()))?;
        }

        tx.commit()
            .map_err(|err| DomainError::Storage(err.to_string()))
    }

    fn list_batches(&self, limit: usize) -> DomainResult<Vec<BatchRecord>> {
        let conn = self
            .conn
            .lock()
            .map_err(|_| DomainError::Storage("Mutex de SQLite envenenado".into()))?;

        let mut stmt = conn
            .prepare(
                "SELECT id, timestamp, profile_id, root_dir, rolled_back
                 FROM batches
                 ORDER BY timestamp DESC
                 LIMIT ?1",
            )
            .map_err(|err| DomainError::Storage(err.to_string()))?;

        let raw_rows: Vec<(String, String, String, String, i64)> = stmt
            .query_map(params![limit as i64], |row| {
                Ok((
                    row.get(0)?,
                    row.get(1)?,
                    row.get(2)?,
                    row.get(3)?,
                    row.get(4)?,
                ))
            })
            .map_err(|err| DomainError::Storage(err.to_string()))?
            .collect::<Result<Vec<_>, _>>()
            .map_err(|err| DomainError::Storage(err.to_string()))?;

        let mut batches = Vec::with_capacity(raw_rows.len());
        for (id_str, ts_str, profile_id, root_dir, rolled_back) in raw_rows {
            let id = Uuid::parse_str(&id_str)
                .map_err(|err| DomainError::Storage(format!("UUID inválido en SQLite: {err}")))?;
            let timestamp = DateTime::parse_from_rfc3339(&ts_str)
                .map(|dt| dt.with_timezone(&Utc))
                .map_err(|err| {
                    DomainError::Storage(format!("Timestamp inválido en SQLite: {err}"))
                })?;
            let moves = Self::load_moves(&conn, &id_str)?;
            batches.push(BatchRecord {
                id,
                timestamp,
                profile_id,
                root_dir: PathBuf::from(root_dir),
                moves,
                rolled_back: rolled_back != 0,
            });
        }

        Ok(batches)
    }

    fn get_batch(&self, id: Uuid) -> DomainResult<Option<BatchRecord>> {
        let conn = self
            .conn
            .lock()
            .map_err(|_| DomainError::Storage("Mutex de SQLite envenenado".into()))?;
        let id_str = id.to_string();

        let mut stmt = conn
            .prepare(
                "SELECT timestamp, profile_id, root_dir, rolled_back
                 FROM batches
                 WHERE id = ?1",
            )
            .map_err(|err| DomainError::Storage(err.to_string()))?;

        let mut rows = stmt
            .query(params![id_str])
            .map_err(|err| DomainError::Storage(err.to_string()))?;

        let Some(row) = rows
            .next()
            .map_err(|err| DomainError::Storage(err.to_string()))?
        else {
            return Ok(None);
        };

        let ts_str: String = row
            .get(0)
            .map_err(|err| DomainError::Storage(err.to_string()))?;
        let profile_id: String = row
            .get(1)
            .map_err(|err| DomainError::Storage(err.to_string()))?;
        let root_dir: String = row
            .get(2)
            .map_err(|err| DomainError::Storage(err.to_string()))?;
        let rolled_back: i64 = row
            .get(3)
            .map_err(|err| DomainError::Storage(err.to_string()))?;

        let timestamp = DateTime::parse_from_rfc3339(&ts_str)
            .map(|dt| dt.with_timezone(&Utc))
            .map_err(|err| DomainError::Storage(err.to_string()))?;
        let moves = Self::load_moves(&conn, &id_str)?;

        Ok(Some(BatchRecord {
            id,
            timestamp,
            profile_id,
            root_dir: PathBuf::from(root_dir),
            moves,
            rolled_back: rolled_back != 0,
        }))
    }

    fn mark_rolled_back(&self, id: Uuid) -> DomainResult<()> {
        let conn = self
            .conn
            .lock()
            .map_err(|_| DomainError::Storage("Mutex de SQLite envenenado".into()))?;
        let updated = conn
            .execute(
                "UPDATE batches SET rolled_back = 1 WHERE id = ?1",
                params![id.to_string()],
            )
            .map_err(|err| DomainError::Storage(err.to_string()))?;
        if updated == 0 {
            return Err(DomainError::BatchNotFound(id));
        }
        Ok(())
    }
}

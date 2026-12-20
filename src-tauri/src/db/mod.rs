//! Database layer
//!
//! SQLite access with connection pooling and migrations.

use rusqlite::{Connection, Result as SqlResult, Transaction};
use rusqlite_migration::{Migrations, M};
use std::path::Path;
use std::sync::{Arc, Mutex};

use crate::error::AppError;

/// Database migrations (lazy initialized)
fn get_migrations() -> Migrations<'static> {
    Migrations::new(vec![M::up(include_str!("../../migrations/0001_init.sql"))])
}

/// Database connection pool
pub struct Db {
    conn: Arc<Mutex<Connection>>,
}

impl Db {
    /// Open database at path
    pub fn open<P: AsRef<Path>>(path: P) -> Result<Self, AppError> {
        let conn = Connection::open(path.as_ref()).map_err(|e| AppError::Db(e.to_string()))?;

        // Apply migrations
        let mut conn = conn;
        get_migrations()
            .to_latest(&mut conn)
            .map_err(|e| AppError::Db(e.to_string()))?;

        // Set PRAGMAs
        conn.execute_batch("PRAGMA foreign_keys = ON; PRAGMA journal_mode = WAL; PRAGMA synchronous = NORMAL; PRAGMA busy_timeout = 5000;")
            .map_err(|e| AppError::Db(e.to_string()))?;

        Ok(Self {
            conn: Arc::new(Mutex::new(conn)),
        })
    }

    /// Open in-memory database (for testing)
    #[cfg(test)]
    pub fn open_in_memory() -> Result<Self, AppError> {
        let mut conn = Connection::open_in_memory().map_err(|e| AppError::Db(e.to_string()))?;

        // Apply migrations
        get_migrations()
            .to_latest(&mut conn)
            .map_err(|e| AppError::Db(e.to_string()))?;

        // Set PRAGMAs
        conn.execute_batch("PRAGMA foreign_keys = ON; PRAGMA journal_mode = WAL; PRAGMA synchronous = NORMAL; PRAGMA busy_timeout = 5000;")
            .map_err(|e| AppError::Db(e.to_string()))?;

        Ok(Self {
            conn: Arc::new(Mutex::new(conn)),
        })
    }

    /// Execute a transaction
    pub fn transaction<F, R>(&self, f: F) -> Result<R, AppError>
    where
        F: FnOnce(&mut Transaction<'_>) -> Result<R, AppError>,
    {
        let mut conn = self.conn.lock().unwrap();
        let mut tx = conn
            .transaction()
            .map_err(|e| AppError::Db(e.to_string()))?;

        let result = f(&mut tx);

        if result.is_ok() {
            tx.commit().map_err(|e| AppError::Db(e.to_string()))?;
        }

        result
    }

    /// Get a read-only connection for queries
    pub fn query<F, R>(&self, f: F) -> Result<R, AppError>
    where
        F: FnOnce(&Connection) -> SqlResult<R>,
    {
        let conn = self.conn.lock().unwrap();
        f(&conn).map_err(|e| AppError::Db(e.to_string()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_in_memory_db() {
        let db = Db::open_in_memory().unwrap();
        assert!(db.query(|_| Ok(())).is_ok());
    }
}

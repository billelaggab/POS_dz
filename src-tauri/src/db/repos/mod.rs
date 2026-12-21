//! Repository layer for database access
//!
//! Provides typed get/set interfaces for settings and counters.

pub mod counters;
pub mod settings;

use crate::error::AppError;
use rusqlite::Transaction;
use uuid::Uuid;

/// Helper to generate UUID v7 (timestamp-based, sortable)
pub fn new_id() -> String {
    Uuid::now_v7().to_string()
}

/// Helper to execute a transaction and convert errors
pub fn with_tx<T, F>(tx: &mut Transaction<'_>, f: F) -> Result<T, AppError>
where
    F: FnOnce(&mut Transaction<'_>) -> rusqlite::Result<T>,
{
    f(tx).map_err(|e| AppError::Db(e.to_string()))
}

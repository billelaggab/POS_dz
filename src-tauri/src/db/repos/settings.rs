//! Settings repository
//!
//! Typed get/set for application settings with defaults.

use crate::error::AppError;
use rusqlite::OptionalExtension;
use serde::{de::DeserializeOwned, Serialize};

use super::super::Db;

/// Default settings implementation
pub struct Settings {
    db: Db,
}

impl Settings {
    pub fn new(db: Db) -> Self {
        Self { db }
    }

    /// Get a setting value, deserializing from JSON
    pub fn get<T: DeserializeOwned>(&self, key: &str) -> Result<Option<T>, AppError> {
        let result = self.db.query(|conn| {
            conn.query_row("SELECT value FROM settings WHERE key = ?", [key], |row| {
                row.get::<_, String>(0)
            })
            .optional()
        });

        let result = result?;

        match result {
            Some(v) => {
                let value: T =
                    serde_json::from_str(&v).map_err(|e| AppError::Internal(e.to_string()))?;
                Ok(Some(value))
            }
            None => Ok(None),
        }
    }

    /// Set a setting value, serializing to JSON
    pub fn set<T: Serialize>(&self, _key: &str, value: &T) -> Result<(), AppError> {
        let json = serde_json::to_string(value).map_err(|e| AppError::Internal(e.to_string()))?;

        self.db.transaction(|tx| {
            tx.execute(
                "INSERT INTO settings (key, value) VALUES (?, ?)
                 ON CONFLICT(key) DO UPDATE SET value = excluded.value",
                [_key, &json],
            )
            .map(|_| ())
            .map_err(|e| AppError::Db(e.to_string()))
        })
    }

    /// Get or set a default value
    pub fn get_or_set<T: DeserializeOwned + Serialize + Clone>(
        &self,
        key: &str,
        default: T,
    ) -> Result<T, AppError> {
        match self.get(key)? {
            Some(value) => Ok(value),
            None => {
                self.set(key, &default)?;
                Ok(default)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_settings_set_and_get() {
        let db = Db::open_in_memory().unwrap();
        let settings = Settings::new(db);

        let value = serde_json::Value::String("test_value".to_string());
        settings.set("test_key", &value).unwrap();

        let result: Option<String> = settings.get("test_key").unwrap();
        assert_eq!(result, Some("test_value".to_string()));
    }

    #[test]
    fn test_settings_get_or_set_default() {
        let db = Db::open_in_memory().unwrap();
        let settings = Settings::new(db);

        let result: String = settings
            .get_or_set("new_key", "default_value".to_string())
            .unwrap();
        assert_eq!(result, "default_value");

        // Second call should return the stored value
        let result2: String = settings
            .get_or_set("new_key", "other_default".to_string())
            .unwrap();
        assert_eq!(result2, "default_value");
    }
}

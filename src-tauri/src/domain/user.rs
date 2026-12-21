//! User entity and business logic for POS authentication
//!
//! Handles password hashing, PIN validation, and role-based access.

use argon2::{Argon2, PasswordHash, PasswordHasher, PasswordVerifier};
use rusqlite::Transaction;
use uuid::Uuid;

use super::permission::Role;
use crate::error::AppError;

/// User data for creation
#[derive(Debug, Clone)]
pub struct CreateUser {
    pub username: String,
    pub password: String,
    pub role: Role,
    pub display_name: String,
    pub language: Option<String>, // ar/fr/en
    pub pin: Option<String>,      // 4-6 digit PIN
}

/// User data for update
#[derive(Debug, Clone)]
pub struct UpdateUser {
    pub display_name: Option<String>,
    pub language: Option<String>,
    pub role: Option<Role>,
    pub is_active: Option<bool>,
}

/// Hashed password using argon2id
#[derive(Debug, Clone, PartialEq)]
pub struct HashedPassword(pub String);

impl HashedPassword {
    /// Hash a password using argon2id
    pub fn hash(password: &str) -> Result<Self, UserError> {
        let password_hash: PasswordHash = Argon2::default()
            .hash_password(password.as_bytes())
            .map_err(|e| UserError::HashError(e.to_string()))?;

        Ok(HashedPassword(password_hash.to_string()))
    }

    /// Verify a password against this hash
    pub fn verify(&self, password: &str) -> Result<bool, UserError> {
        let password_hash: Result<PasswordHash, _> = self.0.parse();
        let password_hash = match password_hash {
            Ok(h) => h,
            Err(e) => return Err(UserError::ParseError(e.to_string())),
        };

        Ok(Argon2::default()
            .verify_password(password.as_bytes(), &password_hash)
            .is_ok())
    }
}

/// User error types
#[derive(Debug, thiserror::Error)]
pub enum UserError {
    #[error("Hash error: {0}")]
    HashError(String),
    #[error("Parse error: {0}")]
    ParseError(String),
    #[error("Verify error: {0}")]
    VerifyError(String),
    #[error("Invalid PIN format")]
    InvalidPin,
    #[error("Username already exists")]
    UsernameExists,
    #[error("User not found")]
    UserNotFound,
    #[error("Wrong password")]
    WrongPassword,
    #[error("User inactive")]
    UserInactive,
    #[error("Database error: {0}")]
    Database(String),
}

impl From<rusqlite::Error> for UserError {
    fn from(e: rusqlite::Error) -> Self {
        UserError::Database(e.to_string())
    }
}

impl From<UserError> for crate::error::AppError {
    fn from(e: UserError) -> Self {
        crate::error::AppError::Internal(e.to_string())
    }
}

/// Failed login tracking for throttling
#[derive(Debug, Clone)]
pub struct FailedLoginTracker {
    attempts: u32,
    last_attempt: std::time::SystemTime,
    backoff_ms: u64,
}

impl FailedLoginTracker {
    pub fn new() -> Self {
        Self {
            attempts: 0,
            last_attempt: std::time::SystemTime::UNIX_EPOCH,
            backoff_ms: 0,
        }
    }

    /// Check if login is allowed (not throttled)
    pub fn is_allowed(&self) -> bool {
        let now = std::time::SystemTime::now();
        matches!(now.duration_since(self.last_attempt), Ok(elapsed) if elapsed.as_millis() >= self.backoff_ms as u128)
    }

    /// Record a failed login and update backoff
    pub fn record_failure(&mut self) {
        self.attempts += 1;
        self.last_attempt = std::time::SystemTime::now();
        // Exponential backoff: 1s, 2s, 4s, 8s, 16s, 30s (max)
        self.backoff_ms = std::cmp::min(1000u64 << self.attempts.saturating_sub(1), 30_000);
    }

    /// Reset on successful login
    pub fn reset(&mut self) {
        self.attempts = 0;
        self.backoff_ms = 0;
    }

    /// Get backoff duration in milliseconds
    pub fn backoff_ms(&self) -> u64 {
        self.backoff_ms
    }

    /// Get number of failed attempts
    pub fn attempts(&self) -> u32 {
        self.attempts
    }
}

impl Default for FailedLoginTracker {
    fn default() -> Self {
        Self::new()
    }
}

/// Repository for user operations
pub struct UserRepository;

impl UserRepository {
    /// Create a new user
    pub fn create(tx: &Transaction<'_>, user: &CreateUser) -> Result<String, AppError> {
        let password_hash = HashedPassword::hash(&user.password)
            .map_err(|e| AppError::Internal(format!("Password hash error: {}", e)))?;

        let now = chrono::Utc::now().timestamp_millis();
        let user_id = Uuid::now_v7().to_string();

        let language = user.language.as_deref();
        let pin_hash_str = user
            .pin
            .as_ref()
            .map(|pin| HashedPassword::hash(pin).map(|h| h.0));
        let pin_hash: Option<String> = pin_hash_str
            .map(|opt| opt.map(|h| h.to_string()))
            .transpose()
            .map_err(|e| AppError::Internal(format!("PIN hash error: {}", e)))?;

        tx.execute(
            "INSERT INTO users (id, username, display_name, password_hash, pin_hash, role, language, created_at, is_active)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, 1)",
            (
                &user_id,
                &user.username,
                &user.display_name,
                &password_hash.0,
                &pin_hash,
                &user.role.to_string(),
                language,
                &now,
            ),
        )
        .map_err(|e| AppError::Db(e.to_string()))?;

        Ok(user_id)
    }

    /// Get user by username
    pub fn get_by_username(tx: &Transaction<'_>, username: &str) -> Result<Option<User>, AppError> {
        use rusqlite::OptionalExtension;

        tx.prepare("SELECT id, username, password_hash, pin_hash, role, display_name, language, is_active, created_at FROM users WHERE username = ?1 AND deleted_at IS NULL")?
            .query_row(
                [username],
                |row| {
                    Ok(User {
                        id: row.get(0)?,
                        username: row.get(1)?,
                        password_hash: row.get(2)?,
                        pin_hash: row.get(3)?,
                        role: row.get(4)?, // Uses FromSql for Role
                        display_name: row.get(5)?,
                        language: row.get(6)?,
                        is_active: row.get(7)?,
                        created_at: row.get(8)?,
                    })
                }
            )
            .optional()
            .map_err(|e| AppError::Db(e.to_string()))
    }

    /// Get user by ID
    pub fn get_by_id(tx: &Transaction<'_>, user_id: &str) -> Result<Option<User>, AppError> {
        use rusqlite::OptionalExtension;

        tx.prepare("SELECT id, username, password_hash, pin_hash, role, display_name, language, is_active, created_at FROM users WHERE id = ?1 AND deleted_at IS NULL")?
            .query_row(
                [user_id],
                |row| {
                    Ok(User {
                        id: row.get(0)?,
                        username: row.get(1)?,
                        password_hash: row.get(2)?,
                        pin_hash: row.get(3)?,
                        role: row.get(4)?, // Uses FromSql for Role
                        display_name: row.get(5)?,
                        language: row.get(6)?,
                        is_active: row.get(7)?,
                        created_at: row.get(8)?,
                    })
                }
            )
            .optional()
            .map_err(|e| AppError::Db(e.to_string()))
    }

    /// Update user
    pub fn update(
        tx: &Transaction<'_>,
        user_id: &str,
        update: &UpdateUser,
    ) -> Result<(), AppError> {
        let now = chrono::Utc::now().timestamp_millis();

        let mut sets: Vec<String> = Vec::new();
        let mut params: Vec<Box<dyn rusqlite::ToSql>> = Vec::new();

        if let Some(ref name) = update.display_name {
            sets.push("display_name".to_string());
            params.push(Box::new(name.clone()));
        }
        if let Some(ref lang) = update.language {
            if !sets.is_empty() {
                sets.push(",".to_string());
            }
            sets.push("language".to_string());
            params.push(Box::new(lang.clone()));
        }
        if let Some(role) = update.role {
            if !sets.is_empty() {
                sets.push(",".to_string());
            }
            sets.push("role".to_string());
            params.push(Box::new(role.to_string()));
        }
        if let Some(is_active) = update.is_active {
            if !sets.is_empty() {
                sets.push(",".to_string());
            }
            sets.push("is_active".to_string());
            params.push(Box::new(if is_active { 1i32 } else { 0i32 }));
        }

        if sets.is_empty() {
            return Ok(());
        }

        sets.push("updated_at".to_string());
        params.push(Box::new(now));

        let sql = format!(
            "UPDATE users SET {} WHERE id = ? AND deleted_at IS NULL",
            sets.join(", ")
        );

        let mut full_params: Vec<&dyn rusqlite::ToSql> =
            params.iter().map(|p| p.as_ref()).collect();
        full_params.insert(0, &user_id as &dyn rusqlite::ToSql);

        tx.execute(&sql, full_params.as_slice())
            .map_err(|e| AppError::Db(e.to_string()))?;
        Ok(())
    }

    /// Deactivate user (soft delete)
    pub fn deactivate(tx: &Transaction<'_>, user_id: &str) -> Result<(), AppError> {
        let now = chrono::Utc::now().timestamp_millis();
        tx.execute(
            "UPDATE users SET deleted_at = ?, is_active = 0 WHERE id = ? AND deleted_at IS NULL",
            (&now, user_id),
        )
        .map_err(|e| AppError::Db(e.to_string()))?;
        Ok(())
    }

    /// Verify password for user
    pub fn verify_password(user: &User, password: &str) -> Result<bool, UserError> {
        let hash = HashedPassword(user.password_hash.clone());
        hash.verify(password)
    }

    /// Verify PIN for user
    pub fn verify_pin(user: &User, pin: &str) -> Result<bool, UserError> {
        let Some(pin_hash) = &user.pin_hash else {
            return Ok(false);
        };
        let hash = HashedPassword(pin_hash.clone());
        hash.verify(pin)
    }
}

/// User entity
#[derive(Debug, Clone)]
pub struct User {
    pub id: String,
    pub username: String,
    pub password_hash: String,
    pub pin_hash: Option<String>,
    pub role: Role,
    pub display_name: String,
    pub language: String,
    pub is_active: bool,
    pub created_at: i64,
}

impl User {
    /// Check if user can override (manager or admin)
    pub fn can_override(&self) -> bool {
        matches!(self.role, Role::Manager | Role::Admin)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_role_display() {
        assert_eq!(Role::Cashier.to_string(), "cashier");
        assert_eq!(Role::Manager.to_string(), "manager");
        assert_eq!(Role::Admin.to_string(), "admin");
    }

    #[test]
    fn test_password_hash_verify() {
        let password = "test_password_123";
        let hash = HashedPassword::hash(password).unwrap();

        // Correct password should verify
        assert!(hash.verify(password).unwrap());

        // Wrong password should fail
        assert!(!hash.verify("wrong_password").unwrap());
    }

    #[test]
    fn test_failed_login_tracker() {
        let mut tracker = FailedLoginTracker::new();

        // Initially allowed
        assert!(tracker.is_allowed());

        // Record failures
        tracker.record_failure();
        assert_eq!(tracker.attempts(), 1);

        tracker.record_failure();
        assert_eq!(tracker.attempts(), 2);

        // Reset after success
        tracker.reset();
        assert_eq!(tracker.attempts(), 0);
        assert!(tracker.is_allowed());
    }

    #[test]
    fn test_backoff_exponential() {
        let mut tracker = FailedLoginTracker::new();

        // After first failure: 1s backoff
        tracker.record_failure();
        assert_eq!(tracker.backoff_ms(), 1000);

        // After second: 2s
        tracker.record_failure();
        assert_eq!(tracker.backoff_ms(), 2000);

        // After third: 4s
        tracker.record_failure();
        assert_eq!(tracker.backoff_ms(), 4000);

        // Test that it caps at 30s
        for _ in 0..10 {
            tracker.record_failure();
        }
        assert!(tracker.backoff_ms() <= 30_000);
    }
}

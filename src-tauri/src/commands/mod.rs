//! Tauri Commands (API handlers)
//!
//! Thin wrappers that validate input, check permissions, call domain/db, and map errors.

mod login;

pub use login::*;

/// Require permission for the current session
pub fn require(
    _session: &crate::AppState,
    _perm: crate::domain::Permission,
) -> Result<(), crate::AppError> {
    // TODO: Implement permission checking
    Ok(())
}

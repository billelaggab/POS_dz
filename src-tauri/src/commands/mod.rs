//! Tauri Commands (API handlers)
//!
//! Thin wrappers that validate input, check permissions, call domain/db, and map errors.

mod login;

pub use login::*;

use crate::domain::Permission;
use crate::{AppError, AppState};

/// Require permission for the current session
pub fn require(state: &AppState, perm: Permission) -> Result<(), AppError> {
    // Check authentication
    let user = state
        .session
        .current_user()
        .ok_or(AppError::Unauthenticated)?;

    // Check role-based permission
    let has_perm = crate::domain::has_permission(user.role, perm);
    if !has_perm {
        return Err(AppError::Forbidden);
    }

    Ok(())
}

//! Login command handlers

use crate::{AppError, AppState};
use tauri::State;

/// Login with username and password
#[tauri::command]
pub async fn login(
    _state: State<'_, AppState>,
    username: String,
    password: String,
) -> Result<String, AppError> {
    // Validate input
    if username.is_empty() || password.is_empty() {
        return Err(AppError::Validation);
    }

    // TODO: Implement actual authentication logic
    // This is a placeholder for Phase 3

    Ok("login_success".to_string())
}

/// Login with PIN (quick switch for manager override)
#[tauri::command]
pub async fn login_pin(
    _state: State<'_, AppState>,
    _pin: String,
) -> Result<String, AppError> {
    // TODO: Implement PIN authentication
    // This is a placeholder for Phase 3

    Ok("pin_login_success".to_string())
}

/// Logout current user
#[tauri::command]
pub async fn logout(_state: State<'_, AppState>) -> Result<(), AppError> {
    // TODO: Implement logout
    Ok(())
}

/// Get current authenticated user
#[tauri::command]
pub async fn current_user(_state: State<'_, AppState>) -> Result<String, AppError> {
    // TODO: Implement current user retrieval
    Ok("anonymous".to_string())
}

/// Get product catalog for search (loaded into frontend memory)
#[tauri::command]
pub async fn get_catalog(_state: State<'_, AppState>) -> Result<String, AppError> {
    // TODO: Implement catalog export
    Ok("{}".to_string())
}
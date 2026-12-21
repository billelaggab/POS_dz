//! Login command handlers

use crate::domain::{CreateUser, Role, User, UserRepository};
use crate::error::AppError;
use crate::AppState;
use serde::Serialize;
use tauri::State;

/// Login with username and password
#[tauri::command]
pub async fn login(
    state: State<'_, AppState>,
    username: String,
    password: String,
) -> Result<LoginResponse, tauri::Error> {
    // Validate input
    if username.is_empty() || password.is_empty() {
        return Err(AppError::Validation.into());
    }

    // Check if already authenticated
    if state.session.is_authenticated() {
        return Err(AppError::Validation.into());
    }

    // Get user from database
    let user = state
        .db
        .lock()
        .map_err(|e| AppError::Internal(format!("DB lock error: {}", e)))?
        .transaction(|tx| UserRepository::get_by_username(tx, &username))?;

    let user = match user {
        Some(u) => u,
        None => return Err(AppError::InvalidCredentials.into()),
    };

    // Check if user is active
    if !user.is_active {
        return Err(AppError::InvalidCredentials.into());
    }

    // Verify password
    let verified = UserRepository::verify_password(&user, &password)
        .map_err(|e| tauri::Error::from(AppError::from(e)))?;
    if !verified {
        // Record failed login attempt
        // In a full implementation, we'd use a rate limiter keyed by username
        // For now, we just return the error
        return Err(AppError::InvalidCredentials.into());
    }

    // Get language preference from user (default to Arabic for Algeria)
    let current_user = crate::domain::User {
        display_name: user.display_name.clone(),
        id: user.id.clone(),
        username: user.username.clone(),
        password_hash: user.password_hash.clone(),
        pin_hash: user.pin_hash.clone(),
        role: user.role,
        language: user.language.clone(),
        is_active: user.is_active,
        created_at: user.created_at,
    };

    // Authenticate and store in session
    state.session.authenticate(current_user);

    Ok(LoginResponse {
        username: user.username,
        role: user.role.to_string(),
        display_name: user.display_name,
    })
}

/// Login with PIN (quick switch for manager override)
#[tauri::command]
pub async fn login_pin(
    state: State<'_, AppState>,
    pin: String,
) -> Result<PinLoginResponse, tauri::Error> {
    // Validate PIN format (4-6 digits)
    if pin.len() < 4 || pin.len() > 6 {
        return Err(AppError::Validation.into());
    }
    if !pin.chars().all(|c| c.is_ascii_digit()) {
        return Err(AppError::Validation.into());
    }

    // Get all manager/admin users and check PIN
    // For efficiency, in production we'd have an index on users by PIN
    let users = state.db
        .lock()
        .map_err(|e| AppError::Internal(format!("DB lock error: {}", e)))?
        .query(|conn| {
            conn.prepare(
                "SELECT id, username, password_hash, pin_hash, role, display_name, language, is_active, created_at \
                 FROM users WHERE role IN ('manager', 'admin') AND is_active = 1 AND pin_hash IS NOT NULL",
            )?
            .query_map([], |row| {
                Ok(User {
                    id: row.get(0)?,
                    username: row.get(1)?,
                    password_hash: row.get(2)?,
                    pin_hash: row.get(3)?,
                    role: row.get(4)?, // Role implements FromSql
                    display_name: row.get(5)?,
                    language: row.get(6)?,
                    is_active: row.get(7)?,
                    created_at: row.get(8)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()
        })?;

    for user in users {
        if UserRepository::verify_pin(&user, &pin)
            .map_err(|e| tauri::Error::from(AppError::from(e)))?
        {
            // Clone values before authenticating (authenticate takes ownership)
            let username = user.username.clone();
            let role = user.role.to_string();
            let display_name = user.display_name.clone();

            // Authenticate
            state.session.authenticate(user);

            return Ok(PinLoginResponse {
                username,
                role,
                display_name,
            });
        }
    }

    Err(AppError::InvalidCredentials.into())
}

/// Logout current user
#[tauri::command]
pub async fn logout(state: State<'_, AppState>) -> Result<(), tauri::Error> {
    state.session.logout();
    Ok(())
}

/// Get current authenticated user
#[tauri::command]
pub async fn current_user(state: State<'_, AppState>) -> Result<CurrentUserResponse, tauri::Error> {
    let user = state
        .session
        .current_user()
        .ok_or(AppError::Unauthenticated)?;

    Ok(CurrentUserResponse::User(UserInfo {
        username: user.username,
        role: user.role.to_string(),
        display_name: user.display_name,
        language: user.language,
    }))
}

/// Create a new user (Admin only)
#[tauri::command]
pub async fn create_user(
    state: State<'_, AppState>,
    username: String,
    password: String,
    role: String,
    display_name: String,
) -> Result<CreateUserResponse, AppError> {
    // Check permission
    if !state.session.is_authenticated() {
        return Err(AppError::Unauthenticated);
    }

    let current_role = state
        .session
        .current_role()
        .ok_or(AppError::Unauthenticated)?;
    if current_role != Role::Admin {
        return Err(AppError::Forbidden);
    }

    // Validate inputs
    if username.is_empty() || password.is_empty() || display_name.is_empty() {
        return Err(AppError::Validation);
    }

    let role_enum: Role = role.parse().map_err(|_| AppError::Validation)?;

    let user = CreateUser {
        username,
        password,
        role: role_enum,
        display_name,
        language: None,
        pin: None,
    };

    let user_id = state
        .db
        .lock()
        .map_err(|e| AppError::Internal(format!("DB lock error: {}", e)))?
        .transaction(|tx| UserRepository::create(tx, &user))?;

    Ok(CreateUserResponse { user_id })
}

/// Generate manager override token
#[tauri::command]
pub async fn authorize_override(
    state: State<'_, AppState>,
    pin: String,
) -> Result<OverrideResponse, AppError> {
    // Check permission - must be manager or admin
    if !state.session.is_authenticated() {
        return Err(AppError::Unauthenticated);
    }

    let current_role = state
        .session
        .current_role()
        .ok_or(AppError::Unauthenticated)?;
    if !current_role.can_override() {
        return Err(AppError::Forbidden);
    }

    // Verify PIN
    let current_user = state
        .session
        .current_user()
        .ok_or(AppError::Unauthenticated)?;
    let user = state
        .db
        .lock()
        .map_err(|e| AppError::Internal(format!("DB lock error: {}", e)))?
        .transaction(|tx| UserRepository::get_by_id(tx, &current_user.id))?;

    let user = match user {
        Some(u) => u,
        None => return Err(AppError::Unauthenticated),
    };

    let pin_valid = UserRepository::verify_pin(&user, &pin)?;
    if !pin_valid {
        return Err(AppError::InvalidCredentials);
    }

    // Generate override token
    let token = state
        .session
        .generate_override_token()
        .ok_or(AppError::Forbidden)?;

    Ok(OverrideResponse { token })
}

// ============================================================================
// Response types
// ============================================================================

#[derive(Debug, Serialize)]
pub struct LoginResponse {
    pub username: String,
    pub role: String,
    pub display_name: String,
}

#[derive(Debug, Serialize)]
pub struct PinLoginResponse {
    pub username: String,
    pub role: String,
    pub display_name: String,
}

#[derive(Debug, Serialize)]
pub enum CurrentUserResponse {
    #[serde(rename = "user")]
    User(UserInfo),
}

#[derive(Debug, Serialize)]
pub struct UserInfo {
    pub username: String,
    pub role: String,
    pub display_name: String,
    pub language: String,
}

#[derive(Debug, Serialize)]
pub struct CreateUserResponse {
    pub user_id: String,
}

#[derive(Debug, Serialize)]
pub struct OverrideResponse {
    pub token: String,
}

// Implement From for CurrentUserResponse
impl CurrentUserResponse {
    pub fn user(user: User) -> Self {
        CurrentUserResponse::User(UserInfo {
            username: user.username,
            role: user.role.to_string(),
            display_name: user.display_name,
            language: user.language,
        })
    }
}

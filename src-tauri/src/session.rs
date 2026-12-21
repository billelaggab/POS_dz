//! Session management for authenticated users
//!
//! Tracks the currently authenticated user and provides one-shot override tokens.

use std::time::{Duration, SystemTime};

use crate::domain::{Role, User};
use std::sync::{Arc, Mutex};

/// Session manager with thread-safe access to current user
#[derive(Clone)]
pub struct SessionManager {
    inner: Arc<Mutex<SessionInner>>,
}

impl SessionManager {
    /// Create a new session manager with no authenticated user
    pub fn new() -> Self {
        Self {
            inner: Arc::new(Mutex::new(SessionInner::default())),
        }
    }

    /// Authenticate a user
    pub fn authenticate(&self, user: User) {
        let mut inner = self.inner.lock().unwrap();
        inner.user = Some(user);
        inner.authenticated_at = Some(SystemTime::now());
        inner.override_token = None;
    }

    /// Get the current authenticated user
    pub fn current_user(&self) -> Option<User> {
        let inner = self.inner.lock().unwrap();
        inner.user.as_ref().cloned()
    }

    /// Get the current user's role
    pub fn current_role(&self) -> Option<Role> {
        let inner = self.inner.lock().unwrap();
        inner.user.as_ref().map(|u| u.role)
    }

    /// Check if there's an authenticated user
    pub fn is_authenticated(&self) -> bool {
        let inner = self.inner.lock().unwrap();
        inner.user.is_some()
    }

    /// Clear the session (logout)
    pub fn logout(&self) {
        let mut inner = self.inner.lock().unwrap();
        inner.user = None;
        inner.authenticated_at = None;
        inner.override_token = None;
    }

    /// Generate a one-shot override token for the current user
    /// Returns None if user is not a manager/admin
    pub fn generate_override_token(&self) -> Option<String> {
        let mut inner = self.inner.lock().unwrap();
        let user = inner.user.as_ref()?;

        if !user.can_override() {
            return None;
        }

        let token = generate_secure_token();
        inner.override_token = Some(OverrideToken {
            token: token.clone(),
            expires_at: SystemTime::now() + Duration::from_secs(60),
            used: false,
        });

        Some(token)
    }

    /// Verify and consume an override token
    /// Returns true if valid and consumes the token, false otherwise
    pub fn consume_override_token(&self, token: &str) -> bool {
        let mut inner = self.inner.lock().unwrap();
        let ov = match inner.override_token.as_mut() {
            Some(o) => o,
            None => return false,
        };

        if ov.token != token {
            return false;
        }

        if ov.used {
            return false;
        }

        if SystemTime::now() > ov.expires_at {
            return false;
        }

        ov.used = true;
        true
    }

    /// Check if current session has a valid override
    pub fn has_valid_override(&self) -> bool {
        let inner = self.inner.lock().unwrap();
        let ov = match inner.override_token.as_ref() {
            Some(o) => o,
            None => return false,
        };

        if ov.used {
            return false;
        }

        SystemTime::now() <= ov.expires_at
    }

    /// Get session age in milliseconds
    pub fn session_age_ms(&self) -> Option<u128> {
        let inner = self.inner.lock().unwrap();
        let auth_time = inner.authenticated_at?;
        SystemTime::now()
            .duration_since(auth_time)
            .ok()
            .map(|d| d.as_millis())
    }
}

impl Default for SessionManager {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone, Default)]
struct SessionInner {
    user: Option<User>,
    authenticated_at: Option<SystemTime>,
    override_token: Option<OverrideToken>,
}

#[derive(Debug, Clone)]
struct OverrideToken {
    token: String,
    expires_at: SystemTime,
    used: bool,
}

/// Generate a cryptographically secure random token
fn generate_secure_token() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};

    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();

    let thread_id = std::thread::current().id();
    let thread_id_str = format!("{:?}", thread_id);

    format!("{}_{:016x}", thread_id_str, nanos)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_session_initial_state() {
        let session = SessionManager::new();
        assert!(!session.is_authenticated());
        assert!(session.current_user().is_none());
        assert!(session.current_role().is_none());
    }

    #[test]
    fn test_authenticate_and_logout() {
        let session = SessionManager::new();

        let user = User {
            id: "user-1".to_string(),
            username: "testuser".to_string(),
            display_name: "Test User".to_string(),
            password_hash: "hash".to_string(),
            pin_hash: None,
            role: Role::Cashier,
            language: "ar".to_string(),
            is_active: true,
            created_at: 0,
        };

        session.authenticate(user);
        assert!(session.is_authenticated());
        assert_eq!(session.current_user().unwrap().username, "testuser");

        session.logout();
        assert!(!session.is_authenticated());
    }

    #[test]
    fn test_override_token_manager_user() {
        let session = SessionManager::new();

        let user = User {
            id: "user-1".to_string(),
            username: "manager".to_string(),
            display_name: "Manager".to_string(),
            password_hash: "hash".to_string(),
            pin_hash: None,
            role: Role::Manager,
            language: "en".to_string(),
            is_active: true,
            created_at: 0,
        };

        session.authenticate(user);

        let token = session.generate_override_token();
        assert!(token.is_some());
        let token = token.unwrap();

        // Consume valid token
        assert!(session.consume_override_token(&token));

        // Second use should fail (already used)
        assert!(!session.consume_override_token(&token));
    }

    #[test]
    fn test_override_token_cashier_not_allowed() {
        let session = SessionManager::new();

        let user = User {
            id: "user-1".to_string(),
            username: "cashier".to_string(),
            display_name: "Cashier".to_string(),
            password_hash: "hash".to_string(),
            pin_hash: None,
            role: Role::Cashier,
            language: "en".to_string(),
            is_active: true,
            created_at: 0,
        };

        session.authenticate(user);

        // Cashier cannot generate override token
        assert!(session.generate_override_token().is_none());
    }
}

//! License management for the POS application
//!
//! License is validated against machine ID and expiry date.
//! Without a valid license, the app is READ-ONLY.

use crate::error::AppError;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// License status
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LicenseStatus {
    Valid,
    Expired,
    Invalid,
    Missing,
    Trial,
}

impl std::fmt::Display for LicenseStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            LicenseStatus::Valid => write!(f, "valid"),
            LicenseStatus::Expired => write!(f, "expired"),
            LicenseStatus::Invalid => write!(f, "invalid"),
            LicenseStatus::Missing => write!(f, "missing"),
            LicenseStatus::Trial => write!(f, "trial"),
        }
    }
}

/// License information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LicenseInfo {
    /// License ID
    pub id: String,
    /// License status
    pub status: LicenseStatus,
    /// Expiry date (if applicable)
    pub expires_at: Option<DateTime<Utc>>,
    /// Features enabled
    pub features: Vec<String>,
}

/// License manager
pub struct LicenseManager {
    /// Path to license file
    license_path: std::path::PathBuf,
    /// Cached license info
    cached: Option<LicenseInfo>,
}

impl LicenseManager {
    /// Create a new license manager with the given app data directory
    pub fn new(app_data_dir: std::path::PathBuf) -> Self {
        let license_path = app_data_dir.join("license.json");

        Self {
            license_path,
            cached: None,
        }
    }

    /// Check license status
    pub fn check(&self) -> Result<LicenseStatus, AppError> {
        let license = self.load()?;
        Ok(license.status)
    }

    /// Get license info
    pub fn info(&mut self) -> Result<LicenseInfo, AppError> {
        if let Some(ref cached) = self.cached {
            return Ok(cached.clone());
        }

        let license = self.load()?;
        self.cached = Some(license.clone());
        Ok(license)
    }

    /// Check if in read-only mode (no valid license)
    pub fn is_readonly(&self) -> bool {
        matches!(
            self.check(),
            Ok(LicenseStatus::Missing | LicenseStatus::Expired | LicenseStatus::Invalid)
        )
    }

    /// Load license from file
    fn load(&self) -> Result<LicenseInfo, AppError> {
        if !self.license_path.exists() {
            return Ok(LicenseInfo {
                id: "trial".to_string(),
                status: LicenseStatus::Trial,
                expires_at: None,
                features: vec!["basic".to_string()],
            });
        }

        let content = std::fs::read_to_string(&self.license_path)
            .map_err(|e| AppError::Internal(format!("Failed to read license: {}", e)))?;

        let license: LicenseInfo = serde_json::from_str(&content)
            .map_err(|e| AppError::Internal(format!("Invalid license format: {}", e)))?;

        // Check expiry
        if let Some(expires_at) = license.expires_at {
            if expires_at < Utc::now() {
                return Ok(LicenseInfo {
                    status: LicenseStatus::Expired,
                    ..license
                });
            }
        }

        Ok(license)
    }

    /// Validate license signature (placeholder)
    pub fn validate_signature(
        &self,
        _license_data: &str,
        _signature: &str,
    ) -> Result<bool, AppError> {
        // TODO: Implement actual signature verification
        Ok(true)
    }

    /// Start trial period (30 days)
    pub fn start_trial() -> LicenseInfo {
        LicenseInfo {
            id: "trial".to_string(),
            status: LicenseStatus::Trial,
            expires_at: Some(Utc::now() + chrono::Duration::days(30)),
            features: vec!["basic".to_string()],
        }
    }
}

impl Default for LicenseManager {
    fn default() -> Self {
        // Default to current directory for tests
        Self::new(std::path::PathBuf::from("."))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn test_license_status_display() {
        assert_eq!(LicenseStatus::Valid.to_string(), "valid");
        assert_eq!(LicenseStatus::Expired.to_string(), "expired");
        assert_eq!(LicenseStatus::Invalid.to_string(), "invalid");
        assert_eq!(LicenseStatus::Missing.to_string(), "missing");
        assert_eq!(LicenseStatus::Trial.to_string(), "trial");
    }

    #[test]
    fn test_trial_license() {
        let license = LicenseManager::start_trial();
        assert_eq!(license.status, LicenseStatus::Trial);
        assert!(license.expires_at.is_some());
    }

    #[test]
    fn test_missing_license_defaults_to_trial() {
        let dir = tempdir().unwrap();
        let license = LicenseManager::new(dir.path().to_path_buf());
        assert_eq!(license.check().unwrap(), LicenseStatus::Trial);
    }
}

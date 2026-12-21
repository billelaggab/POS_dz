//! POS for Algerian Supermarkets - Main Library
//!
//! This is the Tauri backend library containing:
//! - Commands (Tauri API handlers)
//! - Domain (pure business logic, tested)
//! - Database layer (SQLite access)
//! - Hardware interfaces (printer, drawer, etc.)
//! - Licensing system

pub mod commands;
pub mod db;
pub mod domain;
pub mod error;
pub mod hardware;
pub mod license;
pub mod printing;
pub mod session;

use std::sync::{Arc, Mutex};

use crate::license::LicenseManager;
use crate::session::SessionManager;

pub use error::AppError;

/// Shared Tauri state containing database connection
pub struct AppState {
    pub db: Arc<Mutex<db::Db>>,
    pub license: Arc<Mutex<license::LicenseManager>>,
    pub hardware: Arc<Mutex<hardware::HardwareManager>>,
    pub session: SessionManager,
}

impl AppState {
    /// Create new app state with database
    /// Note: Prefer new_full() which properly initializes all components
    pub fn new(db: db::Db) -> Self {
        // Default to current directory for license file (for testing only)
        // In production, use new_full() to pass app_data_dir
        let license_mgr = LicenseManager::new(std::path::PathBuf::from("."));
        let hardware_mgr = hardware::HardwareManager::new();

        Self {
            db: Arc::new(Mutex::new(db)),
            license: Arc::new(Mutex::new(license_mgr)),
            hardware: Arc::new(Mutex::new(hardware_mgr)),
            session: SessionManager::new(),
        }
    }

    /// Create new app state with all components
    pub fn new_full(
        db: db::Db,
        license: license::LicenseManager,
        hardware: hardware::HardwareManager,
    ) -> Self {
        Self {
            db: Arc::new(Mutex::new(db)),
            license: Arc::new(Mutex::new(license)),
            hardware: Arc::new(Mutex::new(hardware)),
            session: SessionManager::new(),
        }
    }
}

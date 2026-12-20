//! POS for Algerian Supermarkets - Main Entry Point
//!
//! This is the Tauri main binary that starts the desktop application

use pos_dz::{commands, db, hardware, license, AppState};
use tauri::Manager;

fn main() {
    tauri::Builder::default()
        .setup(|app| {
            // Get app data directory
            let app_data_dir = app
                .path()
                .app_data_dir()
                .expect("Failed to get app data directory");

            // Ensure directory exists
            std::fs::create_dir_all(&app_data_dir).expect("Failed to create app data directory");

            // Initialize database
            let db_path = app_data_dir.join("pos.db");
            let db = db::Db::open(&db_path).expect("Failed to open database");

            // Initialize license manager with app data directory
            let license_manager = license::LicenseManager::new(app_data_dir.clone());

            // Check read-only mode
            if license_manager.is_readonly() {
                log::error!("Running in read-only mode - no valid license");
            }

            // Initialize hardware with null implementations
            let hardware_manager = hardware::HardwareManager::new();

            // Create combined state
            let state = AppState::new_full(db, license_manager, hardware_manager);
            app.manage(state);

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::login,
            commands::login_pin,
            commands::logout,
            commands::current_user,
            commands::get_catalog,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

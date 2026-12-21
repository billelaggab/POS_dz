//! Domain layer - pure business logic, no DB, no Tauri, no IO
//!
//! This is the heart of the application with fully unit-tested code.

pub mod cart;
pub mod money;
pub mod permission;
pub mod quantity;
pub mod scale_barcode;
pub mod stamp_duty;
pub mod tax;
pub mod user;

// Re-export commonly used types
pub use money::Money;
pub use permission::{can_override_role, has_permission, Permission, Role};
pub use quantity::Quantity;
pub use tax::TaxRate;
pub use user::{CreateUser, FailedLoginTracker, UpdateUser, User, UserRepository};

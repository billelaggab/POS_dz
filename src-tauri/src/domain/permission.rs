//! Permission system for POS operations
//!
//! Sensitive actions require permission or manager override token.
//! Each transaction logs to audit_log for accountability.

use std::fmt;

use rusqlite::types::{FromSql, FromSqlError, FromSqlResult, ValueRef};

/// User roles in the system
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Role {
    #[default]
    Cashier,
    Manager,
    Admin,
}

impl fmt::Display for Role {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Role::Cashier => write!(f, "cashier"),
            Role::Manager => write!(f, "manager"),
            Role::Admin => write!(f, "admin"),
        }
    }
}

impl std::str::FromStr for Role {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "cashier" => Ok(Role::Cashier),
            "manager" => Ok(Role::Manager),
            "admin" => Ok(Role::Admin),
            _ => Err(format!("Unknown role: {}", s)),
        }
    }
}

impl Role {
    /// Check if role can perform action with manager override
    pub fn can_override(&self) -> bool {
        matches!(self, Role::Manager | Role::Admin)
    }
}

impl FromSql for Role {
    fn column_result(value: ValueRef<'_>) -> FromSqlResult<Self> {
        match value {
            ValueRef::Text(t) => {
                let s = std::str::from_utf8(t).map_err(|_| FromSqlError::InvalidType)?;
                s.parse()
                    .map_err(|e| FromSqlError::Other(format!("Invalid role: {}", e).into()))
            }
            _ => Err(FromSqlError::InvalidType),
        }
    }
}

/// Permissions available in the system
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Permission {
    // Shift operations
    OpenShift,
    CloseShift,

    // Sales
    ProcessSale,
    ProcessReturn,
    ApplyDiscount,
    PriceOverride,

    // Stock
    StockAdjustment,
    InventoryCount,

    // Financial
    CashInOut,
    VoidSale,

    // System
    ViewReports,
    ManageUsers,
    ManageProducts,
    ManageSuppliers,
    ManageTaxRates,
    ManageSettings,

    // License
    ViewLicense,
    ActivateLicense,
}

/// Check if a role has a specific permission
pub fn has_permission(role: Role, permission: Permission) -> bool {
    use Permission::*;
    use Role::*;

    match (role, permission) {
        // Cashier permissions
        (
            Cashier,
            OpenShift | CloseShift | ProcessSale | ProcessReturn | ApplyDiscount | PriceOverride
            | StockAdjustment | ViewReports,
        ) => true,

        // Manager permissions (all cashier + more)
        (Manager, CashInOut | VoidSale) => true,
        (Manager, PriceOverride | StockAdjustment | ApplyDiscount | _) => true,

        // Admin has all permissions
        (Admin, _) => true,

        // Default: deny
        _ => false,
    }
}

/// Check if role can perform action with manager override
/// Returns true if role is manager/admin, otherwise false
pub fn can_override_role(role: Role) -> bool {
    matches!(role, Role::Manager | Role::Admin)
}

impl fmt::Display for Permission {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Permission::OpenShift => write!(f, "open_shift"),
            Permission::CloseShift => write!(f, "close_shift"),
            Permission::ProcessSale => write!(f, "process_sale"),
            Permission::ProcessReturn => write!(f, "process_return"),
            Permission::ApplyDiscount => write!(f, "apply_discount"),
            Permission::PriceOverride => write!(f, "price_override"),
            Permission::StockAdjustment => write!(f, "stock_adjustment"),
            Permission::InventoryCount => write!(f, "inventory_count"),
            Permission::CashInOut => write!(f, "cash_in_out"),
            Permission::VoidSale => write!(f, "void_sale"),
            Permission::ViewReports => write!(f, "view_reports"),
            Permission::ManageUsers => write!(f, "manage_users"),
            Permission::ManageProducts => write!(f, "manage_products"),
            Permission::ManageSuppliers => write!(f, "manage_suppliers"),
            Permission::ManageTaxRates => write!(f, "manage_tax_rates"),
            Permission::ManageSettings => write!(f, "manage_settings"),
            Permission::ViewLicense => write!(f, "view_license"),
            Permission::ActivateLicense => write!(f, "activate_license"),
        }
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
    fn test_permission_display() {
        assert_eq!(Permission::ProcessSale.to_string(), "process_sale");
        assert_eq!(Permission::VoidSale.to_string(), "void_sale");
    }

    #[test]
    fn test_cashier_permissions() {
        assert!(has_permission(Role::Cashier, Permission::ProcessSale));
        assert!(has_permission(Role::Cashier, Permission::ApplyDiscount));
        assert!(!has_permission(Role::Cashier, Permission::CashInOut));
        assert!(!has_permission(Role::Cashier, Permission::VoidSale));
    }

    #[test]
    fn test_manager_permissions() {
        assert!(has_permission(Role::Manager, Permission::CashInOut));
        assert!(has_permission(Role::Manager, Permission::VoidSale));
        assert!(has_permission(Role::Manager, Permission::ProcessSale));
    }

    #[test]
    fn test_admin_permissions() {
        assert!(has_permission(Role::Admin, Permission::ManageUsers));
        assert!(has_permission(Role::Admin, Permission::ActivateLicense));
        assert!(has_permission(Role::Admin, Permission::ProcessSale));
    }

    #[test]
    fn test_role_can_override() {
        assert!(!Role::Cashier.can_override());
        assert!(Role::Manager.can_override());
        assert!(Role::Admin.can_override());
    }
}

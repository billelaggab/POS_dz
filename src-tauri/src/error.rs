//! Error types for the POS application
//!
//! Uses stable error codes that are serialized to the frontend.
//! Never return raw SQL or English messages to the UI.

use thiserror::Error;

/// Application error with stable codes for frontend localization
#[derive(Error, Debug, Clone, PartialEq)]
pub enum AppError {
    // Authentication / Authorization
    #[error("unauthenticated")]
    Unauthenticated,

    #[error("forbidden")]
    Forbidden,

    #[error("invalid_credentials")]
    InvalidCredentials,

    #[error("override_required")]
    OverrideRequired,

    #[error("override_invalid")]
    OverrideInvalid,

    // Shift operations
    #[error("no_open_shift")]
    NoOpenShift,

    #[error("shift_already_open")]
    ShiftAlreadyOpen,

    // Stock
    #[error("stock_insufficient")]
    StockInsufficient,

    #[error("product_not_found")]
    ProductNotFound,

    #[error("barcode_duplicate")]
    BarcodeDuplicate,

    // Customer / Credit
    #[error("credit_limit_exceeded")]
    CreditLimitExceeded,

    #[error("customer_required_for_credit")]
    CustomerRequiredForCredit,

    // Payments
    #[error("payment_insufficient")]
    PaymentInsufficient,

    #[error("price_above_regulated")]
    PriceAboveRegulated,

    // Pricing / Discounts
    #[error("discount_invalid")]
    DiscountInvalid,

    // Returns
    #[error("return_exceeds_sold")]
    ReturnExceedsSold,

    // Licensing
    #[error("license_required")]
    LicenseRequired,

    #[error("license_invalid")]
    LicenseInvalid,

    #[error("read_only_mode")]
    ReadOnlyMode,

    // Validation
    #[error("validation")]
    Validation,

    // Database
    #[error("{0}")]
    Db(String),

    // Hardware
    #[error("{0}")]
    Hardware(String),

    // Internal errors
    #[error("internal")]
    Internal(String),
}

impl AppError {
    /// Returns the error code for frontend localization
    pub fn code(&self) -> &'static str {
        match self {
            AppError::Unauthenticated => "UNAUTHENTICATED",
            AppError::Forbidden => "FORBIDDEN",
            AppError::InvalidCredentials => "INVALID_CREDENTIALS",
            AppError::OverrideRequired => "OVERRIDE_REQUIRED",
            AppError::OverrideInvalid => "OVERRIDE_INVALID",
            AppError::NoOpenShift => "NO_OPEN_SHIFT",
            AppError::ShiftAlreadyOpen => "SHIFT_ALREADY_OPEN",
            AppError::StockInsufficient => "STOCK_INSUFFICIENT",
            AppError::ProductNotFound => "PRODUCT_NOT_FOUND",
            AppError::BarcodeDuplicate => "BARCODE_DUPLICATE",
            AppError::CreditLimitExceeded => "CREDIT_LIMIT_EXCEEDED",
            AppError::CustomerRequiredForCredit => "CUSTOMER_REQUIRED_FOR_CREDIT",
            AppError::PaymentInsufficient => "PAYMENT_INSUFFICIENT",
            AppError::PriceAboveRegulated => "PRICE_ABOVE_REGULATED",
            AppError::DiscountInvalid => "DISCOUNT_INVALID",
            AppError::ReturnExceedsSold => "RETURN_EXCEEDS_SOLD",
            AppError::LicenseRequired => "LICENSE_REQUIRED",
            AppError::LicenseInvalid => "LICENSE_INVALID",
            AppError::ReadOnlyMode => "READ_ONLY_MODE",
            AppError::Validation => "VALIDATION",
            AppError::Db(_) => "DB",
            AppError::Hardware(_) => "HARDWARE",
            AppError::Internal(_) => "INTERNAL",
        }
    }

    /// Convert to Tauri error response
    pub fn to_response(&self) -> tauri::Error {
        tauri::Error::Anyhow(anyhow::anyhow!(self.to_string()))
    }
}

impl From<AppError> for tauri::Error {
    fn from(err: AppError) -> Self {
        err.to_response()
    }
}

impl From<rusqlite::Error> for AppError {
    fn from(e: rusqlite::Error) -> Self {
        AppError::Db(e.to_string())
    }
}

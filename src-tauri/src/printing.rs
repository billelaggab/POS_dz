//! Receipt printing and ESC/POS rasterization
//!
//! Receipts are rendered as bitmap in the frontend (so Cairo and Arabic are
//! always correct), then sent raw as ESC/POS raster format.

use crate::error::AppError;
use chrono::{DateTime, Utc};

/// Receipt header
#[derive(Debug, Clone)]
pub struct ReceiptHeader {
    pub store_name: String,
    pub store_address: String,
    pub store_phone: String,
    pub receipt_type: String, // "Ticket de caisse" / "فاتورة" / "Receipt"
}

impl Default for ReceiptHeader {
    fn default() -> Self {
        Self {
            store_name: "POS Alger".to_string(),
            store_address: "Adresse du magasin".to_string(),
            store_phone: "+213 21 00 00 00".to_string(),
            receipt_type: "Ticket de caisse".to_string(),
        }
    }
}

/// Receipt footer
#[derive(Debug, Clone)]
pub struct ReceiptFooter {
    pub thank_you: String, // Multilingual: "Merci / شكراً"
    pub staff_name: String,
}

impl Default for ReceiptFooter {
    fn default() -> Self {
        Self {
            thank_you: "Merci / شكراً".to_string(),
            staff_name: String::new(),
        }
    }
}

/// Receipt line item details
#[derive(Debug, Clone)]
pub struct ReceiptItem {
    pub name: String,
    pub quantity: String,   // Formatted quantity string
    pub unit_price: String, // Formatted unit price
    pub total: String,      // Formatted total for line
}

/// Receipt data structure
#[derive(Debug, Clone)]
pub struct Receipt {
    pub header: ReceiptHeader,
    pub timestamp: DateTime<Utc>,
    pub receipt_no: i64,
    pub items: Vec<ReceiptItem>,
    pub subtotal: String,
    pub discount: String,
    pub tax: String,
    pub stamp_duty: String,
    pub total: String,
    pub payment_method: String,
    pub paid_amount: String,
    pub change: String,
    pub footer: ReceiptFooter,
}

impl Receipt {
    /// Create a new receipt
    pub fn new(receipt_no: i64) -> Self {
        Self {
            header: ReceiptHeader::default(),
            timestamp: Utc::now(),
            receipt_no,
            items: Vec::new(),
            subtotal: "0.00".to_string(),
            discount: "0.00".to_string(),
            tax: "0.00".to_string(),
            stamp_duty: "0.00".to_string(),
            total: "0.00".to_string(),
            payment_method: "cash".to_string(),
            paid_amount: "0.00".to_string(),
            change: "0.00".to_string(),
            footer: ReceiptFooter::default(),
        }
    }

    /// Calculate change amount
    /// Returns 0 if paid is less than total (no negative change)
    pub fn calc_change(paid_cents: i64, total_cents: i64) -> i64 {
        if paid_cents <= total_cents {
            0
        } else {
            paid_cents - total_cents
        }
    }
}

impl Default for Receipt {
    fn default() -> Self {
        Self::new(0)
    }
}

/// Convert receipt to ESC/POS raster format
pub fn receipt_to_escpos_raster(receipt: &Receipt) -> Result<Vec<u8>, AppError> {
    // This is a placeholder - actual implementation would:
    // 1. Use image crate to render receipt with Cairo font
    // 2. Convert to 1-bit bitmap
    // 3. Apply ESC/POS raster command (GS v 0)
    // 4. Return raw bytes for printer

    let _ = receipt; // Suppress unused warning

    // Return minimal ESC/POS data for testing
    Ok(vec![
        0x1B, 0x40, // Initialize printer
        0x1B, 0x61, 0x01, // Center align
        0x0A, // Newline
        0x1D, 0x56, 0x00, // Cut paper
    ])
}

/// Raster dimensions (pixels)
pub const PRINTER_WIDTH: usize = 512; // 58mm printer at 8 dots/mm
pub const PRINTER_HEIGHT: usize = 10000; // Max height

/// Render receipt to bitmap (returns raw bytes)
pub fn render_receipt_bitmap(_receipt: &Receipt) -> Result<Vec<u8>, AppError> {
    // Placeholder - actual implementation uses image crate
    // Returns grayscale bitmap data
    Ok(vec![])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_receipt_creation() {
        let receipt = Receipt::new(1);
        assert_eq!(receipt.receipt_no, 1);
        assert!(receipt.items.is_empty());
    }

    #[test]
    fn test_receipt_calc_change() {
        assert_eq!(Receipt::calc_change(11900, 10000), 1900);
        assert_eq!(Receipt::calc_change(10000, 11900), 0); // No negative change
    }

    #[test]
    fn test_escpos_raster() {
        let receipt = Receipt::new(1);
        let raster = receipt_to_escpos_raster(&receipt);
        assert!(raster.is_ok());
    }
}

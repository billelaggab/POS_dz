//! Scale and barcode handling for the POS system
//!
//! Barcode scanners act as keyboard wedges (Enter-terminated key bursts).
//! Scales provide weight data for weighed items.

use crate::error::AppError;

/// Result of barcode scan
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BarcodeScan {
    /// The barcode string
    pub barcode: String,
    /// Quantity from scale (if applicable), in thousandths
    pub quantity_milli: Option<i64>,
}

impl BarcodeScan {
    /// Create a new barcode scan without scale data
    pub fn new(barcode: String) -> Self {
        Self {
            barcode,
            quantity_milli: None,
        }
    }

    /// Create a barcode scan with scale weight
    pub fn with_weight(barcode: String, quantity_milli: i64) -> Self {
        Self {
            barcode,
            quantity_milli: Some(quantity_milli),
        }
    }

    /// Validate barcode format
    pub fn is_valid(&self) -> bool {
        !self.barcode.is_empty() && self.barcode.len() <= 50
    }
}

/// Detect if a string is a barcode scan (ends with Enter, fast key burst)
pub fn is_barcode_scan(
    input: &str,
    previous_time: std::time::Instant,
    key_interval: std::time::Duration,
) -> bool {
    // Barcode scanner input ends with newline and comes in quick bursts
    input.ends_with('\n') && !input.starts_with('\n') && {
        // Fast input detection
        let elapsed = previous_time.elapsed();
        elapsed < key_interval
    }
}

/// Parse barcode from scanner input (strip trailing newline)
pub fn parse_barcode(input: &str) -> Result<String, AppError> {
    let barcode = input.trim();
    if barcode.is_empty() {
        return Err(AppError::Validation);
    }
    Ok(barcode.to_uppercase())
}

/// Convert scale weight (kg) to quantity in thousandths
pub fn kg_to_quantity_milli(kg: f64) -> i64 {
    (kg * 1000.0).round() as i64
}

/// Convert quantity in thousandths to kg for display
pub fn quantity_milli_to_kg(quantity_milli: i64) -> f64 {
    quantity_milli as f64 / 1000.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_barcode_scan_creation() {
        let scan = BarcodeScan::new("123456789".to_string());
        assert_eq!(scan.barcode, "123456789");
        assert!(scan.quantity_milli.is_none());
    }

    #[test]
    fn test_barcode_scan_with_weight() {
        let scan = BarcodeScan::with_weight("123456789".to_string(), 1500);
        assert_eq!(scan.barcode, "123456789");
        assert_eq!(scan.quantity_milli, Some(1500));
    }

    #[test]
    fn test_barcode_validation() {
        let valid = BarcodeScan::new("123456789".to_string());
        assert!(valid.is_valid());

        let empty = BarcodeScan::new("".to_string());
        assert!(!empty.is_valid());

        let too_long = BarcodeScan::new("a".repeat(51));
        assert!(!too_long.is_valid());
    }

    #[test]
    fn test_parse_barcode() {
        assert_eq!(parse_barcode("123456789\n"), Ok("123456789".to_string()));
        assert_eq!(parse_barcode("123456789"), Ok("123456789".to_string()));
        assert_eq!(parse_barcode("  123456789  "), Ok("123456789".to_string()));
        assert!(parse_barcode("").is_err());
        assert!(parse_barcode("\n").is_err());
    }

    #[test]
    fn test_kg_conversion() {
        assert_eq!(kg_to_quantity_milli(1.5), 1500);
        assert_eq!(kg_to_quantity_milli(1.0), 1000);
        assert_eq!(kg_to_quantity_milli(0.5), 500);
    }

    #[test]
    fn test_quantity_to_kg() {
        assert!((quantity_milli_to_kg(1500) - 1.5).abs() < 0.001);
        assert!((quantity_milli_to_kg(1000) - 1.0).abs() < 0.001);
        assert!((quantity_milli_to_kg(500) - 0.5).abs() < 0.001);
    }
}

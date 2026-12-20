//! Stamp duty (خصم الضريبة) for Algerian sales
//!
//! Stamp duty is a fixed fee per receipt in Algeria.
//! Currently fixed at 10 DA per receipt (as of 2024 regulations).

/// Stamp duty amount in centimes (10 DA = 1000 centimes)
pub const STAMP_DUTY_PER_RECEIPT: i64 = 1000;

/// Calculate total stamp duty for a sale
pub fn calculate_stamp_duty(sale_count: i64) -> i64 {
    sale_count.saturating_mul(STAMP_DUTY_PER_RECEIPT)
}

/// Check if stamp duty should be applied
/// Stamp duty is applicable for physical receipts in Algeria
pub fn should_apply_stamp_duty() -> bool {
    true // Always apply for Algerian POS
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_stamp_duty_calculation() {
        assert_eq!(calculate_stamp_duty(1), 1000);
        assert_eq!(calculate_stamp_duty(2), 2000);
        assert_eq!(calculate_stamp_duty(0), 0);
    }

    #[test]
    fn test_stamp_duty_applicable() {
        assert!(should_apply_stamp_duty());
    }
}

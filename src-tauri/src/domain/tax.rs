//! Tax rates and calculations
//!
//! Tax rates are stored as basis points (bp): 19% = 1900 bp
//! Algerian tax rates: 19%, 9%, and exempt (0)

/// Tax rate in basis points (19% = 1900)
pub type TaxRate = i64;

/// Calculate tax from total (tax-inclusive price)
///
/// Formula: tax = round_half_away(total * rate / (10000 + rate))
pub fn calculate_tax_from_inclusive(total_cents: i64, rate_bp: TaxRate) -> i64 {
    if rate_bp == 0 {
        return 0;
    }
    let divisor = (10000 + rate_bp) as i128;
    let half_divisor = divisor / 2;
    (total_cents as i128)
        .checked_mul(rate_bp as i128)
        .map(|m| {
            // Round half away from zero: add half of divisor before truncating division
            // For positive m: (m + half_divisor) / divisor
            (m + half_divisor) / divisor
        })
        .unwrap_or(0) as i64
}

/// Calculate tax from exclusive price
pub fn calculate_tax_from_exclusive(subtotal_cents: i64, rate_bp: TaxRate) -> i64 {
    if rate_bp == 0 {
        return 0;
    }
    let tax = (subtotal_cents as i128)
        .checked_mul(rate_bp as i128)
        .and_then(|m| m.checked_div(10000))
        .unwrap_or(0);
    tax as i64
}

/// Calculate total (tax-inclusive) from subtotal and tax
pub fn calculate_total_inclusive(subtotal_cents: i64, tax_cents: i64) -> i64 {
    subtotal_cents.saturating_add(tax_cents)
}

/// Calculate subtotal from total and tax rate (reverse calculation)
pub fn derive_subtotal_from_inclusive(total_cents: i64, rate_bp: TaxRate) -> Option<(i64, i64)> {
    if rate_bp == 0 {
        return Some((total_cents, 0));
    }
    // subtotal = total * 10000 / (10000 + rate)
    let subtotal = (total_cents as i128)
        .checked_mul(10000)?
        .checked_div((10000 + rate_bp) as i128)?;

    let tax = total_cents - subtotal as i64;
    Some((subtotal as i64, tax))
}

/// Check if tax rate is valid (0, 900, or 1900 basis points)
pub fn is_valid_algerian_rate(rate_bp: TaxRate) -> bool {
    matches!(rate_bp, 0 | 900 | 1900)
}

/// Create a tax rate from percentage (e.g., 19 -> 1900)
pub fn tax_from_percent(percent: i64) -> TaxRate {
    percent * 100
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_is_valid_algerian_rate() {
        assert!(is_valid_algerian_rate(0));
        assert!(is_valid_algerian_rate(900));
        assert!(is_valid_algerian_rate(1900));
        assert!(!is_valid_algerian_rate(500));
        assert!(!is_valid_algerian_rate(2000));
    }

    #[test]
    fn test_calculate_tax_from_inclusive() {
        // 100 DA inclusive with 19% tax = 15.97 DA tax (subtotal ~84.03 DA)
        // Formula: round(10000 * 1900 / 11900) = round(1596.64) = 1597
        assert_eq!(calculate_tax_from_inclusive(10000, 1900), 1597);

        // 119 DA inclusive with 19% tax = 19 DA tax (subtotal 100 DA)
        assert_eq!(calculate_tax_from_inclusive(11900, 1900), 1900);

        // 475 DA inclusive with 19% tax
        // Formula: round(47500 * 1900 / 11900) = round(7584.53) = 7584
        // Note: rounding half-away-from-zero gives 7584
        assert_eq!(calculate_tax_from_inclusive(47500, 1900), 7584);

        // 0% tax should return 0
        assert_eq!(calculate_tax_from_inclusive(10000, 0), 0);
    }

    #[test]
    fn test_calculate_tax_from_exclusive() {
        // 100 DA exclusive with 19% tax = 19 DA tax
        assert_eq!(calculate_tax_from_exclusive(10000, 1900), 1900);
    }

    #[test]
    fn test_derive_subtotal_from_inclusive() {
        // 119 DA inclusive with 19% = 100 DA subtotal, 19 DA tax
        let result = derive_subtotal_from_inclusive(11900, 1900);
        assert!(result.is_some());
        let (subtotal, tax) = result.unwrap();
        assert_eq!(subtotal, 10000);
        assert_eq!(tax, 1900);
    }

    #[test]
    fn test_9_percent_tax() {
        // 109 DA with 9% tax = 9 DA tax
        assert_eq!(calculate_tax_from_inclusive(10900, 900), 900);
    }
}

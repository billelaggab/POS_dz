//! Quantity type for safe measurement in thousandths
//!
//! Quantity is stored in thousandths: 1.500 kg = 1500, 1 piece = 1000

/// Quantity in thousandths (1.000 = 1 unit, 1.500 = 1.5 units)
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Quantity(pub i64);

impl Quantity {
    pub const fn zero() -> Self {
        Quantity(0)
    }

    pub const fn from_milli(milli: i64) -> Self {
        Quantity(milli)
    }

    pub fn to_kg(self) -> f64 {
        self.0 as f64 / 1000.0
    }

    pub fn is_zero(self) -> bool {
        self.0 == 0
    }

    pub fn is_negative(self) -> bool {
        self.0 < 0
    }

    pub fn checked_add(self, other: Self) -> Result<Self, QuantityError> {
        self.0
            .checked_add(other.0)
            .map(Quantity)
            .ok_or(QuantityError::Overflow)
    }

    pub fn checked_sub(self, other: Self) -> Result<Self, QuantityError> {
        self.0
            .checked_sub(other.0)
            .map(Quantity)
            .ok_or(QuantityError::Underflow)
    }

    pub fn checked_mul(self, other: i64) -> Result<Self, QuantityError> {
        self.0
            .checked_mul(other)
            .map(Quantity)
            .ok_or(QuantityError::Overflow)
    }

    pub fn checked_div(self, other: i64) -> Result<Self, QuantityError> {
        // Scale up to preserve precision
        (self.0 * 1000)
            .checked_div(other)
            .map(Quantity)
            .ok_or(QuantityError::Underflow)
    }
}

impl Default for Quantity {
    fn default() -> Self {
        Quantity::zero()
    }
}

impl std::ops::Add for Quantity {
    type Output = Self;

    fn add(self, other: Self) -> Self::Output {
        Self(
            self.0
                .checked_add(other.0)
                .expect("Quantity addition overflow"),
        )
    }
}

impl std::ops::Sub for Quantity {
    type Output = Self;

    fn sub(self, other: Self) -> Self::Output {
        Self(
            self.0
                .checked_sub(other.0)
                .expect("Quantity subtraction underflow"),
        )
    }
}

impl std::ops::Mul<i64> for Quantity {
    type Output = Self;

    fn mul(self, other: i64) -> Self::Output {
        Self(
            self.0
                .checked_mul(other)
                .expect("Quantity multiplication overflow"),
        )
    }
}

impl std::fmt::Display for Quantity {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let kg = self.0 as f64 / 1000.0;
        // Format with at most 3 decimal places
        if (kg * 1000.0).round() == kg * 1000.0 {
            write!(
                f,
                "{}.{:03}",
                kg as i64,
                ((kg - (kg as i64) as f64) * 1000.0).round() as i64
            )
        } else {
            write!(f, "{:.3}", kg)
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QuantityError {
    Overflow,
    Underflow,
}

impl std::fmt::Display for QuantityError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            QuantityError::Overflow => write!(f, "Quantity overflow"),
            QuantityError::Underflow => write!(f, "Quantity underflow"),
        }
    }
}

impl std::error::Error for QuantityError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_from_milli() {
        assert_eq!(Quantity::from_milli(1500), Quantity(1500));
        assert_eq!(Quantity::from_milli(1000), Quantity(1000)); // 1 piece
    }

    #[test]
    fn test_to_kg() {
        assert!((Quantity(1500).to_kg() - 1.5).abs() < 0.001);
        assert!((Quantity(1000).to_kg() - 1.0).abs() < 0.001);
    }

    #[test]
    fn test_add() {
        assert_eq!(Quantity(1500) + Quantity(500), Quantity(2000));
    }

    #[test]
    fn test_sub() {
        assert_eq!(Quantity(2000) - Quantity(500), Quantity(1500));
    }

    #[test]
    fn test_mul() {
        assert_eq!(Quantity(1000) * 3, Quantity(3000));
    }

    #[test]
    fn test_is_pieces() {
        assert_eq!(Quantity(1000), Quantity::from_milli(1000)); // 1 piece
        assert_eq!(Quantity(2000), Quantity::from_milli(2000)); // 2 pieces
    }
}

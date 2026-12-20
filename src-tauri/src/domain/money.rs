//! Money type for safe arithmetic in centimes (1 DA = 100)
//!
//! Uses i64 for storage with checked arithmetic to prevent overflow.

/// Money amount in centimes (1 DA = 100 centimes)
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Money(pub i64);

impl Money {
    pub const fn zero() -> Self {
        Money(0)
    }

    pub const fn from_cents(cents: i64) -> Self {
        Money(cents)
    }

    pub const fn from_da(da: i64) -> Self {
        Money(da * 100)
    }

    pub fn to_cents(self) -> i64 {
        self.0
    }

    pub fn to_da(self) -> i64 {
        self.0 / 100
    }

    pub fn is_zero(self) -> bool {
        self.0 == 0
    }

    pub fn is_negative(self) -> bool {
        self.0 < 0
    }

    pub fn checked_add(self, other: Self) -> Result<Self, MoneyError> {
        self.0
            .checked_add(other.0)
            .map(Money)
            .ok_or(MoneyError::Overflow)
    }

    pub fn checked_sub(self, other: Self) -> Result<Self, MoneyError> {
        self.0
            .checked_sub(other.0)
            .map(Money)
            .ok_or(MoneyError::Underflow)
    }

    pub fn checked_mul(self, other: i64) -> Result<Self, MoneyError> {
        self.0
            .checked_mul(other)
            .map(Money)
            .ok_or(MoneyError::Overflow)
    }

    pub fn checked_div(self, other: i64) -> Result<Self, MoneyError> {
        if other == 0 {
            return Err(MoneyError::DivisionByZero);
        }
        self.0
            .checked_div(other)
            .map(Money)
            .ok_or(MoneyError::Underflow)
    }
}

impl Default for Money {
    fn default() -> Self {
        Money::zero()
    }
}

impl std::ops::Add for Money {
    type Output = Self;

    fn add(self, other: Self) -> Self::Output {
        Self(
            self.0
                .checked_add(other.0)
                .expect("Money addition overflow"),
        )
    }
}

impl std::ops::Sub for Money {
    type Output = Self;

    fn sub(self, other: Self) -> Self::Output {
        Self(
            self.0
                .checked_sub(other.0)
                .expect("Money subtraction underflow"),
        )
    }
}

impl std::ops::Mul<i64> for Money {
    type Output = Self;

    fn mul(self, other: i64) -> Self::Output {
        Self(
            self.0
                .checked_mul(other)
                .expect("Money multiplication overflow"),
        )
    }
}

impl std::ops::Div<i64> for Money {
    type Output = Self;

    fn div(self, other: i64) -> Self::Output {
        Self(
            self.0
                .checked_div(other)
                .expect("Money division by zero or overflow"),
        )
    }
}

impl std::fmt::Display for Money {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let abs = self.0.abs();
        let da = abs / 100;
        let subunit = abs % 100;

        write!(f, "{}.{:02}", da, subunit)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MoneyError {
    Overflow,
    Underflow,
    DivisionByZero,
}

impl std::fmt::Display for MoneyError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            MoneyError::Overflow => write!(f, "Money overflow"),
            MoneyError::Underflow => write!(f, "Money underflow"),
            MoneyError::DivisionByZero => write!(f, "Division by zero"),
        }
    }
}

impl std::error::Error for MoneyError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_from_da() {
        assert_eq!(Money::from_da(475), Money(47500));
    }

    #[test]
    fn test_to_cents() {
        assert_eq!(Money(47500).to_cents(), 47500);
    }

    #[test]
    fn test_to_da() {
        assert_eq!(Money(47500).to_da(), 475);
    }

    #[test]
    fn test_add() {
        assert_eq!(Money(100) + Money(50), Money(150));
    }

    #[test]
    fn test_sub() {
        assert_eq!(Money(100) - Money(50), Money(50));
    }

    #[test]
    fn test_mul() {
        assert_eq!(Money(100) * 3, Money(300));
    }

    #[test]
    fn test_div() {
        assert_eq!(Money(100) / 4, Money(25));
    }

    #[test]
    fn test_checked_add_overflow() {
        let max = Money(i64::MAX);
        assert!(max.checked_add(Money(1)).is_err());
    }
}

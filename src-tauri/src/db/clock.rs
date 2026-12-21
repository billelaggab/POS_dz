//! Clock abstraction for time handling in tests
//!
//! Allows tests to control time instead of relying on system clock.

use chrono::{DateTime, Utc};
use std::sync::Mutex;

/// Clock trait for time abstraction
pub trait Clock: Send + Sync {
    /// Get current time
    fn now(&self) -> DateTime<Utc>;
}

/// System clock - uses system time
#[derive(Debug, Clone, Copy, Default)]
pub struct SystemClock;

impl Clock for SystemClock {
    fn now(&self) -> DateTime<Utc> {
        Utc::now()
    }
}

/// Fixed clock - returns a constant time (useful for tests)
#[derive(Debug, Clone)]
pub struct FixedClock {
    now: DateTime<Utc>,
}

impl FixedClock {
    pub fn new(now: DateTime<Utc>) -> Self {
        Self { now }
    }

    pub fn from_utc(secs: i64, nanos: u32) -> Self {
        Self {
            now: DateTime::from_timestamp(secs, nanos).unwrap(),
        }
    }
}

impl Clock for FixedClock {
    fn now(&self) -> DateTime<Utc> {
        self.now
    }
}

/// Mock clock for tests - allows setting time
#[derive(Debug)]
pub struct MockClock {
    current: Mutex<DateTime<Utc>>,
}

impl Clone for MockClock {
    fn clone(&self) -> Self {
        MockClock {
            current: Mutex::new(*self.current.lock().unwrap()),
        }
    }
}

impl MockClock {
    pub fn new(initial: DateTime<Utc>) -> Self {
        Self {
            current: Mutex::new(initial),
        }
    }

    pub fn set(&self, now: DateTime<Utc>) {
        *self.current.lock().unwrap() = now;
    }

    pub fn advance(&self, duration: chrono::Duration) {
        *self.current.lock().unwrap() += duration;
    }
}

impl Clock for MockClock {
    fn now(&self) -> DateTime<Utc> {
        *self.current.lock().unwrap()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_fixed_clock() {
        let fixed = DateTime::parse_from_rfc3339("2024-01-15T10:00:00Z")
            .unwrap()
            .with_timezone(&Utc);
        let clock = FixedClock::new(fixed);

        assert_eq!(clock.now().timestamp(), 1705312800);
    }

    #[test]
    fn test_mock_clock() {
        let clock = MockClock::new(Utc::now());
        let initial = clock.now();

        clock.advance(chrono::Duration::hours(2));
        assert_eq!(clock.now() - initial, chrono::Duration::hours(2));

        clock.set(initial);
        assert_eq!(clock.now(), initial);
    }
}

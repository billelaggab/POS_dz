//! Hardware interfaces for POS devices
//!
//! Each device sits behind a trait with a Null implementation.
//! Platform-specific code uses #[cfg(windows)].

use crate::error::AppError;
use std::sync::Arc;

/// Receipt printer interface
pub trait Printer: Send + Sync {
    /// Open the printer
    fn open(&mut self) -> Result<(), AppError>;

    /// Print text
    fn print(&mut self, text: &str) -> Result<(), AppError>;

    /// Print bitmap (for ESC/POS raster format)
    fn print_bitmap(&mut self, bitmap: &[u8]) -> Result<(), AppError>;

    /// Feed lines
    fn feed(&mut self, lines: usize) -> Result<(), AppError>;

    /// Cut the paper
    fn cut(&mut self) -> Result<(), AppError>;

    /// Close the printer
    fn close(&mut self);
}

/// Null printer (stub implementation)
#[derive(Debug, Clone)]
pub struct NullPrinter;

impl Printer for NullPrinter {
    fn open(&mut self) -> Result<(), AppError> {
        println!("[NullPrinter] Open");
        Ok(())
    }

    fn print(&mut self, text: &str) -> Result<(), AppError> {
        println!("[NullPrinter] Print: {}", text);
        Ok(())
    }

    fn print_bitmap(&mut self, bitmap: &[u8]) -> Result<(), AppError> {
        println!("[NullPrinter] Print bitmap: {} bytes", bitmap.len());
        Ok(())
    }

    fn feed(&mut self, lines: usize) -> Result<(), AppError> {
        println!("[NullPrinter] Feed {} lines", lines);
        Ok(())
    }

    fn cut(&mut self) -> Result<(), AppError> {
        println!("[NullPrinter] Cut");
        Ok(())
    }

    fn close(&mut self) {
        println!("[NullPrinter] Close");
    }
}

/// Cash drawer interface
pub trait CashDrawer: Send + Sync {
    /// Open the drawer
    fn open(&mut self) -> Result<(), AppError>;

    /// Check if drawer is open
    fn is_open(&self) -> bool;
}

/// Null cash drawer (stub implementation)
#[derive(Debug, Clone)]
pub struct NullDrawer;

impl CashDrawer for NullDrawer {
    fn open(&mut self) -> Result<(), AppError> {
        println!("[NullDrawer] Open");
        Ok(())
    }

    fn is_open(&self) -> bool {
        false
    }
}

/// Scale interface (for weights)
pub trait Scale: Send + Sync {
    /// Read weight from scale
    fn read_weight(&self) -> Result<f64, AppError>;

    /// Check if scale is connected
    fn is_connected(&self) -> bool;
}

/// Null scale (stub implementation)
#[derive(Debug, Clone)]
pub struct NullScale;

impl Scale for NullScale {
    fn read_weight(&self) -> Result<f64, AppError> {
        println!("[NullScale] Read weight");
        Ok(0.0)
    }

    fn is_connected(&self) -> bool {
        false
    }
}

/// Hardware manager
pub struct HardwareManager {
    printer: Option<Arc<std::sync::Mutex<dyn Printer>>>,
    drawer: Option<Arc<std::sync::Mutex<dyn CashDrawer>>>,
    scale: Option<Arc<std::sync::Mutex<dyn Scale>>>,
}

impl HardwareManager {
    /// Create a new hardware manager
    pub fn new() -> Self {
        Self {
            printer: None,
            drawer: None,
            scale: None,
        }
    }

    /// Set printer
    pub fn set_printer(&mut self, printer: Arc<std::sync::Mutex<dyn Printer>>) {
        self.printer = Some(printer);
    }

    /// Get printer reference
    pub fn printer(&self) -> Option<Arc<std::sync::Mutex<dyn Printer>>> {
        self.printer.clone()
    }

    /// Set cash drawer
    pub fn set_drawer(&mut self, drawer: Arc<std::sync::Mutex<dyn CashDrawer>>) {
        self.drawer = Some(drawer);
    }

    /// Get drawer reference
    pub fn drawer(&self) -> Option<Arc<std::sync::Mutex<dyn CashDrawer>>> {
        self.drawer.clone()
    }

    /// Set scale
    pub fn set_scale(&mut self, scale: Arc<std::sync::Mutex<dyn Scale>>) {
        self.scale = Some(scale);
    }

    /// Get scale reference
    pub fn scale(&self) -> Option<Arc<std::sync::Mutex<dyn Scale>>> {
        self.scale.clone()
    }
}

impl Default for HardwareManager {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_null_printer() {
        let mut printer = NullPrinter;
        assert!(printer.open().is_ok());
        assert!(printer.print("test").is_ok());
        printer.close();
    }

    #[test]
    fn test_null_drawer() {
        let mut drawer = NullDrawer;
        assert!(!drawer.is_open());
        assert!(drawer.open().is_ok());
    }

    #[test]
    fn test_null_scale() {
        let scale = NullScale;
        assert!(!scale.is_connected());
        assert!(scale.read_weight().is_ok());
    }

    #[test]
    fn test_hardware_manager() {
        let manager = HardwareManager::new();
        assert!(manager.printer().is_none());
        assert!(manager.drawer().is_none());
        assert!(manager.scale().is_none());
    }
}

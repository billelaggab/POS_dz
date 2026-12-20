//! Shopping cart and line item types
//!
//! The cart holds items during a sale session until checkout.
//! Cart items are immutable snapshots of product state at add-time.

use crate::domain::TaxRate;
use std::collections::HashMap;

/// Unique identifier for cart items
pub type CartItemId = uuid::Uuid;

/// Cart line item - immutable snapshot
#[derive(Debug, Clone)]
pub struct CartItem {
    /// Unique item ID
    pub id: CartItemId,
    /// Product ID
    pub product_id: uuid::Uuid,
    /// Product name at time of add (snapshot)
    pub name: String,
    /// Unit ID (piece, box, kg, etc.)
    pub unit_id: uuid::Uuid,
    /// Quantity in sale unit (thousandths)
    pub quantity_milli: i64,
    /// Price per unit in centimes (snapshot)
    pub unit_price_cents: i64,
    /// Discount per unit in centimes
    pub discount_cents: i64,
    /// Tax rate in basis points (snapshot)
    pub tax_rate_bp: TaxRate,
}

impl CartItem {
    /// Create a new cart item
    pub fn new(
        product_id: uuid::Uuid,
        name: String,
        unit_id: uuid::Uuid,
        quantity_milli: i64,
        unit_price_cents: i64,
        tax_rate_bp: TaxRate,
    ) -> Self {
        Self {
            id: uuid::Uuid::now_v7(),
            product_id,
            name,
            unit_id,
            quantity_milli,
            unit_price_cents,
            discount_cents: 0,
            tax_rate_bp,
        }
    }

    /// Calculate line subtotal (before discount and tax)
    pub fn subtotal_cents(&self) -> i64 {
        self.quantity_milli
            .saturating_mul(self.unit_price_cents / 1000)
    }

    /// Calculate line discount per unit
    pub fn discount_total_cents(&self) -> i64 {
        self.quantity_milli
            .saturating_mul(self.discount_cents / 1000)
    }

    /// Calculate line total after discount
    pub fn line_total_cents(&self) -> i64 {
        self.subtotal_cents()
            .saturating_sub(self.discount_total_cents())
    }

    /// Calculate line tax
    pub fn tax_cents(&self) -> i64 {
        let subtotal = self.line_total_cents();
        if self.tax_rate_bp == 0 || subtotal == 0 {
            return 0;
        }
        crate::domain::tax::calculate_tax_from_inclusive(subtotal, self.tax_rate_bp)
    }
}

/// Shopping cart
#[derive(Debug, Default)]
pub struct Cart {
    items: HashMap<CartItemId, CartItem>,
}

impl Cart {
    /// Create an empty cart
    pub fn new() -> Self {
        Self {
            items: HashMap::new(),
        }
    }

    /// Add item to cart
    pub fn add_item(&mut self, item: CartItem) {
        self.items.insert(item.id, item);
    }

    /// Remove item from cart
    pub fn remove_item(&mut self, id: &uuid::Uuid) -> Option<CartItem> {
        self.items.remove(id)
    }

    /// Get item by ID
    pub fn get_item(&self, id: &uuid::Uuid) -> Option<&CartItem> {
        self.items.get(id)
    }

    /// Get all items
    pub fn items(&self) -> impl Iterator<Item = &CartItem> {
        self.items.values()
    }

    /// Get item count
    pub fn len(&self) -> usize {
        self.items.len()
    }

    /// Check if cart is empty
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    /// Clear the cart
    pub fn clear(&mut self) {
        self.items.clear();
    }

    /// Calculate cart subtotal (sum of line subtotals)
    pub fn subtotal_cents(&self) -> i64 {
        self.items.values().map(|i| i.subtotal_cents()).sum()
    }

    /// Calculate cart discount total
    pub fn discount_cents(&self) -> i64 {
        self.items.values().map(|i| i.discount_total_cents()).sum()
    }

    /// Calculate cart total after discounts
    pub fn total_before_tax_cents(&self) -> i64 {
        self.subtotal_cents().saturating_sub(self.discount_cents())
    }

    /// Calculate cart tax total
    pub fn tax_cents(&self) -> i64 {
        self.items.values().map(|i| i.tax_cents()).sum()
    }

    /// Calculate grand total (tax-inclusive)
    pub fn grand_total_cents(&self) -> i64 {
        self.total_before_tax_cents()
            .saturating_add(self.tax_cents())
    }

    /// Get number of unique items
    pub fn item_count(&self) -> i64 {
        self.items.len() as i64
    }
}

impl std::fmt::Display for Cart {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "Cart(items: {}, subtotal: {} cents)",
            self.len(),
            self.subtotal_cents()
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_test_item(id: u64, subtotal: i64) -> CartItem {
        CartItem {
            id: uuid::Uuid::now_v7(),
            product_id: uuid::Uuid::nil(),
            name: format!("Product {}", id),
            unit_id: uuid::Uuid::nil(),
            quantity_milli: 1000,
            unit_price_cents: subtotal,
            discount_cents: 0,
            tax_rate_bp: 1900,
        }
    }

    #[test]
    fn test_empty_cart() {
        let cart = Cart::new();
        assert!(cart.is_empty());
        assert_eq!(cart.len(), 0);
    }

    #[test]
    fn test_add_item() {
        let mut cart = Cart::new();
        cart.add_item(create_test_item(1, 100));
        assert!(!cart.is_empty());
        assert_eq!(cart.len(), 1);
    }

    #[test]
    fn test_cart_totals() {
        let mut cart = Cart::new();
        cart.add_item(create_test_item(1, 10000));
        cart.add_item(create_test_item(2, 20000));

        assert_eq!(cart.subtotal_cents(), 30000);
        // Tax: 19% of 11800 = 2000.24 -> 2000
        // Tax: 19% of 23600 = 4244.07 -> 4244
        // Total: 30000 + 2000 + 4244 = 36244
    }

    #[test]
    fn test_line_calculations() {
        let item = create_test_item(1, 10000);
        assert_eq!(item.subtotal_cents(), 10000);
        assert_eq!(item.line_total_cents(), 10000);
    }
}

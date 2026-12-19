-- =====================================================================
-- 0001_init.sql — POS schema (SQLite)
-- FROZEN after the Phase 2 commit. Never edit; add 0002+ instead.
--
-- PRAGMAs set by application code on every connection (not here):
--   foreign_keys=ON; journal_mode=WAL; synchronous=NORMAL; busy_timeout=5000
--
-- Conventions:
--   ids        : UUID v7 as TEXT
--   timestamps : INTEGER unix milliseconds UTC
--   money      : INTEGER centimes (1 DA = 100)
--   quantities : INTEGER thousandths (1.250 kg = 1250, 1 piece = 1000)
--   rates      : INTEGER basis points (19% = 1900)
--   booleans   : INTEGER 0/1
-- =====================================================================

-- ---------------------------------------------------------------------
-- Core / settings
-- ---------------------------------------------------------------------
CREATE TABLE settings (
  key   TEXT PRIMARY KEY,
  value TEXT NOT NULL                          -- JSON
);

-- Gap-free document counters. Allocate ONLY inside the document's transaction:
--   UPDATE counters SET value = value + 1 WHERE name = ? RETURNING value;
CREATE TABLE counters (
  name  TEXT PRIMARY KEY,
  value INTEGER NOT NULL DEFAULT 0 CHECK (value >= 0)
);
INSERT INTO counters (name, value) VALUES
  ('receipt_no', 0),
  ('purchase_no', 0),
  ('return_no', 0);

CREATE TABLE users (
  id            TEXT PRIMARY KEY,
  username      TEXT NOT NULL UNIQUE,
  display_name  TEXT NOT NULL,
  password_hash TEXT NOT NULL,                 -- argon2
  pin_hash      TEXT,                          -- argon2, quick login / manager override
  role          TEXT NOT NULL CHECK (role IN ('admin','manager','cashier')),
  language      TEXT NOT NULL DEFAULT 'ar' CHECK (language IN ('ar','fr','en')),
  is_active     INTEGER NOT NULL DEFAULT 1,
  created_at    INTEGER NOT NULL,
  deleted_at    INTEGER
);

CREATE TABLE tax_rates (
  id        TEXT PRIMARY KEY,
  name      TEXT NOT NULL,                     -- 'TVA 19%'
  rate_bp   INTEGER NOT NULL CHECK (rate_bp >= 0),
  is_active INTEGER NOT NULL DEFAULT 1
);

-- ---------------------------------------------------------------------
-- Catalog
-- ---------------------------------------------------------------------
CREATE TABLE categories (
  id         TEXT PRIMARY KEY,
  parent_id  TEXT REFERENCES categories(id),
  name_ar    TEXT,
  name_fr    TEXT,
  name_en    TEXT,
  sort_order INTEGER NOT NULL DEFAULT 0,
  deleted_at INTEGER,
  CHECK (name_ar IS NOT NULL OR name_fr IS NOT NULL OR name_en IS NOT NULL)
);
CREATE INDEX ix_categories_parent ON categories(parent_id);

CREATE TABLE products (
  id                 TEXT PRIMARY KEY,
  name_ar            TEXT,
  name_fr            TEXT,
  name_en            TEXT,
  category_id        TEXT REFERENCES categories(id),
  tax_rate_id        TEXT REFERENCES tax_rates(id),
  is_weighed         INTEGER NOT NULL DEFAULT 0,      -- sold by weight
  track_stock        INTEGER NOT NULL DEFAULT 1,
  track_expiry       INTEGER NOT NULL DEFAULT 0,      -- lots + expiry dates
  cost_cents         INTEGER NOT NULL DEFAULT 0 CHECK (cost_cents >= 0), -- per base unit
  regulated_max_cents INTEGER CHECK (regulated_max_cents IS NULL OR regulated_max_cents >= 0),
  min_stock_milli    INTEGER NOT NULL DEFAULT 0 CHECK (min_stock_milli >= 0),
  is_active          INTEGER NOT NULL DEFAULT 1,
  created_at         INTEGER NOT NULL,
  updated_at         INTEGER NOT NULL,
  deleted_at         INTEGER,
  CHECK (name_ar IS NOT NULL OR name_fr IS NOT NULL OR name_en IS NOT NULL)
);
CREATE INDEX ix_products_category ON products(category_id);

-- Sale units: piece / box / carton / kg. The base unit has factor 1000.
-- Stock is ALWAYS tracked in base-unit quantity.
CREATE TABLE product_units (
  id                    TEXT PRIMARY KEY,
  product_id            TEXT NOT NULL REFERENCES products(id),
  unit_name             TEXT NOT NULL,                -- piece, box, carton, kg
  factor_milli          INTEGER NOT NULL DEFAULT 1000 CHECK (factor_milli > 0),
  barcode               TEXT,
  retail_price_cents    INTEGER NOT NULL CHECK (retail_price_cents >= 0),
  wholesale_price_cents INTEGER CHECK (wholesale_price_cents IS NULL OR wholesale_price_cents >= 0),
  is_base               INTEGER NOT NULL DEFAULT 0,
  deleted_at            INTEGER
);
CREATE UNIQUE INDEX ux_units_barcode ON product_units(barcode)
  WHERE barcode IS NOT NULL AND deleted_at IS NULL;
CREATE UNIQUE INDEX ux_units_base ON product_units(product_id)
  WHERE is_base = 1 AND deleted_at IS NULL;
CREATE INDEX ix_units_product ON product_units(product_id);

CREATE TABLE lots (
  id          TEXT PRIMARY KEY,
  product_id  TEXT NOT NULL REFERENCES products(id),
  lot_code    TEXT,
  expiry_date TEXT,                                   -- YYYY-MM-DD
  received_at INTEGER NOT NULL
);
CREATE INDEX ix_lots_product ON lots(product_id);
CREATE INDEX ix_lots_expiry  ON lots(expiry_date);

-- ---------------------------------------------------------------------
-- Users-dependent operational tables
-- ---------------------------------------------------------------------
CREATE TABLE shifts (
  id                  TEXT PRIMARY KEY,
  user_id             TEXT NOT NULL REFERENCES users(id),
  opened_at           INTEGER NOT NULL,
  opening_cash_cents  INTEGER NOT NULL CHECK (opening_cash_cents >= 0),
  closed_at           INTEGER,
  counted_cash_cents  INTEGER,
  expected_cash_cents INTEGER,
  note                TEXT
);
CREATE UNIQUE INDEX ux_one_open_shift_per_user ON shifts(user_id) WHERE closed_at IS NULL;

CREATE TABLE cash_movements (                         -- APPEND-ONLY
  id           TEXT PRIMARY KEY,
  shift_id     TEXT NOT NULL REFERENCES shifts(id),
  amount_cents INTEGER NOT NULL CHECK (amount_cents <> 0),  -- + in, - out
  reason       TEXT NOT NULL,
  created_by   TEXT NOT NULL REFERENCES users(id),
  created_at   INTEGER NOT NULL
);
CREATE INDEX ix_cash_mov_shift ON cash_movements(shift_id);

-- ---------------------------------------------------------------------
-- Stock ledger (APPEND-ONLY). Quantities in BASE units.
-- ---------------------------------------------------------------------
CREATE TABLE stock_movements (
  id             TEXT PRIMARY KEY,
  product_id     TEXT NOT NULL REFERENCES products(id),
  lot_id         TEXT REFERENCES lots(id),
  quantity_milli INTEGER NOT NULL CHECK (quantity_milli <> 0),  -- + in, - out
  reason         TEXT NOT NULL CHECK (reason IN
    ('opening','purchase','sale','return_in','return_out','adjustment','inventory','loss')),
  ref_type       TEXT,
  ref_id         TEXT,
  unit_cost_cents INTEGER,
  note           TEXT,
  created_by     TEXT NOT NULL REFERENCES users(id),
  created_at     INTEGER NOT NULL,
  -- sign must match the reason (adjustment/inventory may go either way)
  CHECK (
    (reason IN ('opening','purchase','return_in')   AND quantity_milli > 0) OR
    (reason IN ('sale','return_out','loss')         AND quantity_milli < 0) OR
    (reason IN ('adjustment','inventory'))
  )
);
CREATE INDEX ix_stock_product ON stock_movements(product_id, created_at);
CREATE INDEX ix_stock_ref     ON stock_movements(ref_type, ref_id);
CREATE INDEX ix_stock_lot     ON stock_movements(lot_id);

-- Cached balance, maintained ONLY by the trigger below. Never write directly.
CREATE TABLE stock_levels (
  product_id     TEXT PRIMARY KEY REFERENCES products(id),
  quantity_milli INTEGER NOT NULL DEFAULT 0
);
CREATE TRIGGER trg_stock_level AFTER INSERT ON stock_movements
BEGIN
  INSERT INTO stock_levels (product_id, quantity_milli)
  VALUES (NEW.product_id, NEW.quantity_milli)
  ON CONFLICT (product_id) DO UPDATE
    SET quantity_milli = stock_levels.quantity_milli + excluded.quantity_milli;
END;

-- ---------------------------------------------------------------------
-- Customers and credit (كريدي)
-- ---------------------------------------------------------------------
CREATE TABLE customers (
  id                 TEXT PRIMARY KEY,
  name               TEXT NOT NULL,
  phone              TEXT,
  address            TEXT,
  notes              TEXT,
  credit_limit_cents INTEGER NOT NULL DEFAULT 0 CHECK (credit_limit_cents >= 0), -- 0 = no credit
  is_active          INTEGER NOT NULL DEFAULT 1,
  created_at         INTEGER NOT NULL,
  deleted_at         INTEGER
);

CREATE TABLE credit_ledger (                          -- APPEND-ONLY
  id           TEXT PRIMARY KEY,
  customer_id  TEXT NOT NULL REFERENCES customers(id),
  amount_cents INTEGER NOT NULL CHECK (amount_cents <> 0),  -- + debt up, - repayment
  kind         TEXT NOT NULL CHECK (kind IN ('sale','payment','return','adjustment')),
  method       TEXT CHECK (method IN ('cash','card','other')),
  ref_type     TEXT,
  ref_id       TEXT,
  note         TEXT,
  shift_id     TEXT REFERENCES shifts(id),
  created_by   TEXT NOT NULL REFERENCES users(id),
  created_at   INTEGER NOT NULL
);
CREATE INDEX ix_credit_customer ON credit_ledger(customer_id, created_at);
CREATE INDEX ix_credit_shift    ON credit_ledger(shift_id);

-- ---------------------------------------------------------------------
-- Suppliers and purchases
-- ---------------------------------------------------------------------
CREATE TABLE suppliers (
  id         TEXT PRIMARY KEY,
  name       TEXT NOT NULL,
  phone      TEXT,
  address    TEXT,
  notes      TEXT,
  created_at INTEGER NOT NULL,
  deleted_at INTEGER
);

CREATE TABLE purchases (                              -- IMMUTABLE
  id           TEXT PRIMARY KEY,
  purchase_no  INTEGER NOT NULL UNIQUE,
  supplier_id  TEXT NOT NULL REFERENCES suppliers(id),
  supplier_ref TEXT,                                  -- supplier's invoice number
  total_cents  INTEGER NOT NULL CHECK (total_cents >= 0),
  paid_cents   INTEGER NOT NULL DEFAULT 0 CHECK (paid_cents >= 0),
  created_by   TEXT NOT NULL REFERENCES users(id),
  created_at   INTEGER NOT NULL
);
CREATE INDEX ix_purchases_supplier ON purchases(supplier_id, created_at);

CREATE TABLE purchase_items (                         -- IMMUTABLE
  id              TEXT PRIMARY KEY,
  purchase_id     TEXT NOT NULL REFERENCES purchases(id),
  product_id      TEXT NOT NULL REFERENCES products(id),
  unit_id         TEXT NOT NULL REFERENCES product_units(id),
  lot_id          TEXT REFERENCES lots(id),
  quantity_milli  INTEGER NOT NULL CHECK (quantity_milli > 0),   -- in purchase unit
  unit_cost_cents INTEGER NOT NULL CHECK (unit_cost_cents >= 0), -- per purchase unit
  total_cents     INTEGER NOT NULL CHECK (total_cents >= 0)
);
CREATE INDEX ix_purchase_items_purchase ON purchase_items(purchase_id);
CREATE INDEX ix_purchase_items_product  ON purchase_items(product_id);

CREATE TABLE supplier_ledger (                        -- APPEND-ONLY
  id           TEXT PRIMARY KEY,
  supplier_id  TEXT NOT NULL REFERENCES suppliers(id),
  amount_cents INTEGER NOT NULL CHECK (amount_cents <> 0),  -- + we owe more, - we paid
  kind         TEXT NOT NULL CHECK (kind IN ('purchase','payment','return','adjustment')),
  ref_type     TEXT,
  ref_id       TEXT,
  note         TEXT,
  created_by   TEXT NOT NULL REFERENCES users(id),
  created_at   INTEGER NOT NULL
);
CREATE INDEX ix_supplier_ledger ON supplier_ledger(supplier_id, created_at);

-- ---------------------------------------------------------------------
-- Sales (IMMUTABLE). Totals are TAX-INCLUSIVE.
-- ---------------------------------------------------------------------
CREATE TABLE sales (
  id               TEXT PRIMARY KEY,
  receipt_no       INTEGER NOT NULL UNIQUE,           -- gap-free
  shift_id         TEXT NOT NULL REFERENCES shifts(id),
  user_id          TEXT NOT NULL REFERENCES users(id),
  customer_id      TEXT REFERENCES customers(id),
  price_mode       TEXT NOT NULL DEFAULT 'retail' CHECK (price_mode IN ('retail','wholesale')),
  subtotal_cents   INTEGER NOT NULL CHECK (subtotal_cents >= 0),   -- sum of line gross
  discount_cents   INTEGER NOT NULL DEFAULT 0 CHECK (discount_cents >= 0), -- line + cart discounts
  tax_cents        INTEGER NOT NULL DEFAULT 0 CHECK (tax_cents >= 0),
  stamp_duty_cents INTEGER NOT NULL DEFAULT 0 CHECK (stamp_duty_cents >= 0),
  total_cents      INTEGER NOT NULL CHECK (total_cents >= 0),
  paid_cents       INTEGER NOT NULL CHECK (paid_cents >= 0),
  change_cents     INTEGER NOT NULL DEFAULT 0 CHECK (change_cents >= 0),
  created_at       INTEGER NOT NULL
);
CREATE INDEX ix_sales_created  ON sales(created_at);
CREATE INDEX ix_sales_customer ON sales(customer_id);
CREATE INDEX ix_sales_shift    ON sales(shift_id);

CREATE TABLE sale_items (
  id                  TEXT PRIMARY KEY,
  sale_id             TEXT NOT NULL REFERENCES sales(id),
  product_id          TEXT NOT NULL REFERENCES products(id),
  unit_id             TEXT NOT NULL REFERENCES product_units(id),
  lot_id              TEXT REFERENCES lots(id),
  name_snapshot       TEXT NOT NULL,
  quantity_milli      INTEGER NOT NULL CHECK (quantity_milli > 0),  -- in sale unit
  base_quantity_milli INTEGER NOT NULL CHECK (base_quantity_milli > 0),
  unit_price_cents    INTEGER NOT NULL CHECK (unit_price_cents >= 0),
  discount_cents      INTEGER NOT NULL DEFAULT 0 CHECK (discount_cents >= 0),
  tax_rate_bp         INTEGER NOT NULL DEFAULT 0 CHECK (tax_rate_bp >= 0),
  tax_cents           INTEGER NOT NULL DEFAULT 0 CHECK (tax_cents >= 0),
  total_cents         INTEGER NOT NULL CHECK (total_cents >= 0),   -- after discounts, tax-inclusive
  unit_cost_cents     INTEGER NOT NULL DEFAULT 0                   -- per BASE unit, for profit
);
CREATE INDEX ix_sale_items_sale    ON sale_items(sale_id);
CREATE INDEX ix_sale_items_product ON sale_items(product_id);

CREATE TABLE payments (
  id           TEXT PRIMARY KEY,
  sale_id      TEXT NOT NULL REFERENCES sales(id),
  method       TEXT NOT NULL CHECK (method IN ('cash','card','credit','other')),
  amount_cents INTEGER NOT NULL CHECK (amount_cents > 0),
  created_at   INTEGER NOT NULL
);
CREATE INDEX ix_payments_sale ON payments(sale_id);

-- ---------------------------------------------------------------------
-- Returns (IMMUTABLE)
-- ---------------------------------------------------------------------
CREATE TABLE sale_returns (
  id            TEXT PRIMARY KEY,
  return_no     INTEGER NOT NULL UNIQUE,              -- gap-free
  sale_id       TEXT NOT NULL REFERENCES sales(id),
  shift_id      TEXT NOT NULL REFERENCES shifts(id),
  refund_method TEXT NOT NULL CHECK (refund_method IN ('cash','credit_note','customer_credit')),
  total_cents   INTEGER NOT NULL CHECK (total_cents >= 0),
  reason        TEXT,
  created_by    TEXT NOT NULL REFERENCES users(id),
  created_at    INTEGER NOT NULL
);
CREATE INDEX ix_returns_sale  ON sale_returns(sale_id);
CREATE INDEX ix_returns_shift ON sale_returns(shift_id);

CREATE TABLE sale_return_items (
  id             TEXT PRIMARY KEY,
  return_id      TEXT NOT NULL REFERENCES sale_returns(id),
  sale_item_id   TEXT NOT NULL REFERENCES sale_items(id),
  quantity_milli INTEGER NOT NULL CHECK (quantity_milli > 0),
  total_cents    INTEGER NOT NULL CHECK (total_cents >= 0),
  restock        INTEGER NOT NULL DEFAULT 1            -- 0 = damaged, not returned to stock
);
CREATE INDEX ix_return_items_return ON sale_return_items(return_id);
CREATE INDEX ix_return_items_item   ON sale_return_items(sale_item_id);

-- ---------------------------------------------------------------------
-- Held carts (the ONLY freely deletable operational table) and audit
-- ---------------------------------------------------------------------
CREATE TABLE held_carts (
  id         TEXT PRIMARY KEY,
  user_id    TEXT NOT NULL REFERENCES users(id),
  label      TEXT,
  payload    TEXT NOT NULL,                            -- JSON
  created_at INTEGER NOT NULL
);

CREATE TABLE audit_log (                               -- APPEND-ONLY
  id         TEXT PRIMARY KEY,
  user_id    TEXT REFERENCES users(id),
  action     TEXT NOT NULL,                            -- 'price_override','stock_adjust','void',...
  entity     TEXT,
  entity_id  TEXT,
  details    TEXT,                                     -- JSON
  created_at INTEGER NOT NULL
);
CREATE INDEX ix_audit_created ON audit_log(created_at);
CREATE INDEX ix_audit_entity  ON audit_log(entity, entity_id);

-- =====================================================================
-- Integrity triggers
-- =====================================================================

-- APPEND-ONLY tables
CREATE TRIGGER no_upd_stock     BEFORE UPDATE ON stock_movements BEGIN SELECT RAISE(ABORT,'append-only'); END;
CREATE TRIGGER no_del_stock     BEFORE DELETE ON stock_movements BEGIN SELECT RAISE(ABORT,'append-only'); END;
CREATE TRIGGER no_upd_credit    BEFORE UPDATE ON credit_ledger   BEGIN SELECT RAISE(ABORT,'append-only'); END;
CREATE TRIGGER no_del_credit    BEFORE DELETE ON credit_ledger   BEGIN SELECT RAISE(ABORT,'append-only'); END;
CREATE TRIGGER no_upd_sup       BEFORE UPDATE ON supplier_ledger BEGIN SELECT RAISE(ABORT,'append-only'); END;
CREATE TRIGGER no_del_sup       BEFORE DELETE ON supplier_ledger BEGIN SELECT RAISE(ABORT,'append-only'); END;
CREATE TRIGGER no_upd_audit     BEFORE UPDATE ON audit_log       BEGIN SELECT RAISE(ABORT,'append-only'); END;
CREATE TRIGGER no_del_audit     BEFORE DELETE ON audit_log       BEGIN SELECT RAISE(ABORT,'append-only'); END;
CREATE TRIGGER no_upd_cash_mov  BEFORE UPDATE ON cash_movements  BEGIN SELECT RAISE(ABORT,'append-only'); END;
CREATE TRIGGER no_del_cash_mov  BEFORE DELETE ON cash_movements  BEGIN SELECT RAISE(ABORT,'append-only'); END;

-- IMMUTABLE tables
CREATE TRIGGER no_upd_sales         BEFORE UPDATE ON sales             BEGIN SELECT RAISE(ABORT,'immutable'); END;
CREATE TRIGGER no_del_sales         BEFORE DELETE ON sales             BEGIN SELECT RAISE(ABORT,'immutable'); END;
CREATE TRIGGER no_upd_sale_items    BEFORE UPDATE ON sale_items        BEGIN SELECT RAISE(ABORT,'immutable'); END;
CREATE TRIGGER no_del_sale_items    BEFORE DELETE ON sale_items        BEGIN SELECT RAISE(ABORT,'immutable'); END;
CREATE TRIGGER no_upd_payments      BEFORE UPDATE ON payments          BEGIN SELECT RAISE(ABORT,'immutable'); END;
CREATE TRIGGER no_del_payments      BEFORE DELETE ON payments          BEGIN SELECT RAISE(ABORT,'immutable'); END;
CREATE TRIGGER no_upd_returns       BEFORE UPDATE ON sale_returns      BEGIN SELECT RAISE(ABORT,'immutable'); END;
CREATE TRIGGER no_del_returns       BEFORE DELETE ON sale_returns      BEGIN SELECT RAISE(ABORT,'immutable'); END;
CREATE TRIGGER no_upd_return_items  BEFORE UPDATE ON sale_return_items BEGIN SELECT RAISE(ABORT,'immutable'); END;
CREATE TRIGGER no_del_return_items  BEFORE DELETE ON sale_return_items BEGIN SELECT RAISE(ABORT,'immutable'); END;
CREATE TRIGGER no_upd_purchases     BEFORE UPDATE ON purchases         BEGIN SELECT RAISE(ABORT,'immutable'); END;
CREATE TRIGGER no_del_purchases     BEFORE DELETE ON purchases         BEGIN SELECT RAISE(ABORT,'immutable'); END;
CREATE TRIGGER no_upd_purchase_items BEFORE UPDATE ON purchase_items   BEGIN SELECT RAISE(ABORT,'immutable'); END;
CREATE TRIGGER no_del_purchase_items BEFORE DELETE ON purchase_items   BEGIN SELECT RAISE(ABORT,'immutable'); END;

-- Shifts: a closed shift can no longer change; shifts are never deleted
CREATE TRIGGER no_upd_closed_shift BEFORE UPDATE ON shifts
WHEN OLD.closed_at IS NOT NULL BEGIN SELECT RAISE(ABORT,'closed-shift'); END;
CREATE TRIGGER no_del_shift BEFORE DELETE ON shifts BEGIN SELECT RAISE(ABORT,'immutable'); END;

-- Counters: never decrease, never deleted (protects gap-free numbering)
CREATE TRIGGER no_dec_counter BEFORE UPDATE ON counters
WHEN NEW.value < OLD.value BEGIN SELECT RAISE(ABORT,'counter-decrease'); END;
CREATE TRIGGER no_del_counter BEFORE DELETE ON counters BEGIN SELECT RAISE(ABORT,'immutable'); END;
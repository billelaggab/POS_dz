-- =====================================================================
-- 0002_add_plu.sql — Add PLU column to products
--
-- PLU (Price Look Up) codes for cashier scanning
-- NULL allowed for legacy items; unique when NOT NULL, not deleted
-- =====================================================================

ALTER TABLE products ADD COLUMN plu TEXT;

CREATE UNIQUE INDEX ux_products_plu ON products(plu)
  WHERE plu IS NOT NULL AND deleted_at IS NULL;
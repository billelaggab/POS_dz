# PROGRESS — POS for Algerian Supermarkets

## Phases

### PHASE 0 — Foundation ✅
- [x] 1. Scaffold React+TypeScript + Tauri 2 project
- [x] 2. Install dependencies from whitelist
- [x] 3. Configure vite.config.ts, tsconfig, eslint, .gitignore
- [x] 4. Configure tauri.conf.json
- [x] 5. Set up i18n (ar/fr/en) with RTL support
- [x] 6. Configure Tailwind with Cairo font and logical utilities
- [x] 7. Implement formatMoney() + tests
- [x] 8. Add RTL check script
- [x] 9. Create demo screen
- [x] 10. Create Rust skeleton (lib.rs, main.rs, error.rs, modules)
- [x] 11. Fix migration 0001_init.sql with immutability triggers
- [x] 12. Set up CI workflow
- [x] 13. Create decisions doc

### PHASE 1 — Calculation core (domain/) ✅
- [x] 1. Implemented Money type (i64 centimes) with checked arithmetic
- [x] 2. Implemented Quantity type (i64 thousandths) for weighed items
- [x] 3. Implemented TaxRate (basis points) and tax calculation functions
- [x] 4. Implemented cart and line items with discount allocation
- [x] 5. All 47 unit tests pass
- [x] 6. Created review document at `docs/review/phase1-cases.md`

***Owner review required***: Please review `docs/review/phase1-cases.md` before proceeding to Phase 2.

### PHASE 2 — Database layer ✅
- [x] 1. Updated `db::Db` with migrations including 0002
- [x] 2. Created `db::repos/settings` repository with typed get/set
- [x] 3. Created `db::repos/counters` for gap-free document numbering
- [x] 4. Created `db::Clock` trait abstraction for testable time
- [x] 5. Added tests: migration checksum, append-only immutability, PLU uniqueness
- [x] 6. All tests pass (cargo fmt, clippy, test)

---

## Decisions & Deviations

| Phase | Decision | Rationale |
|-------|----------|-----------|
| 0 | pnpm create tauri-app fails - will scaffold manually | Command is interactive, will create structure manually |
| 0 | packageManager set to `pnpm@12.30.1` | Matches installed version |
| 0 | React 19 (latest) compatible with Tauri 2 | Auto-selected by ecosystem |
| 0 | i18next@23 required for react-i18next@18 | Version mismatch caused TS errors with `useTranslation` hook union types |
| 0 | Custom number formatting in formatMoney() | `toLocaleString()` uses locale-specific spaces (narrow no-break space), but Algerian formatting requires regular spaces and comma decimal for Arabic/French |
| 0 | Always show 2 decimal places for subunit | Consistent display of centimes in the UI |
| 0 | Edition set to "2021" in Cargo.toml | Rust 2024 edition doesn't exist; "2021" is the current stable edition |
| 0 | `dirs` crate NOT added to dependencies | Not on the MASTERPROMPT whitelist; LicenseManager accepts app_data_dir from Tauri's `app.path().app_data_dir()` instead |
| 0 | Icon-only bundle (icon.ico) | Only icon.ico exists in icons/; icon.png reference removed from tauri.conf.json |
| 0 | Minimal 222-byte icon.ico created | Valid ICO file for Windows resource generation |

---

## Stop gates

- After PHASE 1: Owner must review `docs/review/phase1-cases.md`
- After PHASE 7: Manual hardware verification required

---

## Last updated
2026-12-21 — Phase 3 complete, translation fixes applied.

### Translation fixes (Dec 21)
- Fixed i18n key references: `t('title')` → `t('sales.title')` to properly use namespaced translations
- Added missing `sales.removeItem` translation key to ar/fr/en locale files
- Fixed Arabic typo: "المجمو الفرعي" → "المجموع الفرعي"
- Payment buttons now properly disabled when cart is empty
- All translations (ar/fr/en) now work correctly across the sales screen

Phase 3 - Sales Screen ✅:
- ✅ Created `src/lib/format.ts` with money/quantity formatting utilities
- ✅ Created `src/features/sales/store.ts` with zustand cart state management
- ✅ Created `src/features/sales/Screen.tsx` with sales UI (product list, cart, totals)
- ✅ Created shadcn/ui components: Button, Card, Input, Badge
- ✅ Updated `i18n.ts` to load translations from JSON files
- ✅ Added sales translations (ar, fr, en)
- ✅ All 24 frontend tests pass (i18n + format + formatTaxRate + formatQuantity)
- ✅ Fixed French number formatting to use regular spaces (U+0020) instead of non-breaking spaces (U+202F)
- ✅ Added formatTaxRate() helper (19% = 1900 basis points, 9% = 900, etc.)
- ✅ Added formatQuantity() helper (1.000 kg = 1000 thousandths)
- ✅ RTL layout verified with Tailwind logical utilities
- ✅ Cairo font imported for Arabic text rendering
- ✅ Payment flow foundations in place

Phase 1 complete:
- `tauri.conf.json` updated to Tauri 2 format with proper bundle configuration
- `Cargo.toml` edition fixed to "2021", `dirs` dependency removed, 8 unused dependencies removed
- Migration `0001_init.sql` exists with all append-only and immutable triggers
- Rust skeleton files in place and compiling
- `icons/icon.ico` created (222 bytes minimal valid ICO)
- All unused dependencies removed (argon2, base64, calamine, csv, ed25519-dalek, machine-uid, rand, ts-rs)

Phase 2 summary:
- `db::repos/settings` - Typed get/set for settings with JSON serialization
- `db::repos/counters` - Gap-free sequential document numbering (receipts, purchases, returns)
- `db::Clock` trait - Testable time abstraction with MockClock and FixedClock
- Migration 0002 - Added `plu` column to products with uniqueness constraint
- Tests verify append-only and immutable table constraints via SQL triggers

## Stop gates

- After PHASE 1: Owner must review `docs/review/phase1-cases.md`
- After PHASE 7: Manual hardware verification required
# MASTERPROMPT — Offline POS for Algerian supermarkets

You are the lead engineer. Build this product end-to-end by following this document.
Read it fully before acting. `AGENTS.md` (already in the repo) holds the permanent rules;
this file holds the build plan. If they conflict, `AGENTS.md` wins, except for the
dependency whitelist in section 3, which is explicitly pre-approved by the product owner.

---

## 1. Mission and fixed decisions

Product: commercial, single-store, offline-first desktop POS for Algerian grocery stores/supermarkets.

| Topic | Decision |
|---|---|
| Stack | Tauri 2 + Rust (backend, all business logic) + SQLite; React + TypeScript strict + Vite + Tailwind v4 + shadcn/ui; i18next |
| Languages | Arabic (default, RTL), French, English. Latin digits 0-9 everywhere |
| Font | Cairo, bundled locally via `@fontsource-variable/cairo`. No CDN |
| Currency | DZD. Money stored as `i64` centimes. Never float |
| OS | Windows 10/11 x64 ONLY. Platform-specific code lives in `#[cfg(windows)]` with a stub fallback so the crate still compiles elsewhere |
| Tax | Prices are TTC (tax-inclusive). `tax_enabled` setting, default FALSE (IFU merchants). Rates 19%, 9%, exempt configurable per product |
| Receipt | Print a "Ticket de caisse / وصل صندوق". Never claim to be an official certified invoice |
| Licensing | Perpetual, offline, Ed25519 signed, tied to machine id, 30-day trial, read-only mode when unlicensed |
| Hardware | All optional and toggled in settings (receipt printer 58/80mm, barcode scanner as keyboard wedge, scale barcodes, cash drawer via printer). Customer display and touch screen hardware: none. Touch mode = UI toggle only |
| Scope now | One store. No multi-branch sync, e-commerce, mobile app, serial scales, macOS/Linux builds |

Existing files you must locate first (they may be at repo root or elsewhere): `AGENTS.md`, `0001_init.sql`.
Move `0001_init.sql` to `src-tauri/migrations/0001_init.sql` if needed.

---

## 2. Operating protocol (follow strictly)

1. **State file.** Maintain `docs/PROGRESS.md`: a checklist of every phase/task below with status
   `[ ]`, `[~]`, `[x]`, plus a "Decisions & deviations" log. Create it in Phase 0 if missing.
   At the start of every session: read `AGENTS.md`, this file, `docs/PROGRESS.md`, `git log --oneline -20`,
   then resume at the first unfinished task. Never redo finished work.
2. **Specs.** Before each phase, write its spec to `docs/specs/NNN-name.md` (short: scope, types, rules,
   required tests, done-when). Then implement. Keep specs updated if you deviate.
3. **Tests first** for anything touching money, tax, stock, credit, receipt numbering, permissions, licensing.
4. **Quality gate** before every commit (all must pass):
   ```
   pnpm lint && pnpm typecheck && pnpm test
   (cd src-tauri && cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test)
   ```
   Never weaken a test, lint rule, or gate to make it pass. Never use `#[allow]`, `eslint-disable`,
   `@ts-ignore`, or `unwrap()/expect()` in non-test code without a one-line justification comment.
5. **Commits.** One commit per task, conventional format `feat(stock): ...`. After each phase: update
   PROGRESS.md and `git tag phase-N`. Never `git push`. Never commit secrets, `*.key`, `*.db`.
6. **Autonomy.** Do not ask the user questions that this document or common sense answers.
   Make the most conservative decision, log it in PROGRESS.md "Decisions", continue.
   Ask only for the stop conditions in section 9.
7. **Scope discipline.** Implement only what the current phase lists. Note ideas in `docs/backlog.md`.
8. **Verification honesty.** You cannot see the GUI or real hardware. Do not claim UI/printing "works"
   unless covered by an automated test or a build. Put everything needing a human into
   `docs/HUMAN_TODO.md` (with exact steps), and continue.
9. **Context hygiene.** Prefer small files (<400 lines). If context is getting long, finish the current
   task, commit, update PROGRESS.md, and end the session with a summary. The user resumes with
   "Read MASTERPROMPT.md and continue."
10. **Windows/PowerShell.** Assume the dev shell is PowerShell. Provide cross-platform Node scripts
    (`scripts/*.mjs`) instead of bash scripts.

---

## 3. Pre-approved dependency whitelist

Anything not listed here requires asking the user (state name, reason, alternatives).

**Rust (`cargo add`):** `tauri` (+ plugins: `tauri-plugin-dialog`, `tauri-plugin-fs`, `tauri-plugin-updater`,
`tauri-plugin-single-instance`), `serde`, `serde_json`, `thiserror`, `rusqlite` (features `bundled`, `backup`),
`rusqlite_migration`, `uuid` (v7), `argon2`, `rand`, `ed25519-dalek`, `base64`, `machine-uid`, `chrono`
(only for calendar/report dates), `csv`, `calamine`, `ts-rs`, `windows` (only features needed for the
print spooler; `#[cfg(windows)]`), `proptest` (dev), `tempfile` (dev).

**Frontend (`pnpm add`):** `react-router-dom`, `zustand`, `@tanstack/react-virtual`, `lucide-react`,
`clsx`, `tailwind-merge`, `class-variance-authority`, shadcn/ui and the Radix packages it installs,
`recharts`, `@tauri-apps/api` and matching `@tauri-apps/plugin-*`, dev: `jsdom`, `@testing-library/react`,
`@testing-library/user-event`, `prettier` (optional).

Pin versions via lockfiles. Commit `Cargo.lock` and `pnpm-lock.yaml`.

---

## 4. Cross-cutting specifications

### S1. Money, quantity, tax (domain/, pure Rust)
- `Money(i64)` centimes; `Quantity(i64)` thousandths (1.250 kg = 1250, 1 piece = 1000); `TaxRate(u32)` basis points.
- Checked arithmetic everywhere; `i128` intermediates; never panic; return `MoneyError`.
- `line_gross = round_half_away(unit_price * qty / 1000)`.
- `tax_from_inclusive(total, rate) = round_half_away(total * rate / (10000 + rate))`.
- Line discount `0 <= d <= gross`. Cart discount (absolute Money) allocated proportionally to line totals by
  largest-remainder (ties -> lowest index); allocations sum exactly to the discount; line tax computed AFTER discounts.
- `tax_enabled=false` => all taxes 0.
- Reference values (must be tests): 119.00@19% -> 19.00; 109.00@9% -> 9.00; 100.00@19% -> 15.97;
  1.250 kg x 380.00 = 475.00; 1.00 DA discount over three 10.00 lines -> 0.34/0.33/0.33; 2 cartons x12 -> base 24000.
- Stamp duty (droit de timbre): setting-driven (`stamp_duty.enabled` default false, `rate_bp`, `min_cents`, `max_cents`,
  applies only to the cash-paid part). Compute in domain, fully configurable, with a comment that values must be
  verified by an accountant.
- Frontend: single `formatMoney(cents, lang)` helper in `src/lib/format.ts` (integer math, `fr-FR` grouping,
  decimals shown only if centimes != 0, suffix `د.ج` for ar, `DA` otherwise). Tests included.

### S2. Roles and permissions
Roles: `admin`, `manager`, `cashier`. Permissions are a Rust enum; each Tauri command calls `require(&session, Perm::X)`.

| Permission | cashier | manager | admin |
|---|:-:|:-:|:-:|
| sell, hold/recall carts, view own shift | ✔ | ✔ | ✔ |
| open/close own shift | ✔ | ✔ | ✔ |
| customer payment collection (credit repayment) | ✔ | ✔ | ✔ |
| line/cart discount up to `discount.cashier_max_bp` (default 0) | limited | ✔ | ✔ |
| price override, discount above limit, returns, void, open drawer w/o sale, cash in/out | needs manager PIN override | ✔ | ✔ |
| products, categories, prices, units, import | ✘ | ✔ | ✔ |
| stock adjust/inventory, purchases, suppliers | ✘ | ✔ | ✔ |
| reports, all shifts | ✘ | ✔ | ✔ |
| users, settings, hardware, backup/restore, license | ✘ | ✘ | ✔ |

Manager PIN override: `authorize_override(pin) -> one-shot token` (expires in 60 s, single use, scoped to one action).
Every sensitive action writes `audit_log` (who, action, entity, details JSON incl. approver).

### S3. Settings keys (table `settings`, JSON values; typed accessor module with defaults)
`store.name_ar/fr`, `store.address`, `store.phone`, `store.rc`, `store.nif`, `store.nis`, `store.ai`,
`language`, `tax_enabled`(false), `stamp_duty.*`, `allow_negative_stock`(true), `discount.cashier_max_bp`(0),
`receipt.width`(`58|80`), `receipt.header_lines`, `receipt.footer_lines`, `receipt.copies`, `receipt.auto_print`,
`hardware.printer.{enabled,mode(spooler|network|file),name,host,port,dots_width,cut,codepage_agnostic=true}`,
`hardware.drawer.{enabled,pulse_pin}`, `hardware.scanner.{prefix,suffix,max_interval_ms}`,
`hardware.scale.{enabled,format}`, `ui.touch_mode`, `backup.{enabled,dir,keep}`, `first_run_done`.

### S4. Error codes (Rust enum `AppError` -> `{code, params}` serialized to UI; UI maps `errors.<CODE>` in all 3 locales)
`UNAUTHENTICATED`, `FORBIDDEN`, `INVALID_CREDENTIALS`, `OVERRIDE_REQUIRED`, `OVERRIDE_INVALID`, `NO_OPEN_SHIFT`,
`SHIFT_ALREADY_OPEN`, `STOCK_INSUFFICIENT`, `PRODUCT_NOT_FOUND`, `BARCODE_DUPLICATE`, `CREDIT_LIMIT_EXCEEDED`,
`CUSTOMER_REQUIRED_FOR_CREDIT`, `PAYMENT_INSUFFICIENT`, `PRICE_ABOVE_REGULATED`, `DISCOUNT_INVALID`,
`RETURN_EXCEEDS_SOLD`, `LICENSE_REQUIRED`, `LICENSE_INVALID`, `READ_ONLY_MODE`, `VALIDATION`, `DB`, `HARDWARE`, `INTERNAL`.
Never leak raw English/SQL messages to the UI (log them instead).

### S5. Sale transaction (the most important code path)
`complete_sale(input)` — the frontend sends only: lines (product_id, unit_id, quantity_milli, optional
unit_price override + approval token, line discount), cart discount, customer_id, price_mode, payments[]. The backend
**recomputes everything** (prices from DB, totals via domain) and ignores any client totals. In ONE transaction:
1. require open shift + permission; check license writable.
2. Validate regulated price ceiling (warn or block per setting), stock policy, credit rules
   (credit payment needs customer, within `credit_limit_cents`).
3. Allocate `receipt_no` from `counters` (gap-free, inside tx).
4. Insert `sales`, `sale_items` (snapshot name, price, tax rate, cost; lines for lot-tracked products are split
   per lot using FEFO), `payments`.
5. Insert negative `stock_movements` (reason `sale`, in base units) for stock-tracked products.
6. For `credit` payments insert `credit_ledger` (kind `sale`, positive).
7. Change = cash tendered - cash due, only when cash overpays; credit/card must not exceed their due.
8. Return a `ReceiptData` DTO. Hardware printing happens AFTER commit and its failure never rolls back the sale
   (return `print_status` separately).
Tests: mixed payment, credit sale, rollback leaves counter unchanged, FEFO split, negative stock policy,
tampered client price ignored.

### S6. Weighed-item barcodes
Setting `hardware.scale.format` JSON: `{prefix:"2", plu_start:1, plu_len:5, value_len:5, value_type:"weight|price", value_scale:...}`
with EAN-13 check digit validation. Pure function `parse_scale_barcode(code, format) -> Option<{plu, weight_milli|price_cents}>`.
Products get a unique `plu` column (migration `0002`). Regular barcode lookup first, scale parse second.
Tests with realistic codes (e.g. `2 00123 01250 x`).

### S7. Search (must be instant)
Frontend loads a compact catalog (`get_catalog` command) into memory with pre-normalized strings; barcode lookup via `Map`.
Normalization function `normalizeText` (shared logic documented, unit-tested): lowercase, strip Latin diacritics,
strip Arabic tashkeel & tatweel, unify alef forms (أإآ→ا), ى→ي, ة→ه, trim/collapse spaces.
Search = all query tokens must match any of ar/fr/en names, barcode, PLU. Target <50 ms for 20k products
(write a perf test with generated data and a generous threshold). Refresh catalog after product/stock mutations.

### S8. Receipt rendering and printing
- Pure TS `buildReceiptLayout(data, lang, widthDots) -> Line[]` (testable: text, alignment, bold, columns, separator, barcode/QR optional later).
- Canvas renderer draws the layout with Cairo (await `document.fonts.load`), respecting RTL alignment; same
  renderer powers the on-screen preview. Latin digits. Product names wrapped in bidi-safe isolation.
- Threshold to 1-bit, pack bytes, send to Rust: `print_raster({width, height, data_b64, open_drawer, cut})`.
- Rust: pure `escpos` encoder (GS v 0 raster in bands of ≤255 rows, feed, GS V cut, ESC p drawer pulse) fully unit-tested on bytes.
  Transport traits: `ReceiptPrinter { fn print(&self, bytes) }` with `Null`, `WindowsSpooler` (RAW datatype, `#[cfg(windows)]`),
  `Network` (TCP, default port 9100, timeout), `FileDump` (writes PNG/bytes to app data for debugging).
- Dots width default: 58mm → 384, 80mm → 576 (configurable).
- Receipt content: store header (name, address, RC/NIF/NIS/AI when set), "وصل صندوق / Ticket de caisse", receipt no,
  date/time, cashier, lines (qty × price, line total), discount, TVA breakdown only if `tax_enabled`, total, payments, change,
  customer balance if credit, footer. Reprint is marked "DUPLICATA / نسخة".

### S9. Licensing
- Machine id from `machine-uid`, hashed (SHA-style via available crates; if no hash crate is whitelisted, display the raw id base64-shortened — do NOT add crates).
- License file = JSON `{customer, machine_id, issued_at, updates_until, edition, signature}`; signature is Ed25519 over canonical bytes.
  App embeds the PUBLIC key only. Generate a DEV keypair for development under `tools/licensegen/keys/` (gitignored, `*.key` ignored).
- `tools/licensegen`: separate small Rust CLI (own Cargo project, not part of the app bundle): `keygen`, `sign --machine-id --customer --updates-until`.
- States: `Trial(days_left)`, `Licensed`, `Expired` → read-only mode (reads, reports, export, backup allowed; all writes return `READ_ONLY_MODE`).
- Trial start stored in DB and mirrored in a second location in app data; clock-rollback detection using a monotonic `last_seen_at`.
- `updates_until` is compared with the app BUILD date: newer builds than the date are refused to activate (but the app keeps working).
- Do not over-engineer anti-piracy.

### S10. Keyboard shortcuts (POS screen; show a help overlay on F1)
`F1` help · `F2` focus search/scan · `F3` customer · `F4` hold cart · `F5` recall held · `F6` edit qty of selected line ·
`F7` line discount · `F8` cart discount · `F9` toggle retail/wholesale · `F10` new/clear sale (confirm) ·
`F12` or `Ctrl+Enter` pay · `Del` remove line · `↑/↓` select line · `+/-` qty · `Esc` close dialog/cancel.
Scanner detection: key bursts with inter-key gap < `max_interval_ms` (default 50) ending with Enter (or configured suffix) → barcode.
Do not steal scanner input when a text field other than the search box is focused.

---

## 5. Phase plan

For every phase: write spec → tests first (where listed) → implement → quality gate → update PROGRESS.md → commit → tag.

### PHASE 0 — Foundation
1. **Scaffold.** If no `package.json`: run `pnpm create tauri-app` for a React+TypeScript template (pnpm, identifier `dz.mypos.desktop`)
   in a temporary directory, then move the generated files into the repo root without overwriting `AGENTS.md`/`MASTERPROMPT.md`/`docs`; delete the temp dir.
   Verify the actual generated layout and adapt. Remove demo CSS/assets (`App.css`, `react.svg`, greet command).
2. **Dependencies** from the whitelist needed for this phase: `i18next react-i18next @fontsource-variable/cairo tailwindcss @tailwindcss/vite react-router-dom zustand`,
   dev: `vitest eslint @eslint/js typescript-eslint eslint-plugin-react-hooks jsdom`. Set `packageManager` in package.json.
3. **Config:** `vite.config.ts` (Tauri dev server port 1420, tailwind plugin, vitest), strict `tsconfig` (`strict`, `noUncheckedIndexedAccess`, `resolveJsonModule`),
   `eslint.config.js` (flat config, ignore `dist`, `src-tauri`, `src/bindings`), `.gitignore` (node_modules, dist, target, `*.db`, `*.key`, `tools/licensegen/keys`).
4. **tauri.conf.json:** productName "POS", identifier `dz.mypos.desktop`, window 1280×800 (min 1024×640), bundle targets `["nsis"]`,
   `webviewInstallMode: {type:"offlineInstaller", silent:true}`, CSP null for now (tighten in Phase 14).
5. **i18n:** `src/i18n.ts` with ar/fr/en JSON, default `ar`, persists choice, sets `<html lang dir>` on change (`ar`→rtl). Locale files in `src/locales/`.
   Test: all three locale files have IDENTICAL key sets.
6. **Cairo + Tailwind:** `@theme { --font-sans: "Cairo Variable", system-ui, sans-serif }`.
7. **`formatMoney`** + tests (475 DA / `475 د.ج`, 1 234 567,50 DA, negatives, no Arabic-Indic digits).
8. **`scripts/check-rtl.mjs`:** fails on physical Tailwind utilities (`ml- mr- pl- pr- left- right- text-left text-right`) in `src/**/*.{ts,tsx,css}`;
   wire into `pnpm lint`. Add scripts: `lint`, `typecheck`, `test`, `build`, `tauri`.
9. **Demo screen** (temporary, replaced in Phase 6): language switcher + mixed text test (Arabic sentence containing
   `Lait Candia 1L (UHT)`, weight line, big amount) using `<Trans>` and `<bdi>`.
10. **Rust skeleton:** `src-tauri/src/{lib.rs,main.rs,error.rs}` + empty modules `commands/ domain/ db/ hardware/ printing/ license/`,
    `AppError` with stable codes (S4), `ts-rs` export setup writing to `src/bindings/` (generated; never hand-edit; add an npm script `gen:types`
    that runs the export test and a CI check that generated files are up to date).
11. **Migration fix:** ensure `0001_init.sql` ends with these immutability triggers (append only the missing ones; the file has not been released yet):
    ```sql
    CREATE TRIGGER no_upd_sales BEFORE UPDATE ON sales BEGIN SELECT RAISE(ABORT,'immutable'); END;
    CREATE TRIGGER no_del_sales BEFORE DELETE ON sales BEGIN SELECT RAISE(ABORT,'immutable'); END;
    CREATE TRIGGER no_upd_sale_items BEFORE UPDATE ON sale_items BEGIN SELECT RAISE(ABORT,'immutable'); END;
    CREATE TRIGGER no_del_sale_items BEFORE DELETE ON sale_items BEGIN SELECT RAISE(ABORT,'immutable'); END;
    CREATE TRIGGER no_upd_payments BEFORE UPDATE ON payments BEGIN SELECT RAISE(ABORT,'immutable'); END;
    CREATE TRIGGER no_del_payments BEFORE DELETE ON payments BEGIN SELECT RAISE(ABORT,'immutable'); END;
    CREATE TRIGGER no_upd_returns BEFORE UPDATE ON sale_returns BEGIN SELECT RAISE(ABORT,'immutable'); END;
    CREATE TRIGGER no_del_returns BEFORE DELETE ON sale_returns BEGIN SELECT RAISE(ABORT,'immutable'); END;
    CREATE TRIGGER no_upd_return_items BEFORE UPDATE ON sale_return_items BEGIN SELECT RAISE(ABORT,'immutable'); END;
    CREATE TRIGGER no_del_return_items BEFORE DELETE ON sale_return_items BEGIN SELECT RAISE(ABORT,'immutable'); END;
    CREATE TRIGGER no_upd_cash_mov BEFORE UPDATE ON cash_movements BEGIN SELECT RAISE(ABORT,'append-only'); END;
    CREATE TRIGGER no_del_cash_mov BEFORE DELETE ON cash_movements BEGIN SELECT RAISE(ABORT,'append-only'); END;
    ```
    Once Phase 2 commits, `0001` is FROZEN forever; later changes use `0002+`.
12. **CI** `.github/workflows/ci.yml` on `windows-latest`: pnpm install --frozen-lockfile, lint, typecheck, test, build, `cargo fmt --check`, clippy `-D warnings`, `cargo test` (working-directory `src-tauri`), plus the generated-types-up-to-date check.
13. **opencode.json:** `ask` for `pnpm add*`, `cargo add*`, `git push*`.
14. **Docs:** `docs/PROGRESS.md`, `docs/HUMAN_TODO.md`, `docs/backlog.md`, `docs/decisions/0001-stack.md` (short ADR).
**Acceptance:** all gates green; `cargo build` for `src-tauri` succeeds. Add to HUMAN_TODO: "run `pnpm tauri dev` and verify RTL/LTR switch, Latin digits, Cairo offline".

### PHASE 1 — Calculation core (`domain/`)
Implement S1: `money.rs`, `quantity.rs`, `tax.rs`, `cart.rs` (+ `stamp_duty` function), `scale_barcode.rs` (S6), all pure, no new deps.
Tests first: every reference value in S1, plus property-style loops (even without proptest): sum of allocated discounts == discount,
total == sum of lines, tax never exceeds line total, no panics near `i64::MAX`, negative rounding half-away, 0% / exempt, `tax_enabled=false`,
Algerian scenarios (carton vs piece, weighed 0.333 kg × 99.99 DA, partial credit).
Write `docs/review/phase1-cases.md`: a table of every money test case with input and expected output in human-readable DA, for the owner to verify.
**Then STOP (section 8-A).**

### PHASE 2 — Database layer
Dependencies: `rusqlite`(bundled, backup), `rusqlite_migration`, `serde`, `serde_json`, `uuid`, `thiserror`.
- `db::Db` (`Arc<Mutex<Connection>>`), `open(path)`, `open_in_memory()`; PRAGMAs: foreign_keys ON, WAL, synchronous NORMAL, busy_timeout 5000.
- Migrations embedded with `include_str!`, auto-applied; test that applied migrations are immutable by checksum test (hash of 0001 stored in a test constant).
- Migration `0002_*.sql`: `products.plu TEXT` + unique partial index, plus any missing indexes you find necessary (document each).
- Repos: `settings` (typed get/set with defaults), `counters::next(tx,name)` gap-free, id helper (UUID v7), clock abstraction (`Clock` trait so tests control time).
- App data path via Tauri `app_data_dir()/pos.db`; initialization in `lib.rs` `setup`.
- Tests (in-memory, real migrations): migrations apply; every append-only/immutable table rejects UPDATE/DELETE; stock trigger updates `stock_levels` (+/-);
  barcode unique, reusable after soft delete; FK enforced; counter 1,2,3 and unchanged after rollback; settings roundtrip.

### PHASE 3 — Users, authentication, first-run
- `argon2` hashing (password + optional 4-6 digit PIN), login by username/password or PIN quick-switch, in-memory `Session` in Tauri state,
  `require(perm)` helper, S2 matrix as a pure function with a full test table, manager override tokens, audit log writer, failed-login throttling (simple backoff).
- Commands: `login`, `login_pin`, `logout`, `current_user`, `create_user`, `update_user`, `deactivate_user`, `change_password`, `authorize_override`.
- **First-run wizard** (frontend + `complete_first_run` command, atomic): language → store info (name, address, phone, RC/NIF/NIS/AI optional) →
  tax mode (plain-language explanation of IFU vs real regime in all 3 languages; default "no TVA") → admin account → receipt width/printer choice (can skip) →
  seeds default tax rates (TVA 19%, 9%, Exempt 0%) and a default category. Protects against running twice.
- Frontend: login screen (keyboard-friendly, PIN pad), auth store (zustand), route guards by permission, app shell (sidebar/header, language switcher, user menu), 403 handling.
- Tests: permission matrix, lockout, first-run idempotency, password never logged or returned.

### PHASE 4 — Products
- Repos + commands + UI (permission-gated): categories (tree, 3 names), products (3 names, category, tax rate, weighed flag, track stock/expiry,
  regulated max price, min stock, PLU), units (base + extra units with factor, barcode, retail/wholesale price), tax rates admin, soft delete.
- Validation: at least one name; exactly one base unit; unique barcode/PLU; price >= 0; wholesale optional.
- Barcode generation helper (EAN-13 internal codes for unlabeled goods) with check digit tests.
- **Import** from CSV/XLSX (`csv`, `calamine`): choose file → preview first rows → map columns (name ar/fr/en, barcode, price, cost, category, tax, stock) →
  dry-run validation report (row errors) → commit in batched transactions; opening stock creates `opening` movements. Idempotency option: update by barcode.
  Perf test (`#[ignore]`, documented): 20k rows < 10 s on a normal machine.
- Debug-only seeding command/test fixture generating 20k realistic products (mixed ar/fr names) used by search perf tests.
- UI: products list (virtualized, search, filters), product form (tabs: info, units/prices, stock/expiry), shadcn components converted to logical classes (lint must pass).

### PHASE 5 — Inventory
- Stock ledger service: `adjust_stock`, `receive_stock` (used later by purchases), `loss`, inventory count session (count by scanning, difference → `inventory` movements),
  lots with expiry (FEFO ordering helper), `stock_levels` reads, low-stock list (`quantity <= min_stock`), expiring-soon list (configurable days).
- Never UPDATE a quantity directly; corrections are compensating rows. Permissions + audit for adjustments.
- UI: stock overview, adjustment dialog (reason required), count screen (scanner-friendly), alerts badge in the shell.
- Tests: ledger sums equal levels (also after random sequences), FEFO choice, negative stock policy, audit rows written.

### PHASE 6 — POS screen
- Full-screen POS layout: search box (instant per S7), results list, cart table (virtualized if needed), totals panel, customer chip, retail/wholesale toggle,
  shift status, held carts drawer, shortcuts per S10 + help overlay, touch mode (bigger targets, on-screen numpad for qty/price/payment).
- Cart state in a zustand store, but **all totals displayed come from a Rust `preview_cart` command (same domain code)** so UI and backend can never diverge;
  debounce/optimistic rendering allowed, final numbers always from backend.
- Quantity entry for weighed products (manual weight or scale barcode), unit switching (piece/carton), scale barcode scanning (S6), regulated-price warning, price override with manager PIN.
- Hold/recall (`held_carts` JSON), delete on recall.
- Without an open shift the POS asks to open one (opening cash).
- Tests: Vitest for scanner burst detector, normalization/search (incl. 20k perf), cart store reducers; Rust tests for `preview_cart`; component tests for keyboard flow with Testing Library
  (scan → line added → qty edit → pay shortcut opens dialog).

### PHASE 7 — Payment and receipt (MVP)
- Implement S5 `complete_sale` end-to-end with its tests. Payment dialog: cash (quick amounts, change), card (manual record), credit (needs customer; full UI for customers arrives in Phase 8 but a minimal
  customer picker/creator must exist now), mixed payments, validation errors mapped to translated messages.
- Receipt per S8: layout builder + canvas renderer + preview dialog + reprint from sales history (marked duplicate), ESC/POS encoder, transports (`Null`, `WindowsSpooler`, `Network`, `FileDump`), drawer pulse, `list_printers` command, test-print button, hardware settings screen (all toggles in S3).
- Sales history screen (search by receipt no/date, details, reprint).
- Tests: ESC/POS byte-exact tests, layout tests for ar/fr/en (Arabic receipt has no Arabic-Indic digits; tax block hidden when tax disabled, shown when enabled), complete_sale scenarios.
- HUMAN_TODO: real printer test steps for 58mm and 80mm, drawer, scanner.
**Then STOP (section 8-A).**

### PHASE 8 — Customers and credit (كريدي)
Customers CRUD, credit limit, `credit_ledger` service (sale/payment/return/adjustment), balance = SUM, partial repayment (cash/card, linked to open shift), customer statement (print + screen), overdue list,
block/warn on limit, repayment receipt. Tests: balance after sale+partial payments+return, limit enforcement, append-only.

### PHASE 9 — Shifts and cash drawer
Open/close shift, expected cash = opening + cash sales − cash refunds + cash repayments + cash in − cash out, counted cash and difference, cash in/out with reason (manager override), Z report (printable, S8 pipeline),
one open shift per user, prevent closing with held carts warning. Tests for the expected-cash formula with all movement types.

### PHASE 10 — Purchases and suppliers
Suppliers CRUD, purchase entry (scan/search products, unit & cost, lots/expiry), receiving creates `purchase` stock movements and updates product cost (`weighted average` — implement as pure domain function with tests),
supplier ledger (purchase/payment/return), supplier payments, supplier statement. `purchase_no` via counters.

### PHASE 11 — Returns
Full/partial return against a sale (cannot exceed sold minus already returned), per-line restock vs damaged (`loss`), refund methods (cash → shift cash, customer credit → `credit_ledger` kind `return`, credit note),
price taken from the original sale snapshot (incl. tax split), `return_no` sequence, receipt for return, manager permission/override, audit. Tests: return after price change, double return blocked, tax recompute, credit customer return.

### PHASE 12 — Reports
SQL-backed commands + UI (recharts) + CSV export (+ print where meaningful): daily/monthly sales, by cashier, by payment method, by category, top products, profit (revenue − tax − cost snapshot), TVA summary (only if enabled),
stock valuation, low stock, expiring soon, credit receivables, supplier payables, cash movements, audit log viewer. Date range filter with local time zone handling (timestamps are UTC ms; day boundaries computed in local time).
Tests with fixed fixtures verifying totals against hand-computed values.

### PHASE 13 — Legal review prep (no code that asserts compliance)
Create `docs/legal-checklist.md`: precise questions for an Algerian accountant/tax office (certified billing software requirements, TVA display, droit de timbre rules and thresholds, IFU vs real regime receipt content,
receipt vs facture requirements, data retention, e-invoicing, mandatory mentions RC/NIF/NIS/AI, subsidized product price rules). Verify the product enforces the 3 architectural guarantees (gap-free numbering, immutable sales, append-only audit) with a dedicated test suite `tests/integrity.rs`.
Optionally prepare an A4 "Facture" template as a backlog item only.

### PHASE 14 — Production
1. **Backups:** automatic backup using SQLite backup API on shift close/app exit and daily, to configured folder, keep last N, integrity check (`PRAGMA integrity_check`) on the copy, manual backup/restore UI (restore = safety copy first, restart app). Tests.
2. **Licensing** per S9 incl. `tools/licensegen`, trial banner, activation screen (shows machine id, imports license file), read-only mode enforcement tested on every write command via a central guard.
3. **Updater:** `tauri-plugin-updater` configured with placeholder endpoint/pubkey; document key generation in HUMAN_TODO.
4. **Hardening:** tighten CSP, minimal Tauri capabilities per window, single-instance plugin, panic hook logging to app-data `logs/` (rotating), crash-safe DB shutdown, no devtools in release.
5. **Performance:** startup time, catalog load for 20k products, memory; document measurements; HUMAN_TODO for low-end machine test (Windows 10, 4 GB RAM).
6. **Release workflow** `.github/workflows/release.yml` (on tag `v*`/manual): build NSIS installer on `windows-latest`, upload artifact (signing steps documented, not required).
7. **Docs:** `README.md` (dev setup, commands), `docs/USER_GUIDE.md` (short, ar/fr/en sections for the shop owner), `docs/ARCHITECTURE.md`, final `docs/HUMAN_TODO.md` consolidated.

---

## 6. Data and UI conventions recap (apply in every phase)
- No user-facing hard-coded strings; keys in ar, fr, en with parity test. Arabic text must be natural Algerian-store-friendly Modern Standard Arabic.
- Tailwind logical utilities only; user data inside `<bdi>`; Latin digits only.
- Every list that can exceed ~200 rows is virtualized or paginated.
- Every destructive action is soft delete or compensating entry; confirm dialogs for sensitive actions.
- Every command: thin, permission-checked, license-write-guarded, errors via `AppError` codes.
- Every multi-step write: ONE transaction.
- Loading/empty/error states for every screen; no blocking the UI thread with hardware or heavy queries (use `spawn_blocking`).

## 7. Definition of Done (whole project)
All phases checked in PROGRESS.md; all gates green on CI; `pnpm tauri build` produces the NSIS installer (or the failure is documented with cause);
HUMAN_TODO lists every manual verification; no TODO/FIXME left without a backlog entry; no float used for money/quantity anywhere (grep check in a test or script).

## 8. Mandatory stops
**8-A (human review gates):**
- After Phase 1: print a summary pointing to `docs/review/phase1-cases.md`; ask the owner to confirm the money cases are correct before building on them.
- After Phase 7: summarize the MVP state, what was verified automatically vs what needs a human on real hardware; wait for the owner's go-ahead before Phase 8.
(Remove this subsection to run continuously.)

## 9. Stop conditions (ask the user only for these)
- A dependency outside the whitelist is truly required.
- A requirement in this file is contradictory or impossible, and no conservative default exists.
- A test fails for a reason that suggests the spec (not the code) is wrong, especially in money/tax/stock rules.
- Anything requiring secrets, signing keys, real hardware, or legal/accounting judgment (log in HUMAN_TODO instead of stopping when work can continue).

## 10. Start now
1. Read `AGENTS.md`, `docs/PROGRESS.md` (create it if absent), and `git status`.
2. Execute Phase 0, then continue phase by phase per sections 2 and 8.
3. At the end of each session, output: completed tasks, decisions taken, open items in HUMAN_TODO, and the exact next task.
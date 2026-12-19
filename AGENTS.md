# AGENTS.md — POS for Algerian supermarkets

Permanent rules for every agent session. `MASTERPROMPT.md` holds the build plan.
If the two conflict, this file wins, except for the dependency whitelist in
MASTERPROMPT section 3, which is pre-approved by the product owner.

## Product
Commercial, single-store, offline-first desktop POS for grocery stores in Algeria.
Languages: Arabic (default, RTL), French, English. Currency: DZD.
Target OS: Windows 10/11 x64 only.
Stack: Tauri 2 + Rust + SQLite (rusqlite);
React + TypeScript (strict) + Vite + Tailwind v4 + shadcn/ui; i18next.
Font: Cairo (bundled locally).

## Session workflow
1. At session start read: this file, `MASTERPROMPT.md`, `docs/PROGRESS.md`,
   `git log --oneline -20`. Resume at the first unfinished task. Never redo finished work.
2. Work on ONE phase/spec at a time (`docs/specs/NNN-*.md`). Do not expand scope;
   put new ideas in `docs/backlog.md`.
3. Read the spec and the relevant existing code before writing code.
4. Write tests FIRST for anything involving money, tax, stock, credit,
   receipt numbering, permissions, or licensing.
5. Before every commit ALL of these must pass:
   - `pnpm lint && pnpm typecheck && pnpm test`
   - `cd src-tauri && cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test`
6. Never weaken a test, lint rule, or CI gate to make it pass.
   No `#[allow]`, `eslint-disable`, `@ts-ignore`, or `unwrap()/expect()` in
   non-test code without a one-line justification comment.
7. Dependencies: only those on the MASTERPROMPT whitelist. Anything else:
   ask the user first (name, reason, alternatives).
8. NEVER edit an applied migration. Add a new numbered one (`0002_*.sql`, ...).
   Exception: `0001_init.sql` may be fixed until the Phase 2 commit; it is frozen after.
9. Never commit secrets, `*.key`, `*.db`, or the license private key. Never `git push`.
10. Small commits, conventional format: `feat(pos): ...`, `fix(stock): ...`, `test(tax): ...`.
11. Update `docs/PROGRESS.md` after each task. Log anything you cannot verify
    (GUI, printers, scanners, legal questions) in `docs/HUMAN_TODO.md`.
12. You cannot see the GUI or real hardware. Never claim UI or printing "works"
    unless an automated test or a build proves it.

## Money and numbers (critical)
- Money = `i64` in CENTIMES (1 DA = 100). Use the `Money` newtype.
  NEVER `f32`/`f64` for money or quantity, in Rust or TypeScript.
- Quantity = `i64` in thousandths (`quantity_milli`): 1.500 kg = 1500; 1 piece = 1000.
- Tax rate = basis points (19% = 1900).
- Prices are TAX-INCLUSIVE (TTC): `tax = round_half_away(total * rate / (10000 + rate))`.
- Rounding: half away from zero, at line level only. Totals are sums of rounded lines.
- Use `i128` intermediates and checked arithmetic in domain code. Never panic on overflow.
- Display: Latin digits (0-9) in ALL languages, never Arabic-Indic digits.
  All formatting goes through `formatMoney()` in `src/lib/format.ts`. No ad-hoc formatting.
- The frontend NEVER computes final totals. Totals shown and stored come from the
  Rust domain code. The backend ignores any totals or prices sent by the client
  (except an approved price override) and recomputes from the database.

## Architecture
- `domain/` is pure Rust: no DB, no Tauri, no IO. Fully unit-tested.
- `commands/` are thin: validate -> check permission and license -> call domain/db -> map errors.
  No business logic in commands.
- All DB access goes through `db/` repositories. Every multi-step write runs in ONE transaction.
- Sync SQLite behind `Arc<Mutex<Connection>>`. Run heavy work and hardware IO via
  `spawn_blocking`; never block the UI thread.
- Errors: `thiserror` enum `AppError` with stable codes (e.g. `STOCK_INSUFFICIENT`) serialized
  as `{code, params}`. The frontend translates `errors.<CODE>` in all 3 locales.
  Never return raw English or SQL messages to the UI (log them instead).
- Types shared with TypeScript are generated with `ts-rs` into `src/bindings/`.
  Never hand-edit generated files.
- IDs: UUID v7 as TEXT. Timestamps: INTEGER unix milliseconds UTC.
  Convert to local time only at display and report-boundary level.
- Platform-specific code (print spooler) lives behind `#[cfg(windows)]` with a stub
  fallback, so the crate still compiles elsewhere.

## Data integrity rules
- APPEND-ONLY (DB triggers block UPDATE/DELETE): `stock_movements`, `credit_ledger`,
  `supplier_ledger`, `cash_movements`, `audit_log`.
  IMMUTABLE: `sales`, `sale_items`, `payments`, `sale_returns`, `sale_return_items`,
  `purchases`, `purchase_items`.
  Corrections are always a new compensating row (return, adjustment), never an edit.
- Receipt, return, and purchase numbers are sequential with NO gaps, allocated from
  `counters` inside the same transaction as the document. A rollback must not consume a number.
- `stock_levels` is a cache maintained by trigger. Never write to it directly.
- Soft delete (`deleted_at`) for products, units, customers, suppliers, users, categories.
  When a product is soft-deleted, soft-delete its units too (frees the barcodes).
- Snapshot name, price, tax rate, and unit cost onto `sale_items` at sale time.
- Sensitive actions (void, discount above limit, price override, stock adjustment,
  cash in/out, drawer open without sale, returns) require permission, or a manager
  override token, AND write `audit_log` (who, action, entity, details JSON, approver).
- Without a valid license or trial, the app is READ-ONLY. All write commands return
  `READ_ONLY_MODE` through one central guard. Never lock customer data away.

## Frontend rules
- NO hard-coded user-facing strings. Use `t('key')` and add the key to ar, fr, AND en.
  A test enforces identical key sets in all three locale files.
- RTL/LTR: use Tailwind logical utilities only (`ms-*`, `me-*`, `ps-*`, `pe-*`, `start-*`,
  `end-*`, `text-start`, `text-end`, `border-s`, `border-e`, `rounded-s/e`).
  NEVER `ml-*`, `mr-*`, `pl-*`, `pr-*`, `left-*`, `right-*`, `text-left`, `text-right`.
  `scripts/check-rtl.mjs` enforces this in `pnpm lint`.
- Set `<html lang dir>` from the current language (`ar` -> `rtl`).
- Cairo is bundled via `@fontsource-variable/cairo`. No CDN, no Google Fonts. Must work offline.
- Wrap user data (product names, customer names) in `<bdi>` to avoid bidi glitches.
- The POS screen must be fully keyboard-operable (F-keys, Enter, Esc) and have a touch
  mode toggle (bigger targets, on-screen numpad). Search must feel instant (<50 ms on 20k products).
- Barcode scanner = keyboard wedge: detect fast key bursts ending in Enter.
  Do not steal input from other focused text fields.
- Every screen has loading, empty, and error states.
  Lists over ~200 rows are virtualized or paginated.
- Keep files small (<400 lines). Prefer feature folders: `src/features/<name>/`.

## Hardware (all optional, toggled in settings)
- Every device sits behind a trait with a `Null` implementation.
- Receipts are rendered as a bitmap in the frontend (so Cairo and Arabic are always correct),
  then sent raw as ESC/POS raster. Never rely on printer code pages for Arabic.
- A hardware failure must never lose or roll back a completed sale. Printing happens
  after commit and reports its status separately.
- The receipt is a "Ticket de caisse / وصل صندوق". Never label it an official invoice
  or claim certified-software status.

## Testing
- `domain/`: unit tests plus loop-based property checks (`proptest` allowed, it is whitelisted).
- `db/`: tests against in-memory SQLite with the real migrations.
- Include Algerian scenarios: 19% / 9% / exempt, weighed items, carton vs piece,
  partial credit payment, return after price change.
- Frontend: Vitest for pure logic (format, search normalization, scanner burst detection,
  cart store); Testing Library for keyboard flows.

## Out of scope until told otherwise
Multi-branch sync, e-commerce, mobile app, customer display, serial scales,
Windows 7/8, macOS/Linux builds.
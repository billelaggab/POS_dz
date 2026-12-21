# POS System for Algerian Supermarkets

> A commercial, single-store, offline-first desktop POS (Point of Sale) system designed for grocery stores in Algeria.

## 📋 Overview

- **Languages**: Arabic (RTL), French, English
- **Currency**: DZD (Algerian Dinar)
- **Target OS**: Windows 10/11 x64
- **License**: Commercial (trial mode available)

## 🛠 Technology Stack

| Layer | Technology | Reason |
|-------|------------|--------|
| **Frontend** | React 19 + TypeScript (strict) + Vite | Modern, type-safe, fast HMR |
| **Styling** | Tailwind v4 + shadcn/ui | Consistent design, logical utilities for RTL |
| **i18n** | i18next | Mature i18n library, RTL support |
| **Backend** | Rust | Performance, memory safety, no GC pauses |
| **Database** | SQLite (rusqlite) | Offline-first, embedded, ACID |
| **Desktop** | Tauri 2 | Smaller bundle than Electron, native Rust backend |
| **Font** | Cairo Variable | Arabic support, offline bundled |

## ✨ Features

- ✅ Multi-language support (Arabic RTL / French / English)
- ✅ RTL/LTR layout support using Tailwind logical utilities
- ✅ Money formatting in centimes (1 DA = 100 centimes)
- ✅ Tax calculation (19%, 9%, exempt) with proper rounding
- ✅ Receipt generation (ESC/POS raster format)
- ✅ License management (trial & full version)
- ✅ Hardware support (receipt printers, cash drawers, scales) - optional
- ✅ Keyboard-operable interface (F-keys, Enter, Esc)
- ✅ Touch mode toggle with on-screen numpad
- ✅ Barcode scanner detection (keyboard wedge)
- ✅ Virtualized lists for large product catalogs
- ✅ Full audit logging for sensitive actions
- ✅ User authentication with argon2id password hashing
- ✅ Role-based access control (cashier, manager, admin)
- ✅ Failed login throttling with exponential backoff

## 📦 Installation

### Prerequisites
- Windows 10/11 x64
- Rust 1.85+ (for Tauri backend)
- Node.js 18+ + pnpm 12.30.1 (for frontend)

### Quick Start

```bash
# 1. Install dependencies
pnpm install

# 2. Start development server
pnpm dev

# 3. Or run Tauri dev
pnpm tauri dev
```

### Build for Production

```bash
# Build frontend
pnpm build

# Build Tauri app (Windows)
pnpm tauri build
```

## 🏗 Project Structure

```
pos-dz/
├── src/                          # Frontend React source
│   ├── components/             # UI components (shadcn/ui)
│   ├── features/               # Feature-based modules
│   ├── lib/                    # Utilities (formatMoney, parseMoney)
│   ├── locales/                # i18n files (ar, fr, en)
│   └── App.tsx                 # Main application component
├── src-tauri/                    # Rust backend
│   ├── Cargo.toml              # Dependencies
│   ├── build.rs                # Build configuration
│   ├── tauri.conf.json         # Tauri configuration
│   ├── src/
│   │   ├── lib.rs              # Main library entry point
│   │   ├── main.rs             # Application entry point
│   │   ├── domain/             # Pure business logic (rust)
│   │   │   ├── money.rs        # Money type (i64 centimes)
│   │   │   ├── quantity.rs     # Quantity type (thousandths)
│   │   │   ├── tax.rs          # Tax calculation
│   │   │   ├── cart.rs         # Shopping cart logic
│   │   │   ├── user.rs         # User authentication
│   │   │   └── permission.rs   # Role-based permissions
│   │   ├── commands/           # Tauri commands (async API)
│   │   ├── db/                 # Database layer
│   │   ├── session.rs          # Session management
│   │   ├── hardware.rs         # Null implementations for optional hardware
│   │   ├── license.rs          # License validation
│   │   └── printing.rs         # Receipt rendering
│   ├── migrations/             # Database migrations
│   │   ├── 0001_init.sql      # Schema with append-only triggers
│   │   └── 0002_add_plu.sql   # Product PLU column
│   └── gen/                    # Generated TypeScript bindings
├── docs/                         # Documentation
│   ├── PROGRESS.md             # Phase tracking
│   ├── specs/                    # Specification documents
│   └── backlog.md              # Future considerations
├── tests/                      # Frontend tests (Vitest)
├── icons/                       # App icons
│   └── icon.ico                # Windows icon (required)
└── package.json                # Frontend dependencies
```

## 📐 Architecture

### Domain-Driven Design (DDD)

The Rust backend follows clean architecture principles:

- **`domain/`** - Pure business logic, no DB, no Tauri, no IO
- **`db/`** - Database access through repositories with transactions
- **`commands/`** - Thin Tauri command handlers with permission checks
- **`session.rs`** - In-memory session management
- **`hardware.rs`** - Null implementations for optional hardware

### Data Integrity Rules

- **Append-only tables**: `stock_movements`, `credit_ledger`, `audit_log` (triggers block UPDATE/DELETE)
- **Immutable tables**: `sales`, `payments`, `purchases` (no edits, only compensating entries)
- **Sequential numbering**: Receipts/purchases numbered from `counters` table in same transaction
- **Soft delete**: Products, users, customers use `deleted_at` timestamp

### Money Handling

All monetary values are stored as `i64` in **centimes** (1 DA = 100 centimes):

```rust
// Money type with checked arithmetic
pub struct Money(pub i64);  // centimes

// Quantity type for weighed items (1.500 kg = 1500)
pub struct Quantity(pub i64);  // thousandths

// Tax rate in basis points (19% = 1900)
pub type TaxRate = i32;
```

- **Pricing**: TTC (Tax-Inclusive) - tax calculated at line level
- **Rounding**: Half away from zero
- **Display**: Latin digits (0-9) in all languages

## 🧪 Running Tests

```bash
# Run all Rust tests
cd src-tauri && cargo test

# Run frontend tests
pnpm test

# Run typecheck
pnpm typecheck

# Run linter (includes RTL check)
pnpm lint

# Full CI check
pnpm lint && pnpm typecheck && pnpm test
```

### Rust Test Coverage

- **Money**: Arithmetic, checked math, overflow handling
- **Tax**: 19%, 9%, exempt rates; inclusive/exclusive calculations
- **Stamp Duty**: Algerian receipt stamp duty calculation
- **Quantity**: Scale/barcode parsing for weighed items
- **Cart**: Line item calculations, discount allocation
- **Authentication**: Password hashing, PIN validation, failed login throttling
- **Permissions**: Role-based access control matrix
- **Database**: Append-only constraints, gap-free counters, migrations

## 📜 Database Schema

### Key Tables

```sql
-- Users with role-based access
CREATE TABLE users (
    id TEXT PRIMARY KEY,           -- UUID v7
    username TEXT UNIQUE NOT NULL,
    password_hash TEXT NOT NULL,    -- argon2id
    pin_hash TEXT,                  -- nullable 4-6 digit PIN
    role TEXT NOT NULL,             -- cashier|manager|admin
    display_name TEXT,
    language TEXT,                  -- ar/fr/en
    is_active INTEGER DEFAULT 1,
    created_at INTEGER NOT NULL,    -- unix ms UTC
    deleted_at INTEGER              -- soft delete
);

-- Sales with immutable items
CREATE TABLE sales (
    id TEXT PRIMARY KEY,
    number INTEGER NOT NULL UNIQUE, -- sequential from counters
    total INTEGER NOT NULL,         -- in centimes
    tax_total INTEGER NOT NULL,
    ...
);

-- Append-only audit log
CREATE TABLE audit_log (
    id TEXT PRIMARY KEY,
    action TEXT NOT NULL,           -- void, discount, adjustment
    user_id TEXT NOT NULL,
    entity_type TEXT,
    entity_id TEXT,
    details TEXT,                   -- JSON
    created_at INTEGER NOT NULL
);
```

## 🔌 Tauri Commands API

### Authentication

| Command | Description | Permissions |
|---------|-------------|-------------|
| `login(username, password)` | Full authentication | - |
| `login_pin(pin)` | Quick PIN login | cashier+ |
| `logout()` | Clear session | - |
| `current_user()` | Get authenticated user | - |
| `authorize_override(pin)` | Get one-shot manager token | - |

### Sale Operations

| Command | Description | Permissions |
|---------|-------------|-------------|
| `start_sale()` | Begin new sale | cashier+ |
| `add_item(product_id, quantity)` | Add product to sale | cashier+ |
| `complete_sale()` | Finalize sale | cashier+ |
| `void_sale(sale_id)` | Void completed sale | manager+ |
| `add_cash_payment(amount)` | Record cash payment | cashier+ |

### User Management

| Command | Description | Permissions |
|---------|-------------|-------------|
| `create_user(data)` | Create new user | admin only |
| `update_user(id, data)` | Update user | admin only |
| `deactivate_user(id)` | Soft delete user | admin only |

## 🖥 Hardware Support

All hardware components have `Null` implementations that gracefully fail:

- **Receipt Printer**: ESC/POS raster format (Arabic rendered as bitmap)
- **Cash Drawer**: Open via printer pulse or direct pin
- **Scale**: Serial/Bluetooth barcode scanner with weight detection

Hardware is optional and configured in settings. Failures do not affect core operations.

## 📖 Documentation

- **[AGENTS.md](AGENTS.md)** - Permanent rules for AI agents working on this project
- **[MASTERPROMPT.md](MASTERPROMPT.md)** - Build planning and dependency whitelist
- **[docs/PROGRESS.md](docs/PROGRESS.md)** - Current phase and completion status
- **[docs/specs/](docs/specs/)** - Technical specifications for each phase

## 📞 Contact

For support or questions regarding the Algerian POS system, please refer to the project documentation or contact the development team.

---

**Last updated**: 2026-12-21 — Phase 2 complete. 69 Rust unit tests pass, 17 frontend tests pass.
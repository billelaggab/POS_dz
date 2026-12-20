# POS System for Algerian Supermarkets

![POS Dashboard](src-tauri/icons/icon.png)

A commercial, single-store, offline-first desktop POS (Point of Sale) system designed for grocery stores in Algeria.

## 📋 Overview

- **Languages**: Arabic (RTL), French, English
- **Currency**: DZD (Algerian Dinar)
- **Target OS**: Windows 10/11 x64
- **Architecture**: Offline-first with SQLite database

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

## 🏗 Project Structure

```
pos-dz/
├── src/                  # Frontend React source
│   ├── components/       # UI components (shadcn/ui)
│   ├── lib/              # Utilities (formatMoney, parseMoney)
│   ├── locales/          # i18n files (ar, fr, en)
│   └── App.tsx           # Main application component
├── src-tauri/            # Rust backend
│   ├── Cargo.toml        # Dependencies
│   ├── src/lib.rs        # Main library entry point
│   ├── src/main.rs       # Application entry point
│   └── src/domain/       # Pure business logic
├── docs/                 # Documentation
│   ├── PROGRESS.md       # Phase tracking
│   ├── HUMAN_TODO.md     # Items requiring verification
│   └── backlog.md        # Future considerations
└── package.json          # Frontend dependencies
```

## 🧪 Running Tests

```bash
# Run all tests
pnpm test

# Run frontend tests only
vitest run

# Run typecheck
pnpm typecheck

# Run linter (includes RTL check)
pnpm lint
```

## 📜 License

This project is commercial software for Algerian supermarkets.

- **Trial mode**: App is READ-ONLY without valid license
- **Full license**: Unlocks all write capabilities
- License validation via Rust domain code

## 🤝 Contributing

1. Follow the [AGENTS.md](AGENTS.md) permanent rules
2. Write tests first for any money, tax, stock, or licensing changes
3. Never weaken test/lint/ CI gates to make tests pass
4. Small commits with conventional format: `feat(pos): ...`, `fix(stock): ...`
5. Update `docs/PROGRESS.md` after each task

## 📞 Contact

For support or questions regarding the Algerian POS system, please refer to the project documentation or contact the development team.

---

**Last updated**: 2026-12-20 — Phase 0 complete, fixed i18n and formatMoney issues
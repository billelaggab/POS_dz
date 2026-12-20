# ADR-0001: Technology Stack

## Status
Accepted (Product Owner approved)

## Context
Build a commercial, single-store, offline-first desktop POS for Algerian grocery stores.

## Decision
| Layer | Technology | Reason |
|-------|------------|--------|
| Frontend | React 19 + TypeScript (strict) + Vite | Modern, type-safe, fast HMR |
| Styling | Tailwind v4 + shadcn/ui | Consistent design system, logical utilities for RTL |
| i18n | i18next | Mature i18n library, RTL support |
| Backend | Rust | Performance, memory safety, no GC pauses |
| Database | SQLite (rusqlite) | Offline-first, embedded, ACID |
| Desktop | Tauri 2 | Smaller bundle than Electron, native Rust backend |
| Font | Cairo Variable | Arabic support, offline bundled |

## Dates
- 2026-12-20: Initial decision
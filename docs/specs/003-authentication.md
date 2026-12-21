# Phase 3: Users, Authentication, First-Run

## Scope

Implement user management, authentication system, and first-run wizard for the POS system.

## Types & Structures

### User Entity (stored in `users` table)
- `id`: TEXT (UUID v7)
- `username`: TEXT UNIQUE NOT NULL
- `password_hash`: TEXT NOT NULL (argon2 hashed)
- `role`: TEXT NOT NULL (cashier|manager|admin)
- `display_name_ar/fr/en`: TEXT
- `created_at`, `updated_at`: INTEGER (unix ms UTC)
- `deleted_at`: INTEGER NULL

### Session (in-memory in Tauri state)
- `user_id`, `username`, `role`
- `authenticated_at`: timestamp
- `override_token`: optional one-shot token for manager override

### Override Token
- Single-use, expires in 60 seconds
- Used for sensitive actions (void, discount above limit, etc.)
- Scoped to one action

## Rules

1. **Password hashing**: argon2id with reasonable parameters (time_cost=3, memory_cost=65536, parallelism=4)
2. **Login**: username + password OR 4-6 digit PIN (for quick manager switch)
3. **Failed login throttling**: Simple exponential backoff (1s → 2s → 4s → max 30s)
4. **Manager override**: `authorize_override(pin)` generates one-shot token
5. **Audit logging**: All sensitive actions write to `audit_log` table

## Required Tests

- Password hashing/verification
- Permission matrix tests (all roles × all permissions)
- Failed login throttling
- Override token expiration and single-use
- First-run idempotency (cannot run twice)
- User CRUD operations

## Commands to Implement

1. `login(username, password)` - Full authentication
2. `login_pin(pin)` - Quick PIN login for manager override
3. `logout()` - Clear session
4. `current_user()` - Get authenticated user info
5. `create_user()` - Admin only
6. `update_user()` - Admin only
7. `deactivate_user()` - Admin only
8. `change_password()` - Self or admin
9. `authorize_override(pin)` - Get manager override token

## Stop Condition

**STOP after Phase 7** - Wait for owner review of MVP with real hardware.

---

## Current State

- ✅ Permission system exists in `domain/permission.rs` with Role/Permission enums
- ⏳ Login commands are placeholder stubs
- ⏳ No users table in migration 0001/0002
- ⏳ No password hashing
- ⏳ No session management
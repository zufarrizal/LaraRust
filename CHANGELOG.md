# Changelog

All notable updates to **The Aurelia Grand Hotel — Laravel Rust HMS** are recorded here.

## [0.2.0] - 2026-12-06
### Added
- **Database Schema & Seeders**: Authored 7 forward-only hospitality migrations (`users` role/phone, `guests`, `room_types`, `rooms`, `rate_plans`, `service_items`, `reservations`, `reservation_status_logs`, `folio_items`, `payments`, `housekeeping_tasks`, `night_audits`) and realistic seed data in `database/seeders/hotel.rs`.
- **Core Hospitality Engine (`src/actions/`)**: Implemented exact `Decimal` pricing & availability search, transactional reservation creation & check-in/move/check-out state machine, folio balance gate, housekeeping auto-dispatch, and night audit KPIs.
- **RBAC & Handlers**: Implemented backend-enforced role middleware (`require_staff`, `require_front_desk`, `require_admin`), model policies, invite-only staff provisioning, guest self-service scoping, and front desk / admin endpoints.
- **Official `shadcn/ui` Frontend**: Installed official `dashboard-01` block and Radix primitives; built Public Booking Portal, Guest My Bookings & Folio Receipt, Executive Dashboard, Reservations & Folio Ledger, Live Room Rack, Rooms & Rate Plans Config, Guests Directory, Housekeeping Operations, Night Audit, and Staff Access pages with modals, toasts, and dark/light mode.
- **Automated Verification**: Added `tests/hospitality_engine.rs` and `tests/rbac_and_routes.rs` covering domain invariants, cross-tenant isolation, and HTTP front desk workflows.

## [0.1.0] - 2026-12-06
### Added
- Created master architecture & feature plan in `PLAN.md`.
- Scaffolded official `laravel-rust` v0.2.0 full-stack application (`aurelia-hms`) with React 19, TypeScript, Tailwind CSS v4, Inertia.js v3, and Vite Plus.
- Configured SQLite WAL-mode persistence (`database-sqlite`).
- Initialized `PROJECT_MAP.md` and `CHANGELOG.md`.

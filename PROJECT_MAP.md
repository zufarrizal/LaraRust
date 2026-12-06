# Project Map — The Aurelia Grand Hotel (Laravel Rust HMS)

## Architecture Overview
- **Runtime & Framework**: Official **Laravel Rust** (`laravel-rust` v0.2.0, Axum + Tokio + SQLx + Inertia.js v3)
- **Frontend**: React 19 + TypeScript + Tailwind CSS v4 + Official `shadcn/ui` Registry Components (`dashboard-01` block + Radix UI primitives + `@tanstack/react-table` v9 + `recharts` + `sonner`) bundled via Vite Plus
- **Database**: SQLite WAL mode (`storage/app/database.sqlite`) via `database-sqlite` Cargo feature; tests run against isolated in-memory SQLite (`sqlite::memory:`)

## Backend Directory Structure
- `src/app.rs` — `Application::configure()`, migrations, session auth guard, web/api/channel routing, and Inertia middleware
- `src/lib.rs` — Crate root (`app`) exposing `actions`, `config`, `events`, `http`, `listeners`, `models`, `routes`, `seeders`, `testing`
- `src/config/database.rs` — Default SQLite connection configuration
- `src/models/` — Models, enums, `#[policy]` authorization structs, and `#[factory]` builders:
  - `user.rs` (`User`, `UserRole`, `UserPolicy`, `UserFactory`)
  - `guest.rs` (`Guest`, `IdType`, `VipTier`, `GuestPolicy`, `GuestFactory`)
  - `room_type.rs` (`RoomType`, `RoomTypePolicy`, `RoomTypeFactory`)
  - `room.rs` (`Room`, `RoomStatus`, `RoomPolicy`, `RoomFactory`)
  - `rate_plan.rs` (`RatePlan`, `RateRuleType`, `AdjustmentType`, `RatePlanPolicy`, `RatePlanFactory`)
  - `service_item.rs` (`ServiceItem`, `ServiceCategory`, `ServiceItemPolicy`, `ServiceItemFactory`)
  - `reservation.rs` (`Reservation`, `ReservationStatusLog`, `ReservationSource`, `ReservationStatus`, `ReservationPolicy`, `ReservationFactory`)
  - `folio_item.rs` (`FolioItem`, `FolioItemType`, `FolioItemPolicy`, `FolioItemFactory`)
  - `payment.rs` (`Payment`, `PaymentType`, `PaymentMethod`, `PaymentPolicy`, `PaymentFactory`)
  - `housekeeping_task.rs` (`HousekeepingTask`, `HousekeepingTaskType`, `TaskPriority`, `HousekeepingStatus`, `HousekeepingTaskPolicy`, `HousekeepingTaskFactory`)
  - `night_audit.rs` (`NightAudit`, `NightAuditPolicy`)
- `src/actions/` — Core hospitality domain engine:
  - `pricing.rs` — Live availability calculation, weekend/seasonal/promo rate breakdown, service charge (10%) & VAT (11%)
  - `reservations.rs` — Transactional booking creation, check-in, room move, balance-gated check-out with housekeeping auto-dispatch, cancel/no-show
  - `folios.rs` — Real-time folio ledger summary, service catalog & custom charges, audited voiding, payment & refund receipts
  - `housekeeping.rs` — Task transitions synced atomically to `RoomStatus`
  - `analytics.rs` — Live KPIs (`Occupancy %`, `ADR`, `RevPAR`), night audit trend series, and daily close
- `src/http/middleware/` — `HandleInertiaRequests` (shared `auth.user`, `encrypt_history`), `require_staff`, `require_front_desk`, `require_admin`
- `src/http/handlers/` — Resource-oriented handlers (`auth.rs`, `portal.rs`, `guest_bookings.rs`, and `admin/*`)
- `src/routes/web.rs` — Route definitions with RBAC middleware groups
- `database/migrations/` — 10 forward-only migrations (framework + 7 hospitality schema files)
- `database/seeders/hotel.rs` — Realistic seed data (4 room types, 24 rooms, 3 rate plans, 6 service items, staff/guest accounts, active/past/upcoming stays, folios, housekeeping tasks, 7-day night audits)

## Frontend Directory Structure (`resources/js/`)
- `app.tsx` — Inertia v3 entry with `ThemeProvider` (`next-themes`) + `TooltipProvider` + `Toaster`
- `types/hotel.ts` — Shared TypeScript interfaces & badge/currency formatters
- `layouts/PublicLayout.tsx` & `layouts/AdminLayout.tsx` — Public guest portal & official `dashboard-01` staff shell
- `components/` — Official `shadcn/ui` primitives (`ui/*`), `app-sidebar.tsx`, `site-header.tsx`, `section-cards.tsx`, `chart-area-interactive.tsx`, `data-table.tsx`, `nav-main.tsx`, `nav-secondary.tsx`, `nav-user.tsx`, `flash-toaster.tsx`
- `pages/Auth/` — `Login.tsx`, `Register.tsx`
- `pages/Portal/` — `Home.tsx`, `BookingConfirmation.tsx`, `MyBookings.tsx`, `MyBookingShow.tsx`
- `pages/Admin/` — `Dashboard.tsx`, `Reservations/Index.tsx`, `Reservations/Show.tsx`, `RoomRack/Index.tsx`, `Rooms/Index.tsx`, `Guests/Index.tsx`, `Housekeeping/Index.tsx`, `NightAudit/Index.tsx`, `Staff/Index.tsx`

## Tests (`tests/`)
- `tests/api.rs` — API version endpoint
- `tests/welcome.rs` — Public guest portal Inertia render
- `tests/hospitality_engine.rs` — Dynamic pricing, overbooking prevention, folio balance gate, housekeeping auto-dispatch, night audit
- `tests/rbac_and_routes.rs` — Cross-tenant isolation, invite-only staff registration, role boundaries (`guest`, `housekeeping`, `receptionist`, `admin`), full HTTP front desk workflow

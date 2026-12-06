# Full-Stack Laravel Rust Hotel Management System — Master Plan

## 1. System Vision & Architecture

This project is a full-stack **Hotel Management System (HMS)** built natively with **Laravel Rust** (`laravel new --rust`)—Laravel's official, batteries-included Rust web framework built on **Axum**, **Tokio**, typed database models/migrations, built-in authentication, queues, durable workflows, and native **Inertia.js** integration.

No PHP runtime is used; the entire backend compiles to a single high-performance Rust binary serving the React + TypeScript + Tailwind CSS frontend via Inertia.js.

### Architectural Stack

| Layer | Technology | Responsibilities |
| :--- | :--- | :--- |
| **Full-Stack Backend** | **Laravel Rust** (`laravel`, Axum, Tokio) | Routing, middleware, session authentication, backend-enforced RBAC, typed ORM models, schema migrations, validation, availability/rate/folio business logic, background jobs, and Inertia responses |
| **Frontend UI** | React + TypeScript + Tailwind CSS + Official `shadcn/ui` CLI blocks (via Vite & Inertia.js) | Official dashboard/sidebar layout, full-featured data tables (search, filter, sort, pagination, column visibility), modals for all CRUD & confirmations, toast notifications (`sonner`), dark/light mode |
| **Database** | SQLite (`database-sqlite` feature, zero-daemon) or PostgreSQL (`database-postgres`) | Relational persistence managed via Laravel Rust migrations & seeders, with transactional locking for conflict-free bookings |

### Request & Data Flow
```text
Browser (Guest / Staff)
   │
   ▼  (HTTP / Inertia Session + CSRF)
Laravel Rust Application (Axum + Tokio)
   ├── Auth, Session & Backend-Enforced RBAC Middleware/Policies
   ├── Public Booking & Guest Self-Service Handlers
   ├── Staff Operations Handlers (Front Desk, Room Rack, Folio, Housekeeping, Night Audit)
   ├── Core Domain Services (Rust, exact Decimal math & DB transactions):
   │      ├── Availability & Room Allocation
   │      ├── Dynamic Pricing, Taxes & Promo Calculator
   │      ├── Reservation State Machine (Confirm / Check-In / Check-Out / Cancel)
   │      ├── Folio Ledger & Balance Verification
   │      ├── Housekeeping Auto-Dispatch
   │      └── KPI Analytics & Night Audit
   └── Database (SQLite / PostgreSQL)
```

---

## 2. Database Schema Design

All monetary amounts use exact decimal / integer minor-unit precision (no floating-point rounding drift).

1. **`users`**
   - `id`, `name`, `email`, `phone`, `password`, `role` (`admin`, `receptionist`, `housekeeping`, `guest`), `is_active`, `email_verified_at`, `created_at`, `updated_at`.
2. **`guests`**
   - `id`, `user_id` (nullable FK for walk-in/phone guests), `full_name`, `email`, `phone`, `id_type` (`ktp`, `passport`, `driver_license`), `id_number`, `nationality`, `vip_tier` (`standard`, `silver`, `gold`, `platinum`), `preferences_notes`, `created_at`, `updated_at`.
3. **`room_types`**
   - `id`, `code` (e.g., `STD`, `DLX`, `EXS`, `PRS`), `name`, `slug`, `description`, `base_rate`, `max_adults`, `max_children`, `bed_configuration`, `area_sqm`, `amenities` (JSON), `image_url`, `is_active`, `created_at`, `updated_at`.
4. **`rooms`**
   - `id`, `room_type_id`, `room_number` (unique, e.g., `201`), `floor`, `status` (`available`, `occupied`, `dirty`, `cleaning`, `maintenance`), `housekeeping_notes`, `is_active`, `created_at`, `updated_at`.
5. **`rate_plans`**
   - `id`, `room_type_id` (nullable for global rules), `name`, `rule_type` (`weekend`, `seasonal`, `promo`), `promo_code` (nullable unique), `adjustment_type` (`percentage`, `fixed`), `adjustment_value`, `start_date`, `end_date`, `days_of_week` (JSON), `is_active`.
6. **`reservations`**
   - `id`, `booking_code` (unique, e.g., `AUR-20261206-4821`), `guest_id`, `room_type_id`, `room_id` (nullable until assigned or auto-assigned on check-in), `rate_plan_id` (nullable), `source` (`website`, `walk_in`, `phone`, `corporate`), `status` (`pending`, `confirmed`, `checked_in`, `checked_out`, `cancelled`, `no_show`), `check_in_date`, `check_out_date`, `actual_checked_in_at`, `actual_checked_out_at`, `adults`, `children`, `nightly_rate_snapshot`, `subtotal_amount`, `discount_amount`, `tax_amount`, `service_charge_amount`, `total_amount`, `special_requests`, `created_by_user_id`, `created_at`, `updated_at`.
7. **`reservation_status_logs`**
   - `id`, `reservation_id`, `from_status`, `to_status`, `changed_by_user_id`, `reason`, `created_at`.
8. **`service_catalog`**
   - `id`, `code`, `name`, `category` (`fnb`, `laundry`, `transport`, `spa`, `extra_bed`, `late_checkout`), `unit_price`, `is_taxable`, `is_active`.
9. **`folio_items`**
   - `id`, `reservation_id`, `service_catalog_id` (nullable), `item_type` (`room_charge`, `extra_service`, `discount`, `adjustment`), `description`, `quantity`, `unit_price`, `tax_amount`, `total_amount`, `posted_date`, `posted_by_user_id`, `is_voided`, `void_reason`, `created_at`.
10. **`payments`**
    - `id`, `reservation_id`, `receipt_number` (unique), `payment_type` (`deposit`, `settlement`, `refund`), `method` (`cash`, `credit_card`, `debit_card`, `bank_transfer`, `qris`), `amount`, `reference_number`, `notes`, `received_by_user_id`, `paid_at`, `created_at`.
11. **`housekeeping_tasks`**
    - `id`, `room_id`, `reservation_id` (nullable), `assigned_to_user_id` (nullable), `task_type` (`checkout_clean`, `stayover_refresh`, `deep_clean`, `maintenance_check`), `priority` (`low`, `normal`, `high`, `urgent`), `status` (`pending`, `in_progress`, `inspected`, `completed`), `notes`, `started_at`, `completed_at`, `created_at`, `updated_at`.
12. **`night_audits`**
    - `id`, `audit_date` (unique), `rooms_available`, `rooms_occupied`, `occupancy_rate`, `adr`, `revpar`, `room_revenue`, `extra_revenue`, `total_payments_collected`, `unsettled_departures_count`, `closed_by_user_id`, `closed_at`.

---

## 3. Deep Feature Specification

### A. Rust Domain & Hospitality Engine (Inside Laravel Rust)

1. **Real-Time Availability & Smart Room Allocation**
   - Query available inventory per `room_type_id` for `[check_in_date, check_out_date)` by subtracting:
     - Active overlapping reservations (`pending`, `confirmed`, `checked_in`)
     - Rooms currently in `maintenance`
   - Supports optional specific room selection or automatic best-fit assignment (`available` rooms prioritized on check-in).
   - Database transaction guarantees **zero double-bookings** under concurrent booking attempts.

2. **Dynamic Pricing, Tax & Quote Calculator**
   - Night-by-night rate breakdown:
     - Starts with `room_types.base_rate`.
     - Applies active `weekend` or `seasonal` `rate_plans` per night.
     - Applies valid `promo_code` discounts (`percentage` or `fixed`).
     - Computes Hospitality Service Charge (10%) and Government Tax / VAT (11%) with exact decimal rounding.
   - Returns itemized quote (`nights[]`, `subtotal`, `discount`, `service_charge`, `tax`, `grand_total`) used identically in preview UI and reservation creation.

3. **Reservation Lifecycle & Front Desk State Machine**
   - Strictly validated state transitions:
     - `pending` -> `confirmed` | `cancelled`
     - `confirmed` -> `checked_in` | `cancelled` | `no_show`
     - `checked_in` -> `checked_out`
   - **Check-In Action**:
     - Requires assigned room to be `available` (not `occupied`, `dirty`, or `maintenance`).
     - Updates room status to `occupied`, posts room charges into `folio_items`, logs status transition.
   - **Room Move / Upgrade**:
     - Transfers an in-house guest to another available room, frees the old room as `dirty` (creating a `checkout_clean` housekeeping task), and optionally adjusts rate difference.
   - **Check-Out Action**:
     - Verifies folio balance (`total_charges - total_payments + refunds == 0`). Blocks checkout with a clear error if a balance remains until settled.
     - Marks reservation `checked_out`, flips room status to `dirty`, and **automatically creates a housekeeping task** (`urgent` priority if another reservation arrives today, otherwise `high`).

4. **Folio Ledger & Billing Engine**
   - Real-time summary: `room_charges_total`, `extras_total`, `discounts_total`, `tax_total`, `gross_total`, `payments_total`, `refunds_total`, `balance_due`.
   - Supports adding service catalog charges, custom adjustments, voiding erroneous items (with mandatory `void_reason`, never hard-deleted), and recording split payments or refunds.

5. **Analytics & Night Audit Engine**
   - Real-time KPIs:
     - **Occupancy %** = `(occupied_rooms / sellable_rooms) * 100`
     - **ADR** = `room_revenue / occupied_rooms`
     - **RevPAR** = `room_revenue / sellable_rooms`
     - 30-day historical & 14-day forecast occupancy/revenue series for dashboard charts.
   - **Night Audit Run**:
     - Summarizes daily room + extra revenue, flags pending arrivals and unsettled departures, and writes an immutable `night_audits` snapshot.

---

### B. Backend-Enforced Role-Based Access Control (RBAC)

| Capability | `admin` | `receptionist` | `housekeeping` | `guest` |
| :--- | :---: | :---: | :---: | :---: |
| Public Booking Portal & Quote | Yes | Yes | Yes | Yes |
| Own Bookings & Own Folio Receipt | Yes | Yes | Yes | Yes (own only) |
| Dashboard KPIs & Charts | Full | Operational | Limited | No |
| Reservations CRUD / Check-In / Out | Full | Full | Read-only arrivals | Own cancel only |
| Room & Room Type Config / Pricing | Full | Read-only | Read-only status | Public catalog |
| Folio Charges / Payments / Void | Void + Full | Charge + Pay | No | No |
| Housekeeping Tasks & Room Status | Full | View + Request | Assigned + Update | No |
| Night Audit & Financial Reports | Full | View | No | No |
| Staff User Management (Invite-Only) | Full | No | No | No |

- **Invite-Only Staff Accounts**: Public `/register` creates `guest` accounts only. Staff accounts (`receptionist`, `housekeeping`, `admin`) can only be created by an `admin` inside Staff Management.
- **Data Scoping**: Every guest endpoint scopes queries strictly to the authenticated user's `guest_id` on the backend; guests can never access other guests' bookings, IDs, or folios.

---

### C. Frontend Portals & UI Architecture (Official `shadcn/ui` Blocks)

All UI uses official `shadcn/ui` CLI components & blocks with consistent moderate radius tokens, full dark/light mode support, responsive layouts, **modals for all CRUD & confirmations**, **toasts (`sonner`) for all feedback**, and **full-featured `DataTable`** (search, faceted filters, column sorting, column visibility toggle, pagination, row action menus).

1. **Public Guest Portal**
   - **Home & Live Search**: Hero search bar (`Check-in`, `Check-out`, `Adults`, `Children`, `Promo Code`) querying live availability.
   - **Room Types Showcase**: Cards showing max occupancy, bed config, amenities, nightly & total quote breakdown, and "Book Now" action.
   - **Booking Checkout Flow**: Guest details, special requests, itemized pricing summary (room rate, seasonal/promo adjustments, service charge, tax), instant confirmation code.
   - **My Bookings Portal (`/my-bookings`)**: Full status list, booking detail modal, printable folio/invoice summary, and policy-checked self-cancellation modal.

2. **Staff & Admin Portal (`/admin/...`)**
   - **Executive Dashboard (`/admin/dashboard`)**:
     - Official `dashboard-01` / `sidebar` layout.
     - 4 KPI cards (`Occupancy Rate`, `ADR`, `RevPAR`, `Today's Arrivals / Departures`).
     - Interactive Revenue & Occupancy Chart with time-range filter (`7d`, `30d`, `90d`).
     - Today's Front Desk Action Queue (`Arrivals`, `Departures`, `In-House` tabs) with quick Check-In / Check-Out modals.
   - **Reservations & Front Desk (`/admin/reservations`)**:
     - Full-featured Reservations `DataTable` (status badges, date range filter, source filter, search by booking code/guest/room).
     - **New Walk-In / Phone Reservation Modal**: Live availability + room type + dynamic price quote + optional room pre-assignment.
     - **Reservation Detail & Action Modal**: Guest profile, stay timeline, assign/move room, check-in, check-out (with balance gate), cancel/no-show confirmation modal.
   - **Room Rack / Tape View (`/admin/room-rack`)**:
     - Floor-by-floor interactive visual room grid showing live room status (`Available`, `Occupied`, `Dirty`, `Cleaning`, `Maintenance`), current guest name if occupied, and click-to-open quick action modal.
   - **Folio & Billing Modal / Page (`/admin/reservations/{id}/folio`)**:
     - Itemized charges & payments table, live Balance Due indicator, **Add Service Charge Modal**, **Record Payment / Refund Modal**, **Void Item Modal** (`admin`), and **Printable Invoice View**.
   - **Rooms, Room Types & Rate Plans (`/admin/rooms`, `/admin/rate-plans`)**:
     - Tabbed management with full `DataTable` + Create/Edit/Delete modals for Room Types, Physical Rooms, Service Catalog items, and Seasonal/Weekend/Promo Rate Plans.
   - **Guests Directory (`/admin/guests`)**:
     - Full-featured Guest `DataTable` with VIP tier badges, ID verification details, stay history modal, and lifetime spend.
   - **Housekeeping Board (`/admin/housekeeping`)**:
     - Task `DataTable` filtered by status/priority/floor/assignee, one-click workflow buttons (`Start Cleaning` -> `Mark Inspected` -> `Set Room Available`), and manual task creation modal.
   - **Night Audit & Staff Management (`/admin/night-audit`, `/admin/staff`)**:
     - Pre-audit checklist, "Run Night Audit" confirmation modal, historical audit table, and Admin-only Staff Account Management modal.

---

## 4. Realistic Seed Data Plan

- **Property Identity**: *The Aurelia Grand Hotel* (Boutique Business & Leisure Hotel).
- **Room Types (4 tiers)** & **24 Rooms across Floors 2–4**:
  - `STD` — *Standard Urban Queen* (8 rooms: 201–208)
  - `DLX` — *Deluxe City King* (8 rooms: 301–308)
  - `EXS` — *Executive Corner Suite* (5 rooms: 401–405)
  - `PRS` — *Aurelia Penthouse Suite* (3 rooms: 406–408)
- **Rate Plans**: Weekend Uplift (+15% Fri–Sat), Holiday Season Rate, Corporate Promo (`CORP15`).
- **Service Catalog**: Airport Transfer, Express Laundry, In-Room Breakfast, Deep Tissue Spa, Extra Rollaway Bed, Late Check-Out Fee.
- **Users & Staff**: 1 General Manager (`admin`), 2 Front Desk Receptionists (`receptionist`), 2 Housekeeping Attendants (`housekeeping`), and realistic guest accounts.
- **Guests & Reservations**: 15+ realistic guests with valid email/phone formats, covering `checked_out` (settled folios), `checked_in` (in-house with active extra charges), `confirmed` (arriving today & upcoming), `cancelled`, plus active `housekeeping_tasks` and 7 days of historical `night_audits`.

---

## 5. Phased Execution Roadmap

### Phase 1: Laravel CLI Installation & Project Scaffolding
- Install the unified `laravel` CLI (`~/.laravel/bin`) if not present.
- Scaffold the native **Laravel Rust** application (`laravel new ... --rust`) in `c:\Users\Admin\Documents\Github\LaraRust` (configured for React + TypeScript + Inertia + Tailwind).
- Configure database driver (`database-sqlite` or `database-postgres`), verify `AGENTS.md`/framework docs inside the generated app, and initialize `PROJECT_MAP.md`, `CHANGELOG.md`, and `README.md`.
- **Verification**: `cargo check` passes; database connection succeeds.

### Phase 2: Database Migrations & Realistic Seed Data
- Author and run all 12 migrations with constraints and indexes.
- Build realistic database seeders populating room types, 24 rooms, rate plans, service catalog, staff, guests, reservations, folio items, payments, housekeeping tasks, and night audits.
- **Verification**: Migrations and seeders run cleanly with zero placeholder/mock values.

### Phase 3: Rust Core Hospitality Domain Logic
- Implement Availability & Dynamic Quote Calculator (exact decimal math).
- Implement Transactional Reservation Creation & Front Desk State Machine (`check-in`, `check-out`, `room move`, `cancel`, `no-show`).
- Implement Folio Ledger (charges, split payments, refunds, voids, balance gate), Housekeeping Auto-Dispatch, and Analytics + Night Audit engine.
- **Verification**: `cargo test` unit & integration tests verifying pricing rules, state machine validation, folio balance gates, and double-booking prevention.

### Phase 4: Routes, Controllers, Validation & Backend RBAC
- Implement auth, invite-only staff provisioning, role middleware/policies, Public Booking routes, Guest Self-Service routes, and Admin/Staff routes returning Inertia responses.
- **Verification**: Integration tests verifying strict RBAC boundaries (guests cannot access admin routes or other guests' bookings; housekeeping cannot void folios; receptionist cannot manage staff).

### Phase 5: Frontend UI (Official `shadcn/ui` Registry Blocks)
- Install official `shadcn/ui` sidebar/dashboard, data-table, dialog, form, card, badge, tabs, select, calendar, and sonner toast components via `npx shadcn@latest add`.
- Wire the Public Guest Portal and all Admin/Staff screens to real Laravel Rust handlers—zero static/mock datasets.
- **Verification**: `npx tsc --noEmit` and `npm run build` pass cleanly with zero unused files or dead controls.

### Phase 6: End-to-End Verification & Final Documentation
- Test full live workflows: public guest booking -> receptionist check-in -> post folio extra charge -> record payment -> check-out -> verify auto-generated housekeeping task -> complete cleaning -> run night audit.
- Visually verify UI across desktop & mobile viewports in dark and light modes.
- Finalize `PROJECT_MAP.md`, `CHANGELOG.md`, and `README.md`.

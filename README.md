# The Aurelia Grand Hotel — Full-Stack Laravel Rust HMS

A full-stack Hotel Management System (HMS) built with **Laravel Rust** (`laravel-rust` v0.2.0 on Axum + Tokio + SQLx), **Inertia.js v3**, **React 19**, **TypeScript**, **Tailwind CSS v4**, and official **shadcn/ui** registry blocks.

## Key Features

- **Public Guest Booking Portal (`/`)**: Live date-range availability search, occupancy filtering, promo code calculation (`CORP15`), night-by-night rate breakdown modal (base rate + weekend/seasonal adjustments + 10% service charge + 11% tax), instant reservation confirmation, and printable folio receipt.
- **Guest Self-Service (`/my-bookings`)**: Strictly scoped to the authenticated guest's own stays with itemized folio view, payment ledger, printable receipt, and policy-checked cancellation.
- **Operations Dashboard (`/admin/dashboard`)**: Real-time `Occupancy %`, `ADR`, `RevPAR`, interactive Night Audit Revenue & Occupancy chart, live Arrivals / Departures / In-House front desk queues, and priority Housekeeping queue.
- **Reservations & Folio Control (`/admin/reservations`, `/admin/reservations/{id}`)**: Walk-in/phone/corporate booking creation, room assignment & relocation, check-in, unpaid-balance-gated check-out, cancellation/no-show handling, service catalog & custom folio charges, split payments/refunds, admin-only audited voids, and immutable status audit timeline.
- **Live Room Rack (`/admin/room-rack`)**: Floor-by-floor status grid (`Available`, `Occupied`, `Dirty`, `Cleaning`, `Maintenance`) with quick status updates and in-house guest links.
- **Housekeeping Operations (`/admin/housekeeping`)**: Automatic turnover task dispatch on check-out (`Urgent` when same-day arrival exists) and atomic status syncing back to room availability.
- **Rooms, Rate Plans & Service Catalog (`/admin/rooms`)**: Tabbed management for physical rooms, room categories, seasonal/weekend/promo rate plans, and billable service catalog items.
- **Guests CRM (`/admin/guests`)**: Guest directory with ID/passport verification, VIP tiers, stay counts, and lifetime spend.
- **Night Audit & Staff Access (`/admin/night-audit`, `/admin/staff`)**: Immutable daily financial & occupancy close and admin-only invite-only staff provisioning (`Admin`, `Receptionist`, `Housekeeping`).

## Local Setup & Commands

1. **Install dependencies & migrate/seed database**:
   ```powershell
   npm install
   npm run build
   cargo run -- key:generate
   cargo run -- migrate:fresh --seed
   ```
2. **Run development server** (Rust server + queue + Vite):
   ```powershell
   npm run dev
   ```
   Or build frontend once and run the Rust server directly:
   ```powershell
   npm run build
   cargo run
   ```
3. **Seeded Sample Accounts** (password: `Password123!`):
   - **Admin**: `nadia.kusuma@aureliagrand.com`
   - **Receptionist**: `rafi.pratama@aureliagrand.com`
   - **Housekeeping**: `budi.santoso@aureliagrand.com`
   - **Guest**: `daniel.hartono@hartonocapital.co.id`

## Verification Commands

```powershell
cargo test
cargo clippy --all-targets
npm run check
npm run types:check
npm run build
```

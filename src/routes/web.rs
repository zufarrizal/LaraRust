use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::prelude::*;

use crate::http::handlers::{admin, auth, guest_bookings, portal};
use crate::http::middleware::{require_admin, require_front_desk, require_staff};

pub fn routes(route: &mut Router) {
    // Public Guest Portal
    route.get("/", portal::home);
    route.post("/bookings", portal::store_booking);
    route.get("/bookings/{booking_code}", portal::show_confirmation);

    // Guest-only Auth Pages
    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", auth::show_login);
        route.post("/login", auth::login);
        route.get("/register", auth::show_register);
        route.post("/register", auth::register);
    });

    // Authenticated Routes
    route.middleware(Authenticate).group(|route| {
        route.post("/logout", auth::logout);

        // Guest Self-Service Portal (strictly scoped to own reservations)
        route.get("/my-bookings", guest_bookings::index);
        route.get("/my-bookings/{reservation}", guest_bookings::show);
        route.post("/my-bookings/{reservation}/cancel", guest_bookings::cancel);

        // Staff Portal (Admin, Receptionist, Housekeeping)
        route.prefix("/admin").middleware(require_staff).group(|route| {
            route.get("/dashboard", admin::dashboard::index);
            route.get("/room-rack", admin::rooms::room_rack);
            route.get("/rooms", admin::rooms::index);
            route.patch("/rooms/{room}/status", admin::rooms::set_room_status);

            route.get("/housekeeping", admin::housekeeping::index);
            route.patch("/housekeeping/{housekeeping_task}", admin::housekeeping::update_status);
        });

        // Front Desk Portal (Admin & Receptionist)
        route.prefix("/admin").middleware(require_front_desk).group(|route| {
            route.get("/reservations", admin::reservations::index);
            route.post("/reservations", admin::reservations::store);
            route.get("/reservations/{reservation}", admin::reservations::show);
            route.post(
                "/reservations/{reservation}/check-in",
                admin::reservation_actions::check_in,
            );
            route.post(
                "/reservations/{reservation}/check-out",
                admin::reservation_actions::check_out,
            );
            route.post(
                "/reservations/{reservation}/move-room",
                admin::reservation_actions::move_room,
            );
            route.post("/reservations/{reservation}/cancel", admin::reservation_actions::cancel);
            route.post(
                "/reservations/{reservation}/no-show",
                admin::reservation_actions::no_show,
            );

            route.post("/reservations/{reservation}/charges", admin::folios::add_charge);
            route.post("/reservations/{reservation}/payments", admin::folios::record_payment);

            route.get("/guests", admin::guests::index);
            route.post("/guests", admin::guests::store);
            route.put("/guests/{guest}", admin::guests::update);

            route.post("/housekeeping", admin::housekeeping::store);
            route.get("/night-audit", admin::night_audit::index);
        });

        // Admin-only Configuration, Voids, Night Audit Close, and Staff Provisioning
        route.prefix("/admin").middleware(require_admin).group(|route| {
            route.post("/folio-items/{folio_item}/void", admin::folios::void_item);
            route.post("/room-types", admin::rooms::store_room_type);
            route.put("/room-types/{room_type}", admin::rooms::update_room_type);
            route.post("/rooms", admin::rooms::store_room);
            route.put("/rooms/{room}", admin::rooms::update_room);
            route.post("/rate-plans", admin::rooms::store_rate_plan);
            route.put("/rate-plans/{rate_plan}", admin::rooms::update_rate_plan);
            route.post("/services", admin::rooms::store_service_item);
            route.put("/services/{service_item}", admin::rooms::update_service_item);
            route.post("/night-audit", admin::night_audit::store);
            route.get("/staff", admin::staff::index);
            route.post("/staff", admin::staff::store);
            route.patch("/staff/{user}", admin::staff::update_member);
        });
    });

    route.fallback(async || laravel::abort(404));
}

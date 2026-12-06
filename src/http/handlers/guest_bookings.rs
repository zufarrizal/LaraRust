use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde::Serialize;

use crate::actions::folios::{FolioSummary, compute_folio_summary};
use crate::actions::reservations::transition_status;
use crate::models::{Guest, Reservation, ReservationPolicy, ReservationStatus, Room, RoomType, User};

#[derive(Serialize)]
struct GuestBookingRow {
    id: u64,
    booking_code: String,
    status: ReservationStatus,
    check_in_date: laravel::time::civil::Date,
    check_out_date: laravel::time::civil::Date,
    adults: i32,
    children: i32,
    total_amount: laravel::numeric::Decimal,
    balance_due: laravel::numeric::Decimal,
    room_type_name: String,
    room_number: Option<String>,
    can_cancel: bool,
}

#[derive(Serialize)]
struct GuestBookingDetail {
    id: u64,
    booking_code: String,
    status: ReservationStatus,
    check_in_date: laravel::time::civil::Date,
    check_out_date: laravel::time::civil::Date,
    adults: i32,
    children: i32,
    nightly_rate_snapshot: laravel::numeric::Decimal,
    subtotal_amount: laravel::numeric::Decimal,
    discount_amount: laravel::numeric::Decimal,
    service_charge_amount: laravel::numeric::Decimal,
    tax_amount: laravel::numeric::Decimal,
    total_amount: laravel::numeric::Decimal,
    special_requests: Option<String>,
    guest_name: String,
    guest_email: String,
    guest_phone: String,
    room_type: RoomType,
    room_number: Option<String>,
    folio: FolioSummary,
    can_cancel: bool,
}

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let guest = Guest::first_where(Guest::user_id.eq(user.id)).await?;

    let mut bookings = Vec::new();
    if let Some(guest) = guest {
        let rows = Reservation::query()
            .filter(Reservation::guest_id.eq(guest.id))
            .with((Reservation::room_type, Reservation::room))
            .order_by(Reservation::check_in_date.desc())
            .order_by(Reservation::id.desc())
            .get()
            .await?;

        for res in rows {
            let folio = compute_folio_summary(res.id).await?;
            let room_type_name = res.room_type.name.clone();
            let room_number = res.room.as_ref().map(|r| r.room_number.clone());
            let can_cancel = matches!(res.status, ReservationStatus::Pending | ReservationStatus::Confirmed);

            bookings.push(GuestBookingRow {
                id: res.id,
                booking_code: res.booking_code,
                status: res.status,
                check_in_date: res.check_in_date,
                check_out_date: res.check_out_date,
                adults: res.adults,
                children: res.children,
                total_amount: res.total_amount,
                balance_due: folio.balance_due,
                room_type_name,
                room_number,
                can_cancel,
            });
        }
    }

    Ok(inertia::render("Portal/MyBookings", props! { bookings }))
}

pub async fn show(Authenticated(user): Authenticated<User>, reservation: Reservation) -> laravel::Result<Page> {
    user.authorize(ReservationPolicy::view, &reservation).await?;

    let guest = Guest::find_or_fail(reservation.guest_id).await?;
    let room_type = RoomType::find_or_fail(reservation.room_type_id).await?;
    let room_number = match reservation.room_id {
        Some(id) => Room::find(id).await?.map(|r| r.room_number),
        None => None,
    };
    let folio = compute_folio_summary(reservation.id).await?;
    let can_cancel = matches!(
        reservation.status,
        ReservationStatus::Pending | ReservationStatus::Confirmed
    );

    let detail = GuestBookingDetail {
        id: reservation.id,
        booking_code: reservation.booking_code,
        status: reservation.status,
        check_in_date: reservation.check_in_date,
        check_out_date: reservation.check_out_date,
        adults: reservation.adults,
        children: reservation.children,
        nightly_rate_snapshot: reservation.nightly_rate_snapshot,
        subtotal_amount: reservation.subtotal_amount,
        discount_amount: reservation.discount_amount,
        service_charge_amount: reservation.service_charge_amount,
        tax_amount: reservation.tax_amount,
        total_amount: reservation.total_amount,
        special_requests: reservation.special_requests,
        guest_name: guest.full_name,
        guest_email: guest.email,
        guest_phone: guest.phone,
        room_type,
        room_number,
        folio,
        can_cancel,
    };

    Ok(inertia::render("Portal/MyBookingShow", props! { booking => detail }))
}

pub async fn cancel(Authenticated(user): Authenticated<User>, reservation: Reservation) -> laravel::Result<Redirect> {
    user.authorize(ReservationPolicy::cancel_own, &reservation).await?;

    transition_status(
        reservation,
        ReservationStatus::Cancelled,
        &user,
        Some("Cancelled by guest via self-service portal"),
    )
    .await?;

    inertia::flash("toast", "Your reservation has been cancelled.")?;
    Ok(Redirect::back())
}

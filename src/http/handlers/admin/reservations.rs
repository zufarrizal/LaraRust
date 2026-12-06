use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;
use laravel::time::civil::Date;
use laravel::validation::invalid;
use serde::Serialize;

use crate::actions::folios::{FolioSummary, compute_folio_summary};
use crate::actions::reservations::{NewReservationRequest, create_reservation};
use crate::models::{
    Guest, IdType, Reservation, ReservationSource, ReservationStatus, ReservationStatusLog, Room, RoomStatus, RoomType,
    ServiceItem, User, VipTier,
};

#[derive(Serialize)]
struct ReservationRow {
    id: u64,
    booking_code: String,
    source: ReservationSource,
    status: ReservationStatus,
    check_in_date: Date,
    check_out_date: Date,
    adults: i32,
    children: i32,
    total_amount: laravel::numeric::Decimal,
    balance_due: laravel::numeric::Decimal,
    guest_id: u64,
    guest_name: String,
    guest_email: String,
    guest_vip: VipTier,
    room_type_id: u64,
    room_type_name: String,
    room_type_code: String,
    room_id: Option<u64>,
    room_number: Option<String>,
}

#[derive(Serialize)]
struct StatusLogView {
    id: u64,
    from_status: Option<String>,
    to_status: String,
    reason: Option<String>,
    changed_by_name: Option<String>,
    created_at: laravel::time::Timestamp,
}

#[derive(Serialize)]
struct ReservationDetailView {
    id: u64,
    booking_code: String,
    source: ReservationSource,
    status: ReservationStatus,
    check_in_date: Date,
    check_out_date: Date,
    actual_checked_in_at: Option<laravel::time::Timestamp>,
    actual_checked_out_at: Option<laravel::time::Timestamp>,
    adults: i32,
    children: i32,
    nightly_rate_snapshot: laravel::numeric::Decimal,
    subtotal_amount: laravel::numeric::Decimal,
    discount_amount: laravel::numeric::Decimal,
    service_charge_amount: laravel::numeric::Decimal,
    tax_amount: laravel::numeric::Decimal,
    total_amount: laravel::numeric::Decimal,
    special_requests: Option<String>,
    guest: Guest,
    room_type: RoomType,
    room: Option<Room>,
    folio: FolioSummary,
    status_logs: Vec<StatusLogView>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct AdminCreateReservationInput {
    pub guest_id: Option<u64>,
    #[validate(max_length(120))]
    pub guest_name: Option<String>,
    #[transform(lowercase)]
    #[validate(email, max_length(160))]
    pub guest_email: Option<String>,
    #[validate(max_length(32))]
    pub guest_phone: Option<String>,
    #[validate(required)]
    pub room_type_id: u64,
    pub room_id: Option<u64>,
    #[validate(required)]
    pub check_in_date: Date,
    #[validate(required)]
    pub check_out_date: Date,
    #[validate(required, min_value(1), max_value(6))]
    pub adults: i32,
    #[validate(min_value(0), max_value(4))]
    pub children: i32,
    pub promo_code: Option<String>,
    pub source: Option<ReservationSource>,
    #[validate(max_length(500))]
    pub special_requests: Option<String>,
}

pub async fn index() -> laravel::Result<Page> {
    let rows = Reservation::query()
        .with((Reservation::guest, Reservation::room_type, Reservation::room))
        .order_by(Reservation::id.desc())
        .get()
        .await?;

    let mut reservations = Vec::with_capacity(rows.len());
    for res in rows {
        let folio = compute_folio_summary(res.id).await?;
        let guest = &*res.guest;
        let rt = &*res.room_type;
        let room = res.room.as_ref();

        reservations.push(ReservationRow {
            id: res.id,
            booking_code: res.booking_code,
            source: res.source,
            status: res.status,
            check_in_date: res.check_in_date,
            check_out_date: res.check_out_date,
            adults: res.adults,
            children: res.children,
            total_amount: res.total_amount,
            balance_due: folio.balance_due,
            guest_id: res.guest_id,
            guest_name: guest.full_name.clone(),
            guest_email: guest.email.clone(),
            guest_vip: guest.vip_tier,
            room_type_id: res.room_type_id,
            room_type_name: rt.name.clone(),
            room_type_code: rt.code.clone(),
            room_id: res.room_id,
            room_number: room.map(|r| r.room_number.clone()),
        });
    }

    let guests = Guest::query().order_by(Guest::full_name.asc()).get().await?;
    let room_types = RoomType::query()
        .filter(RoomType::is_active.eq(true))
        .order_by(RoomType::base_rate.asc())
        .get()
        .await?;
    let clean_rooms = Room::query()
        .filter(Room::is_active.eq(true))
        .filter(Room::status.eq(RoomStatus::Available))
        .order_by(Room::room_number.asc())
        .get()
        .await?;

    Ok(inertia::render(
        "Admin/Reservations/Index",
        props! {
            reservations,
            guests,
            roomTypes => room_types,
            cleanRooms => clean_rooms,
        },
    ))
}

pub async fn store(
    Authenticated(actor): Authenticated<User>,
    Valid(input): Valid<AdminCreateReservationInput>,
) -> laravel::Result<Redirect> {
    let guest = if let Some(guest_id) = input.guest_id {
        Guest::find_or_fail(guest_id).await?
    } else {
        let Some(name) = input.guest_name.as_deref().map(str::trim).filter(|s| !s.is_empty()) else {
            invalid!(guest_name => "Select an existing guest or enter a guest full name.");
        };
        let Some(email) = input.guest_email.as_deref().map(str::trim).filter(|s| !s.is_empty()) else {
            invalid!(guest_email => "Guest email is required for new guest profiles.");
        };
        let phone = input
            .guest_phone
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .unwrap_or("+62 811-0000-0000");

        if let Some(existing) = Guest::first_where(Guest::email.eq(email)).await? {
            existing
        } else {
            create!(Guest {
                full_name: name,
                email: email,
                phone: phone,
                id_type: IdType::Passport,
                nationality: "Indonesia",
                vip_tier: VipTier::Standard,
            })
            .await?
        }
    };

    let room_type = RoomType::find_or_fail(input.room_type_id).await?;
    let res = create_reservation(NewReservationRequest {
        guest: &guest,
        room_type: &room_type,
        preferred_room_id: input.room_id,
        check_in_date: input.check_in_date,
        check_out_date: input.check_out_date,
        adults: input.adults,
        children: input.children,
        promo_code: input.promo_code.as_deref(),
        source: input.source.unwrap_or(ReservationSource::WalkIn),
        special_requests: input.special_requests.as_deref(),
        actor: Some(&actor),
    })
    .await?;

    inertia::flash(
        "toast",
        format!("Reservation {} created for {}.", res.booking_code, guest.full_name),
    )?;
    Ok(Redirect::to(format!("/admin/reservations/{}", res.id)))
}

pub async fn show(reservation: Reservation) -> laravel::Result<Page> {
    let guest = Guest::find_or_fail(reservation.guest_id).await?;
    let room_type = RoomType::find_or_fail(reservation.room_type_id).await?;
    let room = match reservation.room_id {
        Some(id) => Room::find(id).await?,
        None => None,
    };
    let folio = compute_folio_summary(reservation.id).await?;

    let logs = ReservationStatusLog::query()
        .filter(ReservationStatusLog::reservation_id.eq(reservation.id))
        .with(ReservationStatusLog::changed_by)
        .order_by(ReservationStatusLog::id.desc())
        .get()
        .await?;

    let status_logs: Vec<StatusLogView> = logs
        .into_iter()
        .map(|l| StatusLogView {
            id: l.id,
            from_status: l.from_status,
            to_status: l.to_status,
            reason: l.reason,
            changed_by_name: l.changed_by.as_ref().map(|u| u.name.clone()),
            created_at: l.created_at,
        })
        .collect();

    let clean_rooms = Room::query()
        .filter(Room::is_active.eq(true))
        .filter(Room::status.eq(RoomStatus::Available))
        .order_by(Room::room_number.asc())
        .get()
        .await?;

    let service_items = ServiceItem::query()
        .filter(ServiceItem::is_active.eq(true))
        .order_by(ServiceItem::category.asc())
        .order_by(ServiceItem::name.asc())
        .get()
        .await?;

    let detail = ReservationDetailView {
        id: reservation.id,
        booking_code: reservation.booking_code,
        source: reservation.source,
        status: reservation.status,
        check_in_date: reservation.check_in_date,
        check_out_date: reservation.check_out_date,
        actual_checked_in_at: reservation.actual_checked_in_at,
        actual_checked_out_at: reservation.actual_checked_out_at,
        adults: reservation.adults,
        children: reservation.children,
        nightly_rate_snapshot: reservation.nightly_rate_snapshot,
        subtotal_amount: reservation.subtotal_amount,
        discount_amount: reservation.discount_amount,
        service_charge_amount: reservation.service_charge_amount,
        tax_amount: reservation.tax_amount,
        total_amount: reservation.total_amount,
        special_requests: reservation.special_requests,
        guest,
        room_type,
        room,
        folio,
        status_logs,
    };

    Ok(inertia::render(
        "Admin/Reservations/Show",
        props! {
            reservation => detail,
            cleanRooms => clean_rooms,
            serviceItems => service_items,
        },
    ))
}

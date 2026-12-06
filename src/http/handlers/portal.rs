use laravel::auth::Auth;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::time::{Dates, ToSpan, civil::Date};
use laravel::validation::{ValidRequest, invalid};
use serde::Serialize;

use crate::actions::folios::compute_folio_summary;
use crate::actions::pricing::search_availability;
use crate::actions::reservations::{NewReservationRequest, create_reservation};
use crate::models::{Guest, IdType, Reservation, ReservationSource, RoomType, User, VipTier};

#[laravel::query]
pub struct AvailabilityQuery {
    pub check_in: Option<Date>,
    pub check_out: Option<Date>,
    #[default = 2]
    #[validate(min_value(1), max_value(6))]
    pub adults: i32,
    #[default = 0]
    #[validate(min_value(0), max_value(4))]
    pub children: i32,
    pub promo_code: Option<String>,
}

#[laravel::input]
#[validate(anyone)]
pub struct PublicBookingInput {
    #[validate(required)]
    pub room_type_id: u64,
    #[validate(required)]
    pub check_in_date: Date,
    #[validate(required)]
    pub check_out_date: Date,
    #[validate(required, min_value(1), max_value(6))]
    pub adults: i32,
    #[validate(min_value(0), max_value(4))]
    pub children: i32,
    pub promo_code: Option<String>,
    #[validate(required, max_length(120))]
    pub full_name: String,
    #[transform(lowercase)]
    #[validate(required, email, max_length(160))]
    pub email: String,
    #[validate(required, max_length(32))]
    pub phone: String,
    #[validate(max_length(64))]
    pub nationality: Option<String>,
    #[validate(max_length(500))]
    pub special_requests: Option<String>,
}

#[derive(Serialize)]
struct ConfirmationBookingView {
    id: u64,
    booking_code: String,
    status: crate::models::ReservationStatus,
    check_in_date: Date,
    check_out_date: Date,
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
    room_type: RoomType,
}

pub async fn home(Query(query): Query<AvailabilityQuery>) -> laravel::Result<Page> {
    let today = laravel::time::today();
    let check_in = query.check_in.unwrap_or_else(|| today.plus(1.days()));
    let mut check_out = query.check_out.unwrap_or_else(|| check_in.plus(2.days()));
    if check_out <= check_in {
        check_out = check_in.plus(1.days());
    }

    let available_room_types = search_availability(
        check_in,
        check_out,
        query.adults,
        query.children,
        query.promo_code.as_deref(),
    )
    .await?;

    Ok(inertia::render(
        "Portal/Home",
        props! {
            filters => serde_json::json!({
                "check_in": check_in.to_string(),
                "check_out": check_out.to_string(),
                "adults": query.adults,
                "children": query.children,
                "promo_code": query.promo_code.unwrap_or_default(),
            }),
            availableRoomTypes => available_room_types,
        },
    ))
}

pub async fn store_booking(auth: Auth<User>, valid: ValidRequest<PublicBookingInput>) -> laravel::Result<Redirect> {
    let (input, request) = valid.into_parts();
    let today = laravel::time::today();
    if input.check_in_date < today {
        invalid!(check_in_date => "Check-in date cannot be in the past.");
    }

    let room_type = RoomType::find_or_fail(input.room_type_id).await?;
    if !room_type.is_active {
        invalid!(room_type_id => "This room category is currently unavailable.");
    }

    let signed_user = auth.user().await?;

    let guest = if let Some(ref user) = signed_user {
        if let Some(mut g) = Guest::first_where(Guest::user_id.eq(user.id)).await? {
            update!(g {
                full_name: &input.full_name,
                phone: &input.phone,
            })
            .await?;
            g
        } else {
            create!(Guest {
                user: user,
                full_name: &input.full_name,
                email: &input.email,
                phone: &input.phone,
                id_type: IdType::Passport,
                nationality: input
                    .nationality
                    .as_deref()
                    .filter(|s| !s.trim().is_empty())
                    .unwrap_or("Indonesia"),
                vip_tier: VipTier::Standard,
            })
            .await?
        }
    } else if let Some(mut existing) = Guest::first_where(Guest::email.eq(&input.email)).await? {
        update!(existing {
            full_name: &input.full_name,
            phone: &input.phone,
        })
        .await?;
        existing
    } else {
        create!(Guest {
            full_name: &input.full_name,
            email: &input.email,
            phone: &input.phone,
            id_type: IdType::Passport,
            nationality: input
                .nationality
                .as_deref()
                .filter(|s| !s.trim().is_empty())
                .unwrap_or("Indonesia"),
            vip_tier: VipTier::Standard,
        })
        .await?
    };

    let reservation = create_reservation(NewReservationRequest {
        guest: &guest,
        room_type: &room_type,
        preferred_room_id: None,
        check_in_date: input.check_in_date,
        check_out_date: input.check_out_date,
        adults: input.adults,
        children: input.children,
        promo_code: input.promo_code.as_deref(),
        source: ReservationSource::Website,
        special_requests: input.special_requests.as_deref(),
        actor: signed_user.as_ref(),
    })
    .await?;

    if let Ok(session) = request.session() {
        session.put("last_booking_code", reservation.booking_code.clone());
    }

    inertia::flash("toast", format!("Reservation {} confirmed!", reservation.booking_code))?;

    Ok(Redirect::to(format!("/bookings/{}", reservation.booking_code)))
}

pub async fn show_confirmation(
    auth: Auth<User>,
    Params(booking_code): Params<String>,
    request: Request,
) -> laravel::Result<Page> {
    let reservation = Reservation::query()
        .filter(Reservation::booking_code.eq(&booking_code))
        .first_or_fail()
        .await?;

    let guest = Guest::find_or_fail(reservation.guest_id).await?;
    let user = auth.user().await?;

    let session_match = request
        .session()
        .ok()
        .and_then(|s| s.get::<String>("last_booking_code"))
        .is_some_and(|code| code == reservation.booking_code);

    let authorized = session_match
        || user
            .as_ref()
            .is_some_and(|u| u.can_manage_front_desk() || guest.user_id == Some(u.id));

    if !authorized {
        laravel::abort!(404);
    }

    let room_type = RoomType::find_or_fail(reservation.room_type_id).await?;
    let folio = compute_folio_summary(reservation.id).await?;

    let booking = ConfirmationBookingView {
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
        room_type,
    };

    Ok(inertia::render(
        "Portal/BookingConfirmation",
        props! {
            booking,
            folio,
        },
    ))
}

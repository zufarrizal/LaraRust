use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use serde::Serialize;

use crate::models::{Guest, GuestPolicy, IdType, Reservation, User, VipTier};

#[derive(Serialize)]
struct GuestDirectoryRow {
    id: u64,
    full_name: String,
    email: String,
    phone: String,
    id_type: IdType,
    id_number: Option<String>,
    nationality: String,
    vip_tier: VipTier,
    preferences_notes: Option<String>,
    stays_count: usize,
    lifetime_spend: Decimal,
}

#[laravel::input]
#[validate(authenticated)]
pub struct GuestInput {
    #[validate(required, max_length(120))]
    pub full_name: String,
    #[transform(lowercase)]
    #[validate(required, email, max_length(160))]
    pub email: String,
    #[validate(required, max_length(32))]
    pub phone: String,
    #[validate(required)]
    pub id_type: IdType,
    #[validate(max_length(64))]
    pub id_number: Option<String>,
    #[validate(required, max_length(64))]
    pub nationality: String,
    #[validate(required)]
    pub vip_tier: VipTier,
    #[validate(max_length(500))]
    pub preferences_notes: Option<String>,
}

pub async fn index() -> laravel::Result<Page> {
    let guests = Guest::query().order_by(Guest::id.desc()).get().await?;
    let reservations = Reservation::all().await?;

    let mut rows = Vec::with_capacity(guests.len());
    for g in guests {
        let guest_stays: Vec<&Reservation> = reservations.iter().filter(|r| r.guest_id == g.id).collect();
        let stays_count = guest_stays.len();
        let mut lifetime_spend: Decimal = "0.00".parse().unwrap();
        for stay in guest_stays {
            if stay.status != crate::models::ReservationStatus::Cancelled {
                lifetime_spend = (&lifetime_spend + &stay.total_amount).round(2);
            }
        }

        rows.push(GuestDirectoryRow {
            id: g.id,
            full_name: g.full_name,
            email: g.email,
            phone: g.phone,
            id_type: g.id_type,
            id_number: g.id_number,
            nationality: g.nationality,
            vip_tier: g.vip_tier,
            preferences_notes: g.preferences_notes,
            stays_count,
            lifetime_spend,
        });
    }

    Ok(inertia::render("Admin/Guests/Index", props! { guests => rows }))
}

pub async fn store(
    Authenticated(actor): Authenticated<User>,
    Valid(input): Valid<GuestInput>,
) -> laravel::Result<Redirect> {
    actor.authorize(GuestPolicy::create, ()).await?;

    create!(Guest {
        full_name: input.full_name.trim(),
        email: input.email.trim(),
        phone: input.phone.trim(),
        id_type: input.id_type,
        id_number: input.id_number,
        nationality: input.nationality.trim(),
        vip_tier: input.vip_tier,
        preferences_notes: input.preferences_notes,
    })
    .await?;

    inertia::flash("toast", "Guest profile created.")?;
    Ok(Redirect::back())
}

pub async fn update(
    Authenticated(actor): Authenticated<User>,
    mut guest: Guest,
    Valid(input): Valid<GuestInput>,
) -> laravel::Result<Redirect> {
    actor.authorize(GuestPolicy::update, ()).await?;

    update!(guest {
        full_name: input.full_name.trim(),
        email: input.email.trim(),
        phone: input.phone.trim(),
        id_type: input.id_type,
        id_number: input.id_number,
        nationality: input.nationality.trim(),
        vip_tier: input.vip_tier,
        preferences_notes: input.preferences_notes,
    })
    .await?;

    inertia::flash("toast", "Guest profile updated.")?;
    Ok(Redirect::back())
}

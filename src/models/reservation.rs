use laravel::auth::{Access, policy};
use laravel::model::{BelongsTo, Faker, HasMany, IntoCreate, create, factory, model};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::{Dates, Timestamp, ToSpan, civil::Date};
use serde::{Deserialize, Serialize};

use crate::models::{FolioItem, Guest, Payment, RatePlan, Room, RoomType, User};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum ReservationSource {
    Website,
    WalkIn,
    Phone,
    Corporate,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum ReservationStatus {
    Pending,
    Confirmed,
    CheckedIn,
    CheckedOut,
    Cancelled,
    NoShow,
}

#[model]
pub struct Reservation {
    pub id: u64,
    pub booking_code: String,
    pub guest_id: u64,
    pub room_type_id: u64,
    pub room_id: Option<u64>,
    pub rate_plan_id: Option<u64>,
    #[default]
    pub source: ReservationSource,
    #[default]
    pub status: ReservationStatus,
    pub check_in_date: Date,
    pub check_out_date: Date,
    pub actual_checked_in_at: Option<Timestamp>,
    pub actual_checked_out_at: Option<Timestamp>,
    #[default]
    pub adults: i32,
    #[default]
    pub children: i32,
    pub nightly_rate_snapshot: Decimal,
    pub subtotal_amount: Decimal,
    #[default]
    pub discount_amount: Decimal,
    #[default]
    pub service_charge_amount: Decimal,
    #[default]
    pub tax_amount: Decimal,
    pub total_amount: Decimal,
    pub special_requests: Option<String>,
    pub created_by_user_id: Option<u64>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub guest: BelongsTo<Guest>,
    #[belongs_to]
    pub room_type: BelongsTo<RoomType>,
    #[belongs_to]
    pub room: BelongsTo<Option<Room>>,
    #[belongs_to]
    pub rate_plan: BelongsTo<Option<RatePlan>>,
    #[belongs_to(foreign_key = "created_by_user_id")]
    pub created_by: BelongsTo<Option<User>>,
    #[has_many]
    pub folio_items: HasMany<FolioItem>,
    #[has_many]
    pub payments: HasMany<Payment>,
    #[has_many]
    pub status_logs: HasMany<ReservationStatusLog>,
}

#[model]
pub struct ReservationStatusLog {
    pub id: u64,
    pub reservation_id: u64,
    pub from_status: Option<String>,
    pub to_status: String,
    pub changed_by_user_id: Option<u64>,
    pub reason: Option<String>,
    #[default]
    pub created_at: Timestamp,

    #[belongs_to]
    pub reservation: BelongsTo<Reservation>,
    #[belongs_to(foreign_key = "changed_by_user_id")]
    pub changed_by: BelongsTo<Option<User>>,
}

pub struct ReservationPolicy;

#[policy]
impl ReservationPolicy {
    pub fn view_any(user: &User) -> bool {
        user.can_manage_front_desk()
    }

    pub async fn view(user: &User, reservation: &Reservation) -> laravel::Result<Access> {
        if user.can_manage_front_desk() {
            return Ok(Access::allow());
        }

        let guest = Guest::find(reservation.guest_id).await?;
        if guest.is_some_and(|g| g.user_id == Some(user.id)) {
            return Ok(Access::allow());
        }

        Ok(Access::deny_as_not_found())
    }

    pub fn manage(user: &User) -> bool {
        user.can_manage_front_desk()
    }

    pub async fn cancel_own(user: &User, reservation: &Reservation) -> laravel::Result<Access> {
        if user.can_manage_front_desk() {
            return Ok(Access::allow());
        }

        let guest = Guest::find(reservation.guest_id).await?;
        if guest.is_some_and(|g| g.user_id == Some(user.id)) {
            if matches!(
                reservation.status,
                ReservationStatus::Pending | ReservationStatus::Confirmed
            ) {
                return Ok(Access::allow());
            }
            return Ok(Access::deny("Only pending or confirmed reservations can be cancelled."));
        }

        Ok(Access::deny_as_not_found())
    }
}

#[factory(Reservation)]
pub struct ReservationFactory;

impl ReservationFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Reservation> {
        let check_in = laravel::now().plus(2.days()).date();
        let check_out = laravel::now().plus(4.days()).date();
        let rate: Decimal = "180.00".parse().unwrap();
        let subtotal: Decimal = "360.00".parse().unwrap();
        let service: Decimal = "36.00".parse().unwrap();
        let tax: Decimal = "43.56".parse().unwrap();
        let total: Decimal = "439.56".parse().unwrap();

        create!(Reservation {
            booking_code: format!("AUR-2026-{}", fake.unique().number(1000_i32..=9999_i32)),
            guest: Guest::factory(),
            room_type: RoomType::factory(),
            source: ReservationSource::Website,
            status: ReservationStatus::Confirmed,
            check_in_date: check_in,
            check_out_date: check_out,
            adults: 2,
            children: 0,
            nightly_rate_snapshot: rate,
            subtotal_amount: subtotal,
            discount_amount: "0.00".parse::<Decimal>().unwrap(),
            service_charge_amount: service,
            tax_amount: tax,
            total_amount: total,
        })
    }
}

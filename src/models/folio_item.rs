use laravel::auth::policy;
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::{Timestamp, civil::Date};
use serde::{Deserialize, Serialize};

use crate::models::{Reservation, ServiceItem, User};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum FolioItemType {
    RoomCharge,
    ExtraService,
    Discount,
    Adjustment,
}

#[model]
pub struct FolioItem {
    pub id: u64,
    pub reservation_id: u64,
    pub service_item_id: Option<u64>,
    pub item_type: FolioItemType,
    pub description: String,
    #[default]
    pub quantity: i32,
    pub unit_price: Decimal,
    #[default]
    pub tax_amount: Decimal,
    pub total_amount: Decimal,
    pub posted_date: Date,
    pub posted_by_user_id: Option<u64>,
    #[default]
    pub is_voided: bool,
    pub void_reason: Option<String>,
    #[default]
    pub created_at: Timestamp,

    #[belongs_to]
    pub reservation: BelongsTo<Reservation>,
    #[belongs_to]
    pub service_item: BelongsTo<Option<ServiceItem>>,
    #[belongs_to(foreign_key = "posted_by_user_id")]
    pub posted_by: BelongsTo<Option<User>>,
}

pub struct FolioItemPolicy;

#[policy]
impl FolioItemPolicy {
    pub fn add_charge(user: &User) -> bool {
        user.can_manage_front_desk()
    }

    pub fn void_item(user: &User) -> bool {
        user.is_admin()
    }
}

#[factory(FolioItem)]
pub struct FolioItemFactory;

impl FolioItemFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<FolioItem> {
        create!(FolioItem {
            reservation: Reservation::factory(),
            item_type: FolioItemType::ExtraService,
            description: "Airport Limousine Transfer",
            quantity: 1,
            unit_price: "45.00".parse::<Decimal>().unwrap(),
            tax_amount: "4.95".parse::<Decimal>().unwrap(),
            total_amount: "49.95".parse::<Decimal>().unwrap(),
            posted_date: laravel::time::today(),
            is_voided: false,
        })
    }
}

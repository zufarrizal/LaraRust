use laravel::auth::policy;
use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::User;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum ServiceCategory {
    Fnb,
    Laundry,
    Transport,
    Spa,
    ExtraBed,
    LateCheckout,
}

#[model]
pub struct ServiceItem {
    pub id: u64,
    pub code: String,
    pub name: String,
    pub category: ServiceCategory,
    pub unit_price: Decimal,
    #[default]
    pub is_taxable: bool,
    #[default]
    pub is_active: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

pub struct ServiceItemPolicy;

#[policy]
impl ServiceItemPolicy {
    pub fn view_any(user: &User) -> bool {
        user.can_manage_front_desk()
    }

    pub fn manage(user: &User) -> bool {
        user.is_admin()
    }
}

#[factory(ServiceItem)]
pub struct ServiceItemFactory;

impl ServiceItemFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<ServiceItem> {
        create!(ServiceItem {
            code: format!("SVC{}", fake.unique().number(100_i32..=999_i32)),
            name: "In-Room Dining Breakfast",
            category: ServiceCategory::Fnb,
            unit_price: "28.00".parse::<Decimal>().unwrap(),
            is_taxable: true,
            is_active: true,
        })
    }
}

use laravel::auth::policy;
use laravel::db::Json;
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::{Timestamp, civil::Date};
use serde::{Deserialize, Serialize};

use crate::models::{RoomType, User};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum RateRuleType {
    Weekend,
    Seasonal,
    Promo,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum AdjustmentType {
    Percentage,
    Fixed,
}

#[model]
pub struct RatePlan {
    pub id: u64,
    pub room_type_id: Option<u64>,
    pub name: String,
    pub rule_type: RateRuleType,
    pub promo_code: Option<String>,
    pub adjustment_type: AdjustmentType,
    pub adjustment_value: Decimal,
    pub start_date: Option<Date>,
    pub end_date: Option<Date>,
    #[default]
    pub days_of_week: Json<Vec<u8>>,
    #[default]
    pub is_active: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub room_type: BelongsTo<Option<RoomType>>,
}

pub struct RatePlanPolicy;

#[policy]
impl RatePlanPolicy {
    pub fn view_any(user: &User) -> bool {
        user.can_manage_front_desk()
    }

    pub fn manage(user: &User) -> bool {
        user.is_admin()
    }
}

#[factory(RatePlan)]
pub struct RatePlanFactory;

impl RatePlanFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<RatePlan> {
        create!(RatePlan {
            name: format!("Seasonal Rate {}", fake.number(1_i32..=99_i32)),
            rule_type: RateRuleType::Seasonal,
            adjustment_type: AdjustmentType::Percentage,
            adjustment_value: "15.00".parse::<Decimal>().unwrap(),
            days_of_week: Json(vec![]),
            is_active: true,
        })
    }
}

use laravel::auth::policy;
use laravel::model::{BelongsTo, Faker, HasMany, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{Reservation, User};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum IdType {
    Ktp,
    Passport,
    DriverLicense,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum VipTier {
    Standard,
    Silver,
    Gold,
    Platinum,
}

#[model]
pub struct Guest {
    pub id: u64,
    pub user_id: Option<u64>,
    pub full_name: String,
    pub email: String,
    pub phone: String,
    #[default]
    pub id_type: IdType,
    pub id_number: Option<String>,
    #[default]
    pub nationality: String,
    #[default]
    pub vip_tier: VipTier,
    pub preferences_notes: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<Option<User>>,
    #[has_many]
    pub reservations: HasMany<Reservation>,
}

pub struct GuestPolicy;

#[policy]
impl GuestPolicy {
    pub fn view_any(user: &User) -> bool {
        user.can_manage_front_desk()
    }

    pub fn view(user: &User, guest: &Guest) -> bool {
        user.can_manage_front_desk() || guest.user_id == Some(user.id)
    }

    pub fn create(user: &User) -> bool {
        user.can_manage_front_desk()
    }

    pub fn update(user: &User) -> bool {
        user.can_manage_front_desk()
    }
}

#[factory(Guest)]
pub struct GuestFactory;

impl GuestFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Guest> {
        create!(Guest {
            full_name: fake.name(),
            email: fake.unique().email(),
            phone: "+62 811-9001-2233".to_owned(),
            id_type: IdType::Passport,
            nationality: "Indonesia".to_owned(),
            vip_tier: VipTier::Standard,
        })
    }
}

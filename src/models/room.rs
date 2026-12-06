use laravel::auth::policy;
use laravel::model::{BelongsTo, Faker, HasMany, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{HousekeepingTask, RoomType, User};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum RoomStatus {
    Available,
    Occupied,
    Dirty,
    Cleaning,
    Maintenance,
}

#[model]
pub struct Room {
    pub id: u64,
    pub room_type_id: u64,
    pub room_number: String,
    pub floor: i32,
    #[default]
    pub status: RoomStatus,
    pub housekeeping_notes: Option<String>,
    #[default]
    pub is_active: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub room_type: BelongsTo<RoomType>,
    #[has_many]
    pub housekeeping_tasks: HasMany<HousekeepingTask>,
}

pub struct RoomPolicy;

#[policy]
impl RoomPolicy {
    pub fn view_any(user: &User) -> bool {
        user.is_staff()
    }

    pub fn create(user: &User) -> bool {
        user.is_admin()
    }

    pub fn update(user: &User) -> bool {
        user.is_admin()
    }

    pub fn update_status(user: &User) -> bool {
        user.can_manage_housekeeping()
    }
}

#[factory(Room)]
pub struct RoomFactory;

impl RoomFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Room> {
        create!(Room {
            room_type: RoomType::factory(),
            room_number: format!("{}", fake.unique().number(200_i32..=899_i32)),
            floor: 2,
            status: RoomStatus::Available,
            is_active: true,
        })
    }
}

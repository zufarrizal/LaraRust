use laravel::auth::policy;
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{Reservation, Room, User};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum HousekeepingTaskType {
    CheckoutClean,
    StayoverRefresh,
    DeepClean,
    MaintenanceCheck,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum TaskPriority {
    Low,
    Normal,
    High,
    Urgent,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum HousekeepingStatus {
    Pending,
    InProgress,
    Inspected,
    Completed,
}

#[model]
pub struct HousekeepingTask {
    pub id: u64,
    pub room_id: u64,
    pub reservation_id: Option<u64>,
    pub assigned_to_user_id: Option<u64>,
    pub task_type: HousekeepingTaskType,
    #[default]
    pub priority: TaskPriority,
    #[default]
    pub status: HousekeepingStatus,
    pub notes: Option<String>,
    pub started_at: Option<Timestamp>,
    pub completed_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub room: BelongsTo<Room>,
    #[belongs_to]
    pub reservation: BelongsTo<Option<Reservation>>,
    #[belongs_to(foreign_key = "assigned_to_user_id")]
    pub assigned_to: BelongsTo<Option<User>>,
}

pub struct HousekeepingTaskPolicy;

#[policy]
impl HousekeepingTaskPolicy {
    pub fn view_any(user: &User) -> bool {
        user.can_manage_housekeeping()
    }

    pub fn create(user: &User) -> bool {
        user.can_manage_front_desk()
    }

    pub fn update_status(user: &User) -> bool {
        user.can_manage_housekeeping()
    }
}

#[factory(HousekeepingTask)]
pub struct HousekeepingTaskFactory;

impl HousekeepingTaskFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<HousekeepingTask> {
        create!(HousekeepingTask {
            room: Room::factory(),
            task_type: HousekeepingTaskType::CheckoutClean,
            priority: TaskPriority::High,
            status: HousekeepingStatus::Pending,
        })
    }
}

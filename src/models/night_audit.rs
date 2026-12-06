use laravel::auth::policy;
use laravel::model::{BelongsTo, model};
use laravel::numeric::Decimal;
use laravel::time::{Timestamp, civil::Date};

use crate::models::User;

#[model]
pub struct NightAudit {
    pub id: u64,
    pub audit_date: Date,
    pub rooms_available: i32,
    pub rooms_occupied: i32,
    pub occupancy_rate: Decimal,
    pub adr: Decimal,
    pub revpar: Decimal,
    pub room_revenue: Decimal,
    pub extra_revenue: Decimal,
    pub total_payments_collected: Decimal,
    #[default]
    pub unsettled_departures_count: i32,
    pub closed_by_user_id: Option<u64>,
    #[default]
    pub closed_at: Timestamp,

    #[belongs_to(foreign_key = "closed_by_user_id")]
    pub closed_by: BelongsTo<Option<User>>,
}

pub struct NightAuditPolicy;

#[policy]
impl NightAuditPolicy {
    pub fn view_any(user: &User) -> bool {
        user.can_manage_front_desk()
    }

    pub fn run_audit(user: &User) -> bool {
        user.is_admin()
    }
}

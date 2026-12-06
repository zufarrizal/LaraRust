use laravel::inertia::{self, Page, props};
use serde::Serialize;

use crate::actions::analytics::{compute_dashboard_metrics, revenue_trend};
use crate::actions::folios::compute_folio_summary;
use crate::models::{HousekeepingStatus, HousekeepingTask, Reservation, ReservationStatus, Room, RoomStatus};

#[derive(Serialize)]
struct QueueReservation {
    id: u64,
    booking_code: String,
    status: ReservationStatus,
    check_in_date: laravel::time::civil::Date,
    check_out_date: laravel::time::civil::Date,
    guest_name: String,
    guest_vip: crate::models::VipTier,
    room_type_id: u64,
    room_type_name: String,
    room_id: Option<u64>,
    room_number: Option<String>,
    balance_due: laravel::numeric::Decimal,
}

#[derive(Serialize)]
struct QueueHousekeeping {
    id: u64,
    room_number: String,
    room_type_name: String,
    task_type: crate::models::HousekeepingTaskType,
    priority: crate::models::TaskPriority,
    status: HousekeepingStatus,
    assignee_name: Option<String>,
}

async fn map_queue_rows(rows: Vec<Reservation>) -> laravel::Result<Vec<QueueReservation>> {
    let mut out = Vec::with_capacity(rows.len());
    for res in rows {
        let folio = compute_folio_summary(res.id).await?;
        let guest = &*res.guest;
        let rt = &*res.room_type;
        let room = res.room.as_ref();
        out.push(QueueReservation {
            id: res.id,
            booking_code: res.booking_code,
            status: res.status,
            check_in_date: res.check_in_date,
            check_out_date: res.check_out_date,
            guest_name: guest.full_name.clone(),
            guest_vip: guest.vip_tier,
            room_type_id: res.room_type_id,
            room_type_name: rt.name.clone(),
            room_id: res.room_id,
            room_number: room.map(|r| r.room_number.clone()),
            balance_due: folio.balance_due,
        });
    }
    Ok(out)
}

pub async fn index() -> laravel::Result<Page> {
    let today = laravel::time::today();
    let metrics = compute_dashboard_metrics().await?;
    let trend = revenue_trend(7).await?;

    let arrival_rows = Reservation::query()
        .filter(Reservation::status.is_in([ReservationStatus::Pending, ReservationStatus::Confirmed]))
        .filter(Reservation::check_in_date.le(today))
        .with((Reservation::guest, Reservation::room_type, Reservation::room))
        .order_by(Reservation::check_in_date.asc())
        .limit(12)
        .get()
        .await?;

    let departure_rows = Reservation::query()
        .filter(Reservation::status.eq(ReservationStatus::CheckedIn))
        .filter(Reservation::check_out_date.le(today))
        .with((Reservation::guest, Reservation::room_type, Reservation::room))
        .order_by(Reservation::check_out_date.asc())
        .limit(12)
        .get()
        .await?;

    let in_house_rows = Reservation::query()
        .filter(Reservation::status.eq(ReservationStatus::CheckedIn))
        .with((Reservation::guest, Reservation::room_type, Reservation::room))
        .order_by(Reservation::check_out_date.asc())
        .limit(12)
        .get()
        .await?;

    let arrivals = map_queue_rows(arrival_rows).await?;
    let departures = map_queue_rows(departure_rows).await?;
    let in_house = map_queue_rows(in_house_rows).await?;

    let clean_rooms = Room::query()
        .filter(Room::is_active.eq(true))
        .filter(Room::status.eq(RoomStatus::Available))
        .order_by(Room::room_number.asc())
        .get()
        .await?;

    let hk_rows = HousekeepingTask::query()
        .filter(HousekeepingTask::status.is_in([HousekeepingStatus::Pending, HousekeepingStatus::InProgress]))
        .with((HousekeepingTask::room, HousekeepingTask::assigned_to))
        .order_by(HousekeepingTask::id.desc())
        .limit(8)
        .get()
        .await?;

    let mut housekeeping_queue = Vec::with_capacity(hk_rows.len());
    for task in hk_rows {
        let room_num = task.room.room_number.clone();
        let rt_name = crate::models::RoomType::find(task.room.room_type_id)
            .await?
            .map(|rt| rt.name)
            .unwrap_or_default();
        let assignee_name = task.assigned_to.as_ref().map(|u| u.name.clone());

        housekeeping_queue.push(QueueHousekeeping {
            id: task.id,
            room_number: room_num,
            room_type_name: rt_name,
            task_type: task.task_type,
            priority: task.priority,
            status: task.status,
            assignee_name,
        });
    }

    Ok(inertia::render(
        "Admin/Dashboard",
        props! {
            metrics,
            trend,
            arrivals,
            departures,
            inHouse => in_house,
            cleanRooms => clean_rooms,
            housekeepingQueue => housekeeping_queue,
        },
    ))
}

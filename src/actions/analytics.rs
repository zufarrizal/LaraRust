use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::time::civil::Date;
use laravel::validation::invalid;
use serde::Serialize;

use crate::actions::folios::compute_folio_summary;
use crate::models::{
    FolioItem, FolioItemType, NightAudit, Payment, PaymentType, Reservation, ReservationStatus, Room, RoomStatus, User,
};

#[derive(Clone, Debug, Serialize)]
pub struct DashboardMetrics {
    pub total_rooms: i64,
    pub sellable_rooms: i64,
    pub occupied_rooms: i64,
    pub available_rooms: i64,
    pub dirty_rooms: i64,
    pub maintenance_rooms: i64,
    pub occupancy_rate: String,
    pub adr: String,
    pub revpar: String,
    pub todays_arrivals: i64,
    pub todays_departures: i64,
    pub in_house_count: i64,
    pub pending_housekeeping: i64,
    pub todays_revenue: String,
}

#[derive(Clone, Debug, Serialize)]
pub struct AuditTrendPoint {
    pub date: String,
    pub occupancy_rate: f64,
    pub room_revenue: f64,
    pub extra_revenue: f64,
    pub adr: f64,
    pub revpar: f64,
}

fn dec(value: &str) -> Decimal {
    value.parse().expect("valid decimal constant")
}

pub async fn compute_dashboard_metrics() -> laravel::Result<DashboardMetrics> {
    let today = laravel::time::today();
    let rooms = Room::query().filter(Room::is_active.eq(true)).get().await?;

    let total_rooms = rooms.len() as i64;
    let maintenance_rooms = rooms.iter().filter(|r| r.status == RoomStatus::Maintenance).count() as i64;
    let sellable_rooms = (total_rooms - maintenance_rooms).max(0);
    let occupied_rooms = rooms.iter().filter(|r| r.status == RoomStatus::Occupied).count() as i64;
    let available_rooms = rooms.iter().filter(|r| r.status == RoomStatus::Available).count() as i64;
    let dirty_rooms = rooms
        .iter()
        .filter(|r| matches!(r.status, RoomStatus::Dirty | RoomStatus::Cleaning))
        .count() as i64;

    let occupancy_rate = if sellable_rooms > 0 {
        (Decimal::from(occupied_rooms) * dec("100.00") / Decimal::from(sellable_rooms)).round(2)
    } else {
        dec("0.00")
    };

    let in_house = Reservation::query()
        .filter(Reservation::status.eq(ReservationStatus::CheckedIn))
        .get()
        .await?;

    let in_house_count = in_house.len() as i64;
    let todays_arrivals = Reservation::query()
        .filter(Reservation::status.is_in([ReservationStatus::Pending, ReservationStatus::Confirmed]))
        .filter(Reservation::check_in_date.eq(today))
        .count()
        .await? as i64;

    let todays_departures = Reservation::query()
        .filter(Reservation::status.eq(ReservationStatus::CheckedIn))
        .filter(Reservation::check_out_date.eq(today))
        .count()
        .await? as i64;

    let pending_housekeeping = crate::models::HousekeepingTask::query()
        .filter(crate::models::HousekeepingTask::status.is_in([
            crate::models::HousekeepingStatus::Pending,
            crate::models::HousekeepingStatus::InProgress,
        ]))
        .count()
        .await? as i64;

    let mut nightly_room_rev = dec("0.00");
    for res in &in_house {
        nightly_room_rev = (&nightly_room_rev + &res.nightly_rate_snapshot).round(2);
    }

    let adr = if occupied_rooms > 0 {
        (&nightly_room_rev / Decimal::from(occupied_rooms)).round(2)
    } else {
        dec("0.00")
    };

    let revpar = if sellable_rooms > 0 {
        (&nightly_room_rev / Decimal::from(sellable_rooms)).round(2)
    } else {
        dec("0.00")
    };

    Ok(DashboardMetrics {
        total_rooms,
        sellable_rooms,
        occupied_rooms,
        available_rooms,
        dirty_rooms,
        maintenance_rooms,
        occupancy_rate: occupancy_rate.with_scale(2).to_string(),
        adr: adr.with_scale(2).to_string(),
        revpar: revpar.with_scale(2).to_string(),
        todays_arrivals,
        todays_departures,
        in_house_count,
        pending_housekeeping,
        todays_revenue: nightly_room_rev.with_scale(2).to_string(),
    })
}

pub async fn revenue_trend(limit: u64) -> laravel::Result<Vec<AuditTrendPoint>> {
    let mut audits = NightAudit::query()
        .order_by(NightAudit::audit_date.desc())
        .limit(limit)
        .get()
        .await?;

    audits.reverse();

    Ok(audits
        .into_iter()
        .map(|a| AuditTrendPoint {
            date: a.audit_date.to_string(),
            occupancy_rate: a.occupancy_rate.to_f64().unwrap_or(0.0),
            room_revenue: a.room_revenue.to_f64().unwrap_or(0.0),
            extra_revenue: a.extra_revenue.to_f64().unwrap_or(0.0),
            adr: a.adr.to_f64().unwrap_or(0.0),
            revpar: a.revpar.to_f64().unwrap_or(0.0),
        })
        .collect())
}

pub async fn run_night_audit(audit_date: Date, actor: &User) -> laravel::Result<NightAudit> {
    if NightAudit::query()
        .filter(NightAudit::audit_date.eq(audit_date))
        .exists()
        .await?
    {
        invalid!(audit_date => "Night audit has already been closed for this date.");
    }

    let rooms = Room::query().filter(Room::is_active.eq(true)).get().await?;
    let sellable_rooms = rooms.iter().filter(|r| r.status != RoomStatus::Maintenance).count() as i32;
    let occupied_rooms = rooms.iter().filter(|r| r.status == RoomStatus::Occupied).count() as i32;

    let occupancy_rate = if sellable_rooms > 0 {
        (Decimal::from(occupied_rooms) * dec("100.00") / Decimal::from(sellable_rooms)).round(2)
    } else {
        dec("0.00")
    };

    let in_house = Reservation::query()
        .filter(Reservation::status.eq(ReservationStatus::CheckedIn))
        .get()
        .await?;

    let mut room_revenue = dec("0.00");
    for res in &in_house {
        room_revenue = (&room_revenue + &res.nightly_rate_snapshot).round(2);
    }

    let extras = FolioItem::query()
        .filter(FolioItem::posted_date.eq(audit_date))
        .filter(FolioItem::is_voided.eq(false))
        .filter(FolioItem::item_type.eq(FolioItemType::ExtraService))
        .get()
        .await?;

    let mut extra_revenue = dec("0.00");
    for item in &extras {
        extra_revenue = (&extra_revenue + &item.total_amount).round(2);
    }

    let payments = Payment::all().await?;
    let mut total_payments_collected = dec("0.00");
    for p in payments {
        if p.payment_type != PaymentType::Refund {
            total_payments_collected = (&total_payments_collected + &p.amount).round(2);
        }
    }

    let departures = Reservation::query()
        .filter(Reservation::status.eq(ReservationStatus::CheckedIn))
        .filter(Reservation::check_out_date.le(audit_date))
        .get()
        .await?;

    let mut unsettled_departures_count = 0_i32;
    for dep in departures {
        let folio = compute_folio_summary(dep.id).await?;
        if folio.balance_due > dec("0.00") {
            unsettled_departures_count += 1;
        }
    }

    let adr = if occupied_rooms > 0 {
        (&room_revenue / Decimal::from(occupied_rooms)).round(2)
    } else {
        dec("0.00")
    };

    let revpar = if sellable_rooms > 0 {
        (&room_revenue / Decimal::from(sellable_rooms)).round(2)
    } else {
        dec("0.00")
    };

    create!(NightAudit {
        audit_date: audit_date,
        rooms_available: sellable_rooms,
        rooms_occupied: occupied_rooms,
        occupancy_rate: occupancy_rate,
        adr: adr,
        revpar: revpar,
        room_revenue: room_revenue,
        extra_revenue: extra_revenue,
        total_payments_collected: total_payments_collected,
        unsettled_departures_count: unsettled_departures_count,
        closed_by: actor,
        closed_at: laravel::now().timestamp(),
    })
    .await
}

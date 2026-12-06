use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::civil::Date;
use serde::Serialize;

use crate::actions::analytics::{compute_dashboard_metrics, run_night_audit};
use crate::actions::folios::compute_folio_summary;
use crate::models::{NightAudit, NightAuditPolicy, Reservation, ReservationStatus, User};

#[derive(Serialize)]
struct NightAuditRow {
    id: u64,
    audit_date: Date,
    rooms_available: i32,
    rooms_occupied: i32,
    occupancy_rate: laravel::numeric::Decimal,
    adr: laravel::numeric::Decimal,
    revpar: laravel::numeric::Decimal,
    room_revenue: laravel::numeric::Decimal,
    extra_revenue: laravel::numeric::Decimal,
    total_payments_collected: laravel::numeric::Decimal,
    unsettled_departures_count: i32,
    closed_by_name: Option<String>,
    closed_at: laravel::time::Timestamp,
}

#[laravel::input]
#[validate(authenticated)]
pub struct RunAuditInput {
    pub audit_date: Option<Date>,
}

pub async fn index() -> laravel::Result<Page> {
    let today = laravel::time::today();
    let metrics = compute_dashboard_metrics().await?;

    let rows = NightAudit::query()
        .with(NightAudit::closed_by)
        .order_by(NightAudit::audit_date.desc())
        .get()
        .await?;

    let already_closed_today = rows.iter().any(|r| r.audit_date == today);

    let audits: Vec<NightAuditRow> = rows
        .into_iter()
        .map(|a| NightAuditRow {
            id: a.id,
            audit_date: a.audit_date,
            rooms_available: a.rooms_available,
            rooms_occupied: a.rooms_occupied,
            occupancy_rate: a.occupancy_rate,
            adr: a.adr,
            revpar: a.revpar,
            room_revenue: a.room_revenue,
            extra_revenue: a.extra_revenue,
            total_payments_collected: a.total_payments_collected,
            unsettled_departures_count: a.unsettled_departures_count,
            closed_by_name: a.closed_by.as_ref().map(|u| u.name.clone()),
            closed_at: a.closed_at,
        })
        .collect();

    let departures = Reservation::query()
        .filter(Reservation::status.eq(ReservationStatus::CheckedIn))
        .filter(Reservation::check_out_date.le(today))
        .get()
        .await?;

    let zero: laravel::numeric::Decimal = "0.00".parse().unwrap();
    let mut unsettled_departures = 0_i32;
    for dep in departures {
        let folio = compute_folio_summary(dep.id).await?;
        if folio.balance_due > zero {
            unsettled_departures += 1;
        }
    }

    Ok(inertia::render(
        "Admin/NightAudit/Index",
        props! {
            today => today.to_string(),
            alreadyClosedToday => already_closed_today,
            unsettledDepartures => unsettled_departures,
            metrics,
            audits,
        },
    ))
}

pub async fn store(
    Authenticated(actor): Authenticated<User>,
    Valid(input): Valid<RunAuditInput>,
) -> laravel::Result<Redirect> {
    actor.authorize(NightAuditPolicy::run_audit, ()).await?;

    let target_date = input.audit_date.unwrap_or_else(laravel::time::today);
    let audit = run_night_audit(target_date, &actor).await?;

    inertia::flash(
        "toast",
        format!("Night audit for {} closed successfully.", audit.audit_date),
    )?;
    Ok(Redirect::back())
}

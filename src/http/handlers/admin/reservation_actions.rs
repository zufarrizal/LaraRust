use laravel::inertia;
use laravel::prelude::*;

use crate::actions::reservations::{
    check_in as do_check_in, check_out as do_check_out, move_room as do_move_room, transition_status,
};
use crate::models::{Reservation, ReservationStatus, User};

#[laravel::input]
#[validate(authenticated)]
pub struct CheckInInput {
    pub room_id: Option<u64>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct MoveRoomInput {
    #[validate(required)]
    pub room_id: u64,
    #[validate(max_length(255))]
    pub reason: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct ReasonInput {
    #[validate(max_length(255))]
    pub reason: Option<String>,
}

pub async fn check_in(
    Authenticated(actor): Authenticated<User>,
    reservation: Reservation,
    Valid(input): Valid<CheckInInput>,
) -> laravel::Result<Redirect> {
    let updated = do_check_in(reservation, input.room_id, &actor).await?;
    inertia::flash("toast", format!("Guest checked in for {}.", updated.booking_code))?;
    Ok(Redirect::back())
}

pub async fn check_out(
    Authenticated(actor): Authenticated<User>,
    reservation: Reservation,
) -> laravel::Result<Redirect> {
    let updated = do_check_out(reservation, &actor).await?;
    inertia::flash(
        "toast",
        format!(
            "Checked out {} and dispatched housekeeping turnover.",
            updated.booking_code
        ),
    )?;
    Ok(Redirect::back())
}

pub async fn move_room(
    Authenticated(actor): Authenticated<User>,
    reservation: Reservation,
    Valid(input): Valid<MoveRoomInput>,
) -> laravel::Result<Redirect> {
    let updated = do_move_room(reservation, input.room_id, &actor, input.reason.as_deref()).await?;
    inertia::flash(
        "toast",
        format!("Room assignment updated for {}.", updated.booking_code),
    )?;
    Ok(Redirect::back())
}

pub async fn cancel(
    Authenticated(actor): Authenticated<User>,
    reservation: Reservation,
    Valid(input): Valid<ReasonInput>,
) -> laravel::Result<Redirect> {
    let updated = transition_status(
        reservation,
        ReservationStatus::Cancelled,
        &actor,
        input.reason.as_deref(),
    )
    .await?;
    inertia::flash("toast", format!("Reservation {} cancelled.", updated.booking_code))?;
    Ok(Redirect::back())
}

pub async fn no_show(
    Authenticated(actor): Authenticated<User>,
    reservation: Reservation,
    Valid(input): Valid<ReasonInput>,
) -> laravel::Result<Redirect> {
    let updated = transition_status(reservation, ReservationStatus::NoShow, &actor, input.reason.as_deref()).await?;
    inertia::flash(
        "toast",
        format!("Reservation {} marked as No-Show.", updated.booking_code),
    )?;
    Ok(Redirect::back())
}

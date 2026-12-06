use laravel::db;
use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::time::civil::Date;
use laravel::validation::invalid;

use crate::actions::folios::compute_folio_summary;
use crate::actions::pricing::{available_rooms_for_type, calculate_quote};
use crate::models::{
    FolioItem, FolioItemType, Guest, HousekeepingStatus, HousekeepingTask, HousekeepingTaskType, Reservation,
    ReservationSource, ReservationStatus, ReservationStatusLog, Room, RoomStatus, RoomType, TaskPriority, User,
};

pub struct NewReservationRequest<'a> {
    pub guest: &'a Guest,
    pub room_type: &'a RoomType,
    pub preferred_room_id: Option<u64>,
    pub check_in_date: Date,
    pub check_out_date: Date,
    pub adults: i32,
    pub children: i32,
    pub promo_code: Option<&'a str>,
    pub source: ReservationSource,
    pub special_requests: Option<&'a str>,
    pub actor: Option<&'a User>,
}

fn status_name(status: ReservationStatus) -> &'static str {
    match status {
        ReservationStatus::Pending => "pending",
        ReservationStatus::Confirmed => "confirmed",
        ReservationStatus::CheckedIn => "checked_in",
        ReservationStatus::CheckedOut => "checked_out",
        ReservationStatus::Cancelled => "cancelled",
        ReservationStatus::NoShow => "no_show",
    }
}

pub async fn create_reservation(req: NewReservationRequest<'_>) -> laravel::Result<Reservation> {
    if req.adults < 1 || req.adults > req.room_type.max_adults {
        invalid!(adults => "Guest count exceeds room type adult capacity.");
    }
    if req.children < 0 || req.children > req.room_type.max_children {
        invalid!(children => "Children count exceeds room type capacity.");
    }

    let quote = calculate_quote(req.room_type, req.check_in_date, req.check_out_date, req.promo_code).await?;

    db::transaction(async |_| {
        let free_rooms = available_rooms_for_type(req.room_type.id, req.check_in_date, req.check_out_date).await?;

        if free_rooms.is_empty() {
            invalid!(room_type_id => "No rooms of this category are available for the selected dates.");
        }

        let chosen_room: Option<Room> = if let Some(room_id) = req.preferred_room_id {
            match free_rooms.into_iter().find(|r| r.id == room_id) {
                Some(r) => Some(r),
                None => invalid!(room_id => "Selected room is not available for these dates."),
            }
        } else {
            free_rooms.into_iter().next()
        };

        let existing_count = Reservation::query().count().await?;
        let seq = existing_count + 1001;
        let booking_code = format!("AUR-{}-{seq}", laravel::now().year());

        let reservation = create!(Reservation {
            booking_code: booking_code,
            guest: req.guest,
            room_type: req.room_type,
            room_id: chosen_room.as_ref().map(|r| r.id),
            rate_plan_id: quote.rate_plan_id,
            source: req.source,
            status: ReservationStatus::Confirmed,
            check_in_date: req.check_in_date,
            check_out_date: req.check_out_date,
            adults: req.adults,
            children: req.children,
            nightly_rate_snapshot: quote.average_nightly_rate.clone(),
            subtotal_amount: quote.subtotal,
            discount_amount: quote.discount_amount,
            service_charge_amount: quote.service_charge_amount.clone(),
            tax_amount: quote.tax_amount.clone(),
            total_amount: quote.total_amount.clone(),
            special_requests: req
                .special_requests
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(str::to_owned),
            created_by_user_id: req.actor.map(|u| u.id),
        })
        .await?;

        let tax_and_service = (&quote.service_charge_amount + &quote.tax_amount).round(2);
        let desc = if let Some(ref code) = quote.promo_applied {
            format!(
                "{} ({} nights, {} applied)",
                req.room_type.name, quote.nights_count, code
            )
        } else {
            format!("{} ({} nights)", req.room_type.name, quote.nights_count)
        };

        create!(FolioItem {
            reservation: &reservation,
            item_type: FolioItemType::RoomCharge,
            description: desc,
            quantity: quote.nights_count as i32,
            unit_price: quote.average_nightly_rate,
            tax_amount: tax_and_service,
            total_amount: quote.total_amount,
            posted_date: req.check_in_date,
            posted_by_user_id: req.actor.map(|u| u.id),
            is_voided: false,
        })
        .await?;

        create!(ReservationStatusLog {
            reservation: &reservation,
            from_status: None,
            to_status: "confirmed".to_owned(),
            changed_by_user_id: req.actor.map(|u| u.id),
            reason: Some("Reservation created".to_owned()),
        })
        .await?;

        Ok(reservation)
    })
    .await
}

pub async fn check_in(
    mut reservation: Reservation,
    room_id: Option<u64>,
    actor: &User,
) -> laravel::Result<Reservation> {
    if !matches!(
        reservation.status,
        ReservationStatus::Pending | ReservationStatus::Confirmed
    ) {
        invalid!(status => "Only pending or confirmed reservations can check in.");
    }

    let target_room_id = room_id.or(reservation.room_id);
    let Some(target_id) = target_room_id else {
        invalid!(room_id => "Assign a room before checking in this guest.");
    };

    db::transaction(async |_| {
        let mut room = Room::find_or_fail(target_id).await?;
        if room.room_type_id != reservation.room_type_id {
            invalid!(room_id => "Assigned room does not match the reservation's room type.");
        }
        if room.status != RoomStatus::Available {
            invalid!(room_id => "Room must be clean and available before check-in.");
        }

        let prev_status = status_name(reservation.status);

        update!(room {
            status: RoomStatus::Occupied,
        })
        .await?;

        update!(reservation {
            room_id: Some(room.id),
            status: ReservationStatus::CheckedIn,
            actual_checked_in_at: Some(laravel::now().timestamp()),
        })
        .await?;

        create!(ReservationStatusLog {
            reservation: &reservation,
            from_status: Some(prev_status.to_owned()),
            to_status: "checked_in".to_owned(),
            changed_by_user_id: Some(actor.id),
            reason: Some(format!("Checked into room {}", room.room_number)),
        })
        .await?;

        Ok(reservation)
    })
    .await
}

pub async fn move_room(
    mut reservation: Reservation,
    new_room_id: u64,
    actor: &User,
    reason: Option<&str>,
) -> laravel::Result<Reservation> {
    if reservation.status != ReservationStatus::CheckedIn {
        invalid!(status => "Room moves are only allowed for in-house checked-in reservations.");
    }

    db::transaction(async |_| {
        let mut new_room = Room::find_or_fail(new_room_id).await?;
        if new_room.status != RoomStatus::Available {
            invalid!(room_id => "Destination room must be clean and available.");
        }

        if let Some(old_id) = reservation.room_id
            && let Some(mut old_room) = Room::find(old_id).await?
        {
            update!(old_room {
                status: RoomStatus::Dirty,
            })
            .await?;

            create!(HousekeepingTask {
                room: &old_room,
                reservation: &reservation,
                task_type: HousekeepingTaskType::CheckoutClean,
                priority: TaskPriority::High,
                status: HousekeepingStatus::Pending,
                notes: Some("Guest relocated; room turnover required".to_owned()),
            })
            .await?;
        }

        update!(new_room {
            status: RoomStatus::Occupied,
        })
        .await?;

        update!(reservation {
            room_id: Some(new_room.id),
            room_type_id: new_room.room_type_id,
        })
        .await?;

        create!(ReservationStatusLog {
            reservation: &reservation,
            from_status: Some("checked_in".to_owned()),
            to_status: "checked_in".to_owned(),
            changed_by_user_id: Some(actor.id),
            reason: Some(
                reason
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .map(|s| format!("Moved to room {}: {s}", new_room.room_number))
                    .unwrap_or_else(|| format!("Moved to room {}", new_room.room_number)),
            ),
        })
        .await?;

        Ok(reservation)
    })
    .await
}

pub async fn check_out(mut reservation: Reservation, actor: &User) -> laravel::Result<Reservation> {
    if reservation.status != ReservationStatus::CheckedIn {
        invalid!(status => "Only checked-in reservations can check out.");
    }

    let summary = compute_folio_summary(reservation.id).await?;
    let zero: Decimal = "0.00".parse().unwrap();
    if summary.balance_due > zero {
        invalid!(balance_due => format!(
            "Outstanding folio balance of ${} must be settled before check-out.",
            summary.balance_due
        ));
    }

    db::transaction(async |_| {
        update!(reservation {
            status: ReservationStatus::CheckedOut,
            actual_checked_out_at: Some(laravel::now().timestamp()),
        })
        .await?;

        if let Some(room_id) = reservation.room_id
            && let Some(mut room) = Room::find(room_id).await?
        {
            update!(room {
                status: RoomStatus::Dirty,
            })
            .await?;

            let today = laravel::time::today();
            let has_arrival_today = Reservation::query()
                .filter(Reservation::room_type_id.eq(room.room_type_id))
                .filter(Reservation::status.is_in([ReservationStatus::Pending, ReservationStatus::Confirmed]))
                .filter(Reservation::check_in_date.eq(today))
                .exists()
                .await?;

            let priority = if has_arrival_today {
                TaskPriority::Urgent
            } else {
                TaskPriority::High
            };

            create!(HousekeepingTask {
                room: &room,
                reservation: &reservation,
                task_type: HousekeepingTaskType::CheckoutClean,
                priority: priority,
                status: HousekeepingStatus::Pending,
                notes: Some(format!("Auto-dispatched on check-out of {}", reservation.booking_code)),
            })
            .await?;
        }

        create!(ReservationStatusLog {
            reservation: &reservation,
            from_status: Some("checked_in".to_owned()),
            to_status: "checked_out".to_owned(),
            changed_by_user_id: Some(actor.id),
            reason: Some("Guest checked out and folio settled".to_owned()),
        })
        .await?;

        Ok(reservation)
    })
    .await
}

pub async fn transition_status(
    mut reservation: Reservation,
    target_status: ReservationStatus,
    actor: &User,
    reason: Option<&str>,
) -> laravel::Result<Reservation> {
    let allowed = matches!(
        (reservation.status, target_status),
        (ReservationStatus::Pending, ReservationStatus::Confirmed)
            | (ReservationStatus::Pending, ReservationStatus::Cancelled)
            | (ReservationStatus::Confirmed, ReservationStatus::Cancelled)
            | (ReservationStatus::Confirmed, ReservationStatus::NoShow)
    );

    if !allowed {
        invalid!(status => "This reservation status transition is not permitted.");
    }

    let from_label = status_name(reservation.status);
    let to_label = status_name(target_status);

    db::transaction(async |_| {
        update!(reservation { status: target_status }).await?;

        create!(ReservationStatusLog {
            reservation: &reservation,
            from_status: Some(from_label.to_owned()),
            to_status: to_label.to_owned(),
            changed_by_user_id: Some(actor.id),
            reason: reason.map(str::trim).filter(|s| !s.is_empty()).map(str::to_owned),
        })
        .await?;

        Ok(reservation)
    })
    .await
}

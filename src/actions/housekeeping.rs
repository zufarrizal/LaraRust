use laravel::db;
use laravel::model::update;
use laravel::validation::invalid;

use crate::models::{HousekeepingStatus, HousekeepingTask, Room, RoomStatus, User};

pub async fn transition_task(
    mut task: HousekeepingTask,
    target_status: HousekeepingStatus,
    assignee_id: Option<u64>,
    notes: Option<&str>,
) -> laravel::Result<HousekeepingTask> {
    let valid = matches!(
        (task.status, target_status),
        (HousekeepingStatus::Pending, HousekeepingStatus::InProgress)
            | (HousekeepingStatus::Pending, HousekeepingStatus::Completed)
            | (HousekeepingStatus::InProgress, HousekeepingStatus::Inspected)
            | (HousekeepingStatus::InProgress, HousekeepingStatus::Completed)
            | (HousekeepingStatus::Inspected, HousekeepingStatus::Completed)
    ) || task.status == target_status;

    if !valid {
        invalid!(status => "Invalid housekeeping task status transition.");
    }

    db::transaction(async |_| {
        let now = laravel::now().timestamp();
        let started_at = match target_status {
            HousekeepingStatus::InProgress if task.started_at.is_none() => Some(now),
            _ => task.started_at,
        };
        let completed_at = match target_status {
            HousekeepingStatus::Inspected | HousekeepingStatus::Completed => Some(now),
            _ => task.completed_at,
        };

        let merged_notes = notes
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_owned)
            .or_else(|| task.notes.clone());

        update!(task {
            status: target_status,
            assigned_to_user_id: assignee_id.or(task.assigned_to_user_id),
            notes: merged_notes,
            started_at: started_at,
            completed_at: completed_at,
        })
        .await?;

        if let Some(mut room) = Room::find(task.room_id).await? {
            let next_room_status = match target_status {
                HousekeepingStatus::Pending => room.status,
                HousekeepingStatus::InProgress => {
                    if room.status != RoomStatus::Occupied {
                        RoomStatus::Cleaning
                    } else {
                        room.status
                    }
                }
                HousekeepingStatus::Inspected | HousekeepingStatus::Completed => {
                    if matches!(room.status, RoomStatus::Dirty | RoomStatus::Cleaning) {
                        RoomStatus::Available
                    } else {
                        room.status
                    }
                }
            };

            if next_room_status != room.status {
                update!(room {
                    status: next_room_status,
                })
                .await?;
            }
        }

        Ok(task)
    })
    .await
}

pub async fn update_room_status(
    mut room: Room,
    status: RoomStatus,
    notes: Option<&str>,
    _actor: &User,
) -> laravel::Result<Room> {
    if room.status == RoomStatus::Occupied && status != RoomStatus::Occupied {
        invalid!(status => "Cannot change an occupied room status directly; check out the guest first.");
    }

    let clean_notes = notes.map(str::trim).filter(|s| !s.is_empty()).map(str::to_owned);

    update!(room {
        status: status,
        housekeeping_notes: clean_notes,
    })
    .await?;

    Ok(room)
}

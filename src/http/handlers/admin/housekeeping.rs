use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;
use serde::Serialize;

use crate::actions::housekeeping::transition_task;
use crate::models::{
    HousekeepingStatus, HousekeepingTask, HousekeepingTaskPolicy, HousekeepingTaskType, Room, RoomType, TaskPriority,
    User, UserRole,
};

#[derive(Serialize)]
struct HousekeepingRow {
    id: u64,
    room_id: u64,
    room_number: String,
    floor: i32,
    room_type_name: String,
    room_status: crate::models::RoomStatus,
    assigned_to_user_id: Option<u64>,
    assignee_name: Option<String>,
    task_type: HousekeepingTaskType,
    priority: TaskPriority,
    status: HousekeepingStatus,
    notes: Option<String>,
    started_at: Option<laravel::time::Timestamp>,
    completed_at: Option<laravel::time::Timestamp>,
}

#[derive(Serialize)]
struct StaffOption {
    id: u64,
    name: String,
}

#[laravel::input]
#[validate(authenticated)]
pub struct CreateTaskInput {
    #[validate(required)]
    pub room_id: u64,
    pub assigned_to_user_id: Option<u64>,
    #[validate(required)]
    pub task_type: HousekeepingTaskType,
    #[validate(required)]
    pub priority: TaskPriority,
    #[validate(max_length(500))]
    pub notes: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateTaskInput {
    #[validate(required)]
    pub status: HousekeepingStatus,
    pub assigned_to_user_id: Option<u64>,
    #[validate(max_length(500))]
    pub notes: Option<String>,
}

pub async fn index() -> laravel::Result<Page> {
    let tasks = HousekeepingTask::query()
        .with((HousekeepingTask::room, HousekeepingTask::assigned_to))
        .order_by(HousekeepingTask::id.desc())
        .get()
        .await?;

    let room_types = RoomType::all().await?;
    let mut rows = Vec::with_capacity(tasks.len());
    for task in tasks {
        let room = &*task.room;
        let rt_name = room_types
            .iter()
            .find(|rt| rt.id == room.room_type_id)
            .map(|rt| rt.name.clone())
            .unwrap_or_default();

        rows.push(HousekeepingRow {
            id: task.id,
            room_id: task.room_id,
            room_number: room.room_number.clone(),
            floor: room.floor,
            room_type_name: rt_name,
            room_status: room.status,
            assigned_to_user_id: task.assigned_to_user_id,
            assignee_name: task.assigned_to.as_ref().map(|u| u.name.clone()),
            task_type: task.task_type,
            priority: task.priority,
            status: task.status,
            notes: task.notes,
            started_at: task.started_at,
            completed_at: task.completed_at,
        });
    }

    let rooms = Room::query().order_by(Room::room_number.asc()).get().await?;
    let attendants: Vec<StaffOption> = User::query()
        .filter(User::role.eq(UserRole::Housekeeping))
        .filter(User::is_active.eq(true))
        .order_by(User::name.asc())
        .get()
        .await?
        .into_iter()
        .map(|u| StaffOption { id: u.id, name: u.name })
        .collect();

    Ok(inertia::render(
        "Admin/Housekeeping/Index",
        props! {
            tasks => rows,
            rooms,
            attendants,
        },
    ))
}

pub async fn store(
    Authenticated(actor): Authenticated<User>,
    Valid(input): Valid<CreateTaskInput>,
) -> laravel::Result<Redirect> {
    actor.authorize(HousekeepingTaskPolicy::create, ()).await?;

    let room = Room::find_or_fail(input.room_id).await?;
    create!(HousekeepingTask {
        room: &room,
        assigned_to_user_id: input.assigned_to_user_id,
        task_type: input.task_type,
        priority: input.priority,
        status: HousekeepingStatus::Pending,
        notes: input.notes,
    })
    .await?;

    inertia::flash(
        "toast",
        format!("Housekeeping task created for room {}.", room.room_number),
    )?;
    Ok(Redirect::back())
}

pub async fn update_status(
    Authenticated(actor): Authenticated<User>,
    task: HousekeepingTask,
    Valid(input): Valid<UpdateTaskInput>,
) -> laravel::Result<Redirect> {
    actor.authorize(HousekeepingTaskPolicy::update_status, ()).await?;

    transition_task(task, input.status, input.assigned_to_user_id, input.notes.as_deref()).await?;

    inertia::flash("toast", "Housekeeping task updated.")?;
    Ok(Redirect::back())
}

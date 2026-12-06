use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::invalid;
use serde::Serialize;

use crate::models::{User, UserPolicy, UserRole};

#[derive(Serialize)]
struct StaffRow {
    id: u64,
    name: String,
    email: String,
    phone: Option<String>,
    role: UserRole,
    is_active: bool,
    created_at: laravel::time::Timestamp,
}

#[laravel::input]
#[validate(authenticated)]
pub struct CreateStaffInput {
    #[validate(required, max_length(120))]
    pub name: String,
    #[transform(lowercase)]
    #[validate(required, email, unique(User::email))]
    pub email: String,
    #[validate(max_length(32))]
    pub phone: Option<String>,
    #[validate(required)]
    pub role: UserRole,
    #[validate(required, password)]
    pub password: Password,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateStaffInput {
    #[validate(required)]
    pub role: UserRole,
    #[validate(required)]
    pub is_active: bool,
}

pub async fn index() -> laravel::Result<Page> {
    let users = User::query()
        .filter(User::role.ne(UserRole::Guest))
        .order_by(User::id.asc())
        .get()
        .await?;

    let staff: Vec<StaffRow> = users
        .into_iter()
        .map(|u| StaffRow {
            id: u.id,
            name: u.name,
            email: u.email,
            phone: u.phone,
            role: u.role,
            is_active: u.is_active,
            created_at: u.created_at,
        })
        .collect();

    Ok(inertia::render("Admin/Staff/Index", props! { staff }))
}

pub async fn store(
    Authenticated(actor): Authenticated<User>,
    Valid(input): Valid<CreateStaffInput>,
) -> laravel::Result<Redirect> {
    actor.authorize(UserPolicy::create, ()).await?;

    if input.role == UserRole::Guest {
        invalid!(role => "Staff provisioning requires a staff role (Admin, Receptionist, or Housekeeping).");
    }

    create!(User {
        name: input.name.trim(),
        email: input.email.trim(),
        phone: input.phone,
        role: input.role,
        is_active: true,
        email_verified_at: laravel::now(),
        password: &input.password,
    })
    .await?;

    inertia::flash("toast", format!("Staff account created for {}.", input.name))?;
    Ok(Redirect::back())
}

pub async fn update_member(
    Authenticated(actor): Authenticated<User>,
    mut target: User,
    Valid(input): Valid<UpdateStaffInput>,
) -> laravel::Result<Redirect> {
    actor.authorize(UserPolicy::update, ()).await?;

    if target.id == actor.id && !input.is_active {
        invalid!(is_active => "You cannot deactivate your own administrator account.");
    }

    update!(target {
        role: input.role,
        is_active: input.is_active,
    })
    .await?;

    inertia::flash("toast", format!("Updated access for {}.", target.name))?;
    Ok(Redirect::back())
}

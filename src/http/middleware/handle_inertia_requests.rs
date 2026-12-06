use laravel::inertia::{self, Props, props};
use laravel::prelude::*;
use serde::Serialize;

use crate::models::{User, UserRole};

#[derive(Serialize)]
struct AuthUserSummary {
    id: u64,
    name: String,
    email: String,
    phone: Option<String>,
    role: UserRole,
    is_staff: bool,
    is_admin: bool,
    can_manage_front_desk: bool,
}

impl From<User> for AuthUserSummary {
    fn from(user: User) -> Self {
        Self {
            is_staff: user.is_staff(),
            is_admin: user.is_admin(),
            can_manage_front_desk: user.can_manage_front_desk(),
            id: user.id,
            name: user.name,
            email: user.email,
            phone: user.phone,
            role: user.role,
        }
    }
}

pub struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let user: Option<AuthUserSummary> = request
            .user::<User>()
            .await?
            .filter(|u| u.is_active)
            .map(AuthUserSummary::from);

        Ok(props! {
            name => laravel::config().app.name.clone(),
            status => request.session().ok().and_then(|session| session.get::<String>("status")),
            auth => serde_json::json!({ "user": user }),
        })
    }

    fn error_page(&self) -> Option<&str> {
        Some("Error")
    }

    fn configure(&self, config: inertia::Config) -> inertia::Config {
        config.encrypt_history(true)
    }
}

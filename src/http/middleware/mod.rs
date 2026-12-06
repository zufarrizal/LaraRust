mod handle_inertia_requests;

use laravel::auth::Auth;
use laravel::http::{Next, middleware};
use laravel::prelude::*;

pub use handle_inertia_requests::HandleInertiaRequests;

use crate::models::User;

#[middleware]
pub async fn require_staff(auth: Auth<User>, request: Request, next: Next) -> laravel::Result<Response> {
    let Some(user) = auth.user().await? else {
        laravel::abort!(401);
    };
    if !user.is_staff() {
        laravel::abort!(403);
    }

    Ok(next.run(request).await)
}

#[middleware]
pub async fn require_front_desk(auth: Auth<User>, request: Request, next: Next) -> laravel::Result<Response> {
    let Some(user) = auth.user().await? else {
        laravel::abort!(401);
    };
    if !user.can_manage_front_desk() {
        laravel::abort!(403);
    }

    Ok(next.run(request).await)
}

#[middleware]
pub async fn require_admin(auth: Auth<User>, request: Request, next: Next) -> laravel::Result<Response> {
    let Some(user) = auth.user().await? else {
        laravel::abort!(401);
    };
    if !user.is_admin() {
        laravel::abort!(403);
    }

    Ok(next.run(request).await)
}

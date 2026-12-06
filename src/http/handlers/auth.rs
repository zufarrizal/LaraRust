use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::inertia::{self, Inertia, Page, props};
use laravel::model::create;
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::validation::{ValidRequest, invalid};

use crate::models::{Guest, IdType, User, UserRole, VipTier};

#[laravel::input]
#[validate(anyone)]
pub struct LoginInput {
    #[transform(lowercase)]
    #[validate(required, email)]
    pub email: String,
    #[validate(required)]
    pub password: Password,
    #[serde(default)]
    pub remember: bool,
}

#[laravel::input]
#[validate(anyone)]
pub struct RegisterInput {
    #[validate(required, max_length(120))]
    pub name: String,
    #[transform(lowercase)]
    #[validate(required, email, unique(User::email))]
    pub email: String,
    #[validate(required, max_length(32))]
    pub phone: String,
    #[validate(required, password, confirmed)]
    pub password: Password,
}

#[laravel::auth::page(login)]
pub async fn show_login() -> Page {
    inertia::render("Auth/Login", props! {})
}

pub async fn login(auth: Auth<User>, input: ValidRequest<LoginInput>) -> laravel::Result<Redirect> {
    let limit = Limit::per_minute(10);
    let key = format!("login:{}|{}", input.email.to_lowercase(), input.request().ip());
    rate_limit::check(&key, limit).await??;

    let Some(user) = auth.validate(&input.email, &input.password).await? else {
        rate_limit::hit(&key, limit).await?;
        invalid!(email => "These credentials do not match our records.");
    };

    if !user.is_active {
        invalid!(email => "This account has been deactivated. Contact hotel administration.");
    }

    rate_limit::clear(&key).await?;
    auth.login(&user).remember(input.remember).await?;

    if user.is_staff() {
        Ok(Redirect::intended(crate::http::handlers::admin::dashboard::index, ()))
    } else {
        Ok(Redirect::intended(crate::http::handlers::guest_bookings::index, ()))
    }
}

pub async fn show_register() -> Page {
    inertia::render("Auth/Register", props! {})
}

pub async fn register(auth: Auth<User>, Valid(input): Valid<RegisterInput>) -> laravel::Result<Redirect> {
    let user = create!(User {
        name: &input.name,
        email: &input.email,
        phone: Some(input.phone.clone()),
        role: UserRole::Guest,
        is_active: true,
        email_verified_at: laravel::now(),
        password: &input.password,
    })
    .await?;

    if let Some(mut existing_guest) = Guest::first_where(Guest::email.eq(&input.email)).await? {
        if existing_guest.user_id.is_none() {
            laravel::model::update!(existing_guest {
                user_id: Some(user.id),
                full_name: &input.name,
                phone: &input.phone,
            })
            .await?;
        }
    } else {
        create!(Guest {
            user: &user,
            full_name: &input.name,
            email: &input.email,
            phone: &input.phone,
            id_type: IdType::Passport,
            nationality: "Indonesia",
            vip_tier: VipTier::Standard,
        })
        .await?;
    }

    auth.login(&user).await?;
    inertia::flash("toast", "Welcome to The Aurelia Grand Hotel! Your account is ready.")?;

    Ok(Redirect::to("/my-bookings"))
}

pub async fn logout(auth: Auth<User>, inertia: Inertia) -> laravel::Result<Redirect> {
    auth.logout().await?;
    inertia.clear_history();
    inertia::flash("toast", "You have been signed out.")?;

    Ok(Redirect::to("/"))
}

use laravel::auth::{Authenticatable, RememberToken, policy};
use laravel::hash::PasswordHash;
use laravel::model::{Faker, HasOne, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::Guest;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum UserRole {
    Admin,
    Receptionist,
    Housekeeping,
    Guest,
}

impl UserRole {
    pub fn label(self) -> &'static str {
        match self {
            Self::Admin => "Administrator",
            Self::Receptionist => "Receptionist",
            Self::Housekeeping => "Housekeeping",
            Self::Guest => "Guest",
        }
    }
}

#[model]
#[derive(Authenticatable)]
pub struct User {
    pub id: u64,
    pub name: String,
    pub email: String,
    pub phone: Option<String>,
    #[default]
    pub role: UserRole,
    #[default]
    pub is_active: bool,
    pub email_verified_at: Option<Timestamp>,
    #[serde(skip)]
    pub password: PasswordHash,
    #[serde(skip)]
    pub remember_token: Option<RememberToken>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_one]
    pub guest: HasOne<Option<Guest>>,
}

impl User {
    pub fn is_admin(&self) -> bool {
        self.is_active && self.role == UserRole::Admin
    }

    pub fn is_staff(&self) -> bool {
        self.is_active
            && matches!(
                self.role,
                UserRole::Admin | UserRole::Receptionist | UserRole::Housekeeping
            )
    }

    pub fn can_manage_front_desk(&self) -> bool {
        self.is_active && matches!(self.role, UserRole::Admin | UserRole::Receptionist)
    }

    pub fn can_manage_housekeeping(&self) -> bool {
        self.is_active
            && matches!(
                self.role,
                UserRole::Admin | UserRole::Receptionist | UserRole::Housekeeping
            )
    }
}

pub struct UserPolicy;

#[policy]
impl UserPolicy {
    pub fn view_any(user: &User) -> bool {
        user.is_admin()
    }

    pub fn create(user: &User) -> bool {
        user.is_admin()
    }

    pub fn update(user: &User) -> bool {
        user.is_admin()
    }
}

#[factory(User)]
pub struct UserFactory;

impl UserFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<User> {
        create!(User {
            name: fake.name(),
            email: fake.unique().email(),
            phone: Some("+62 812-3456-7890".to_owned()),
            role: UserRole::Guest,
            is_active: true,
            email_verified_at: laravel::now(),
            password: "password",
        })
    }

    pub fn admin(self) -> Self {
        self.state(|user, _| user.role(UserRole::Admin))
    }

    pub fn receptionist(self) -> Self {
        self.state(|user, _| user.role(UserRole::Receptionist))
    }

    pub fn housekeeping(self) -> Self {
        self.state(|user, _| user.role(UserRole::Housekeeping))
    }

    pub fn inactive(self) -> Self {
        self.state(|user, _| user.is_active(false))
    }

    pub fn unverified(self) -> Self {
        self.state(|user, _| user.email_verified_at(None::<Timestamp>))
    }
}

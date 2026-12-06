use laravel::auth::policy;
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{Reservation, User};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum PaymentType {
    Deposit,
    Settlement,
    Refund,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum PaymentMethod {
    Cash,
    CreditCard,
    DebitCard,
    BankTransfer,
    Qris,
}

#[model]
pub struct Payment {
    pub id: u64,
    pub reservation_id: u64,
    pub receipt_number: String,
    pub payment_type: PaymentType,
    pub method: PaymentMethod,
    pub amount: Decimal,
    pub reference_number: Option<String>,
    pub notes: Option<String>,
    pub received_by_user_id: Option<u64>,
    #[default]
    pub paid_at: Timestamp,
    #[default]
    pub created_at: Timestamp,

    #[belongs_to]
    pub reservation: BelongsTo<Reservation>,
    #[belongs_to(foreign_key = "received_by_user_id")]
    pub received_by: BelongsTo<Option<User>>,
}

pub struct PaymentPolicy;

#[policy]
impl PaymentPolicy {
    pub fn record(user: &User) -> bool {
        user.can_manage_front_desk()
    }

    pub fn refund(user: &User) -> bool {
        user.is_admin()
    }
}

#[factory(Payment)]
pub struct PaymentFactory;

impl PaymentFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Payment> {
        create!(Payment {
            reservation: Reservation::factory(),
            receipt_number: format!("RCP-2026-{}", fake.unique().number(10000_i32..=99999_i32)),
            payment_type: PaymentType::Settlement,
            method: PaymentMethod::CreditCard,
            amount: "200.00".parse::<Decimal>().unwrap(),
        })
    }
}

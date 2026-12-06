use laravel::inertia;
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::actions::folios::{
    add_custom_folio_item, add_service_charge, record_payment as do_record_payment, void_folio_item,
};
use crate::models::{
    FolioItem, FolioItemPolicy, FolioItemType, PaymentMethod, PaymentPolicy, PaymentType, Reservation, ServiceItem,
    User,
};

#[laravel::input]
#[validate(authenticated)]
pub struct AddChargeInput {
    pub service_item_id: Option<u64>,
    pub item_type: Option<FolioItemType>,
    #[validate(max_length(255))]
    pub description: Option<String>,
    #[validate(required, min_value(1), max_value(50))]
    pub quantity: i32,
    pub unit_price: Option<Decimal>,
    #[serde(default = "default_true")]
    pub is_taxable: bool,
}

fn default_true() -> bool {
    true
}

#[laravel::input]
#[validate(authenticated)]
pub struct VoidItemInput {
    #[validate(required, min_length(3), max_length(255))]
    pub void_reason: String,
}

#[laravel::input]
#[validate(authenticated)]
pub struct RecordPaymentInput {
    #[validate(required)]
    pub payment_type: PaymentType,
    #[validate(required)]
    pub method: PaymentMethod,
    #[validate(required)]
    pub amount: Decimal,
    #[validate(max_length(64))]
    pub reference_number: Option<String>,
    #[validate(max_length(255))]
    pub notes: Option<String>,
}

pub async fn add_charge(
    Authenticated(actor): Authenticated<User>,
    reservation: Reservation,
    Valid(input): Valid<AddChargeInput>,
) -> laravel::Result<Redirect> {
    user_can_add_charge(&actor).await?;

    if let Some(svc_id) = input.service_item_id {
        let svc = ServiceItem::find_or_fail(svc_id).await?;
        add_service_charge(&reservation, &svc, input.quantity, input.description.as_deref(), &actor).await?;
    } else {
        let Some(desc) = input.description.as_deref().map(str::trim).filter(|s| !s.is_empty()) else {
            invalid!(description => "Description is required for custom folio charges.");
        };
        let Some(price) = input.unit_price else {
            invalid!(unit_price => "Unit price is required for custom folio charges.");
        };

        add_custom_folio_item(
            &reservation,
            input.item_type.unwrap_or(FolioItemType::Adjustment),
            desc,
            input.quantity,
            price,
            input.is_taxable,
            &actor,
        )
        .await?;
    }

    inertia::flash("toast", "Folio charge posted.")?;
    Ok(Redirect::back())
}

async fn user_can_add_charge(user: &User) -> laravel::Result<()> {
    user.authorize(FolioItemPolicy::add_charge, ()).await?;
    Ok(())
}

pub async fn void_item(
    Authenticated(actor): Authenticated<User>,
    item: FolioItem,
    Valid(input): Valid<VoidItemInput>,
) -> laravel::Result<Redirect> {
    actor.authorize(FolioItemPolicy::void_item, ()).await?;
    void_folio_item(item, &input.void_reason).await?;

    inertia::flash("toast", "Folio line item voided.")?;
    Ok(Redirect::back())
}

pub async fn record_payment(
    Authenticated(actor): Authenticated<User>,
    reservation: Reservation,
    Valid(input): Valid<RecordPaymentInput>,
) -> laravel::Result<Redirect> {
    if input.payment_type == PaymentType::Refund {
        actor.authorize(PaymentPolicy::refund, ()).await?;
    } else {
        actor.authorize(PaymentPolicy::record, ()).await?;
    }

    let payment = do_record_payment(
        &reservation,
        input.payment_type,
        input.method,
        input.amount,
        input.reference_number.as_deref(),
        input.notes.as_deref(),
        &actor,
    )
    .await?;

    inertia::flash(
        "toast",
        format!("Recorded {} ({}).", payment.receipt_number, payment.amount),
    )?;
    Ok(Redirect::back())
}

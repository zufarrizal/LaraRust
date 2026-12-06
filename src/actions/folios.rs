use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::validation::invalid;
use serde::Serialize;

use crate::models::{FolioItem, FolioItemType, Payment, PaymentMethod, PaymentType, Reservation, ServiceItem, User};

#[derive(Clone, Debug, Serialize)]
pub struct FolioSummary {
    pub reservation_id: u64,
    pub items: Vec<FolioItem>,
    pub payments: Vec<Payment>,
    pub room_charges_total: Decimal,
    pub extras_total: Decimal,
    pub discounts_total: Decimal,
    pub gross_total: Decimal,
    pub payments_total: Decimal,
    pub refunds_total: Decimal,
    pub net_paid: Decimal,
    pub balance_due: Decimal,
}

fn zero() -> Decimal {
    "0.00".parse().expect("valid zero decimal")
}

pub async fn compute_folio_summary(reservation_id: u64) -> laravel::Result<FolioSummary> {
    let items = FolioItem::query()
        .filter(FolioItem::reservation_id.eq(reservation_id))
        .order_by(FolioItem::id.asc())
        .get()
        .await?;

    let payments = Payment::query()
        .filter(Payment::reservation_id.eq(reservation_id))
        .order_by(Payment::paid_at.asc())
        .order_by(Payment::id.asc())
        .get()
        .await?;

    let mut room_charges_total = zero();
    let mut extras_total = zero();
    let mut discounts_total = zero();

    for item in items.iter().filter(|i| !i.is_voided) {
        match item.item_type {
            FolioItemType::RoomCharge => {
                room_charges_total = (&room_charges_total + &item.total_amount).round(2);
            }
            FolioItemType::ExtraService | FolioItemType::Adjustment => {
                extras_total = (&extras_total + &item.total_amount).round(2);
            }
            FolioItemType::Discount => {
                discounts_total = (&discounts_total + &item.total_amount.abs()).round(2);
            }
        }
    }

    let gross_total = (&room_charges_total + &extras_total - &discounts_total).round(2);

    let mut payments_total = zero();
    let mut refunds_total = zero();
    for p in &payments {
        match p.payment_type {
            PaymentType::Deposit | PaymentType::Settlement => {
                payments_total = (&payments_total + &p.amount).round(2);
            }
            PaymentType::Refund => {
                refunds_total = (&refunds_total + &p.amount).round(2);
            }
        }
    }

    let net_paid = (&payments_total - &refunds_total).round(2);
    let balance_due = (&gross_total - &net_paid).round(2);

    Ok(FolioSummary {
        reservation_id,
        items,
        payments,
        room_charges_total,
        extras_total,
        discounts_total,
        gross_total,
        payments_total,
        refunds_total,
        net_paid,
        balance_due,
    })
}

pub async fn add_service_charge(
    reservation: &Reservation,
    service_item: &ServiceItem,
    quantity: i32,
    description_override: Option<&str>,
    actor: &User,
) -> laravel::Result<FolioItem> {
    if quantity <= 0 {
        invalid!(quantity => "Quantity must be at least 1.");
    }

    let subtotal = (&service_item.unit_price * Decimal::from(quantity)).round(2);
    let tax_rate: Decimal = if service_item.is_taxable {
        "0.11".parse().unwrap()
    } else {
        zero()
    };
    let tax_amount = (&subtotal * &tax_rate).round(2);
    let total_amount = (&subtotal + &tax_amount).round(2);

    let desc = description_override
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(&service_item.name);

    create!(FolioItem {
        reservation: reservation,
        service_item: service_item,
        item_type: FolioItemType::ExtraService,
        description: desc,
        quantity: quantity,
        unit_price: service_item.unit_price.clone(),
        tax_amount: tax_amount,
        total_amount: total_amount,
        posted_date: laravel::time::today(),
        posted_by: actor,
        is_voided: false,
    })
    .await
}

pub async fn add_custom_folio_item(
    reservation: &Reservation,
    item_type: FolioItemType,
    description: &str,
    quantity: i32,
    unit_price: Decimal,
    is_taxable: bool,
    actor: &User,
) -> laravel::Result<FolioItem> {
    if quantity <= 0 {
        invalid!(quantity => "Quantity must be at least 1.");
    }

    let subtotal = (&unit_price * Decimal::from(quantity)).round(2);
    let tax_amount = if is_taxable && item_type != FolioItemType::Discount {
        (&subtotal * "0.11".parse::<Decimal>().unwrap()).round(2)
    } else {
        zero()
    };
    let total_amount = (&subtotal + &tax_amount).round(2);

    create!(FolioItem {
        reservation: reservation,
        item_type: item_type,
        description: description.trim(),
        quantity: quantity,
        unit_price: unit_price,
        tax_amount: tax_amount,
        total_amount: total_amount,
        posted_date: laravel::time::today(),
        posted_by: actor,
        is_voided: false,
    })
    .await
}

pub async fn void_folio_item(mut item: FolioItem, reason: &str) -> laravel::Result<FolioItem> {
    if item.is_voided {
        invalid!(void_reason => "This folio line item has already been voided.");
    }
    let clean_reason = reason.trim();
    if clean_reason.len() < 3 {
        invalid!(void_reason => "Please enter a clear reason for voiding this charge.");
    }

    update!(item {
        is_voided: true,
        void_reason: Some(clean_reason.to_owned()),
    })
    .await?;

    Ok(item)
}

pub async fn record_payment(
    reservation: &Reservation,
    payment_type: PaymentType,
    method: PaymentMethod,
    amount: Decimal,
    reference_number: Option<&str>,
    notes: Option<&str>,
    actor: &User,
) -> laravel::Result<Payment> {
    if amount <= zero() {
        invalid!(amount => "Payment amount must be greater than zero.");
    }

    let summary = compute_folio_summary(reservation.id).await?;
    if payment_type == PaymentType::Refund && amount > summary.net_paid {
        invalid!(amount => "Refund amount cannot exceed total net payments collected.");
    }

    let ts = laravel::now().timestamp().as_second();
    let suffix = (reservation.id * 97 + (ts as u64 % 10000)) % 100000;
    let receipt_number = format!("RCP-{}-{suffix:05}", laravel::now().year());

    create!(Payment {
        reservation: reservation,
        receipt_number: receipt_number,
        payment_type: payment_type,
        method: method,
        amount: amount.round(2),
        reference_number: reference_number
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_owned),
        notes: notes.map(str::trim).filter(|s| !s.is_empty()).map(str::to_owned),
        received_by: actor,
        paid_at: laravel::now().timestamp(),
    })
    .await
}

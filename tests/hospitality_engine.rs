use app::actions::{analytics, folios, housekeeping, pricing, reservations};
use app::models::{
    FolioItemType, Guest, HousekeepingStatus, HousekeepingTask, PaymentMethod, PaymentType, ReservationSource,
    ReservationStatus, Room, RoomStatus, RoomType, ServiceItem, User,
};
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::testing::prelude::*;
use laravel::time::{Dates, ToSpan};

fn dec(value: &str) -> Decimal {
    value.parse().unwrap()
}

#[laravel::test]
async fn dynamic_pricing_calculates_weekend_promo_and_taxes(app: Application) -> laravel::Result<()> {
    app.command("migrate").await.assert_successful();
    app::seeders::hotel_seeder().await?;

    let delux = RoomType::first_where(RoomType::code.eq("DLX"))
        .await?
        .expect("DLX room type exists");

    // Pick a known Friday -> Sunday stay (2026-12-11 is Friday, 2026-12-13 is Sunday).
    let check_in: laravel::time::civil::Date = "2026-12-11".parse()?;
    let check_out: laravel::time::civil::Date = "2026-12-13".parse()?;

    let quote = pricing::calculate_quote(&delux, check_in, check_out, Some("CORP15")).await?;
    assert_eq!(quote.nights_count, 2);
    // 195 + 15% = 224.25 per weekend night -> subtotal = 448.50
    assert_eq!(quote.subtotal, dec("448.50"));
    assert_eq!(quote.promo_applied.as_deref(), Some("CORP15"));
    assert!(quote.discount_amount > dec("0.00"));
    assert!(quote.total_amount > dec("0.00"));

    Ok(())
}

#[laravel::test]
async fn reservation_lifecycle_prevents_overbooking_enforces_balance_and_dispatches_housekeeping(
    app: Application,
) -> laravel::Result<()> {
    app.command("migrate").await.assert_successful();

    let staff = User::factory().receptionist().create().await?;
    let rt = create!(RoomType {
        code: "TST",
        name: "Test Suite",
        slug: "test-suite",
        description: "Test suite",
        base_rate: dec("200.00"),
        max_adults: 2,
        max_children: 1,
        bed_configuration: "1 King Bed",
        area_sqm: 40,
        is_active: true,
    })
    .await?;

    let room = create!(Room {
        room_type: &rt,
        room_number: "901",
        floor: 9,
        status: RoomStatus::Available,
        is_active: true,
    })
    .await?;

    let guest_1 = Guest::factory().create().await?;
    let guest_2 = Guest::factory().create().await?;
    let today = laravel::time::today();
    let check_out = today.plus(2.days());

    // First booking succeeds and claims the single room.
    let res = reservations::create_reservation(reservations::NewReservationRequest {
        guest: &guest_1,
        room_type: &rt,
        preferred_room_id: Some(room.id),
        check_in_date: today,
        check_out_date: check_out,
        adults: 2,
        children: 0,
        promo_code: None,
        source: ReservationSource::Website,
        special_requests: None,
        actor: Some(&staff),
    })
    .await?;
    assert_eq!(res.status, ReservationStatus::Confirmed);

    // Concurrent/overlapping booking for the same single room fails cleanly.
    let overlap = reservations::create_reservation(reservations::NewReservationRequest {
        guest: &guest_2,
        room_type: &rt,
        preferred_room_id: None,
        check_in_date: today,
        check_out_date: check_out,
        adults: 1,
        children: 0,
        promo_code: None,
        source: ReservationSource::WalkIn,
        special_requests: None,
        actor: Some(&staff),
    })
    .await;
    assert!(overlap.is_err());

    // Check-in marks room occupied.
    let res = reservations::check_in(res, Some(room.id), &staff).await?;
    assert_eq!(res.status, ReservationStatus::CheckedIn);
    let room_after_checkin = Room::find_or_fail(room.id).await?;
    assert_eq!(room_after_checkin.status, RoomStatus::Occupied);

    // Add extra service charge.
    let svc = create!(ServiceItem {
        code: "LND-1",
        name: "Express Laundry",
        category: app::models::ServiceCategory::Laundry,
        unit_price: dec("20.00"),
        is_taxable: true,
        is_active: true,
    })
    .await?;
    let item = folios::add_service_charge(&res, &svc, 1, None, &staff).await?;
    assert_eq!(item.item_type, FolioItemType::ExtraService);

    // Check-out MUST fail while balance is unpaid.
    let unpaid_checkout = reservations::check_out(res.clone(), &staff).await;
    assert!(unpaid_checkout.is_err());

    // Settle exact balance due.
    let summary = folios::compute_folio_summary(res.id).await?;
    assert!(summary.balance_due > dec("0.00"));
    folios::record_payment(
        &res,
        PaymentType::Settlement,
        PaymentMethod::CreditCard,
        summary.balance_due,
        Some("AUTH-991"),
        None,
        &staff,
    )
    .await?;

    // Check-out succeeds, flips room to Dirty, and creates HousekeepingTask.
    let checked_out = reservations::check_out(res.clone(), &staff).await?;
    assert_eq!(checked_out.status, ReservationStatus::CheckedOut);

    let dirty_room = Room::find_or_fail(room.id).await?;
    assert_eq!(dirty_room.status, RoomStatus::Dirty);

    let hk_task = HousekeepingTask::first_where(HousekeepingTask::room_id.eq(room.id))
        .await?
        .expect("auto-dispatched housekeeping task exists");
    assert_eq!(hk_task.status, HousekeepingStatus::Pending);

    // Completing housekeeping returns room to Available.
    let completed = housekeeping::transition_task(hk_task, HousekeepingStatus::Completed, None, None).await?;
    assert_eq!(completed.status, HousekeepingStatus::Completed);
    let clean_room = Room::find_or_fail(room.id).await?;
    assert_eq!(clean_room.status, RoomStatus::Available);

    Ok(())
}

#[laravel::test]
async fn night_audit_and_kpis_compute_from_live_data(app: Application) -> laravel::Result<()> {
    app.command("migrate").await.assert_successful();
    app::seeders::hotel_seeder().await?;

    let admin = User::first_where(User::email.eq("nadia.kusuma@aureliagrand.com"))
        .await?
        .expect("seeded admin exists");

    let metrics = analytics::compute_dashboard_metrics().await?;
    assert_eq!(metrics.total_rooms, 24);
    assert!(metrics.occupied_rooms >= 8);

    let audit = analytics::run_night_audit(laravel::time::today(), &admin).await?;
    assert_eq!(audit.rooms_occupied, metrics.occupied_rooms as i32);

    // Duplicate audit on same date is rejected.
    let dup = analytics::run_night_audit(laravel::time::today(), &admin).await;
    assert!(dup.is_err());

    Ok(())
}

use app::actions::reservations::{NewReservationRequest, create_reservation};
use app::models::{
    FolioItem, Guest, HousekeepingStatus, HousekeepingTask, Reservation, ReservationSource, Room, RoomStatus, RoomType,
    ServiceItem, User, UserRole,
};
use laravel::testing::prelude::*;
use laravel::time::ToSpan;

#[laravel::test]
async fn guests_cannot_access_staff_routes_or_other_guests_bookings(app: Application) -> laravel::Result<()> {
    app.command("migrate").await.assert_successful();
    app::seeders::hotel_seeder().await?;

    // Unauthenticated access redirects to login.
    app.get("/my-bookings").await.assert_redirect_to("/login");
    app.get("/admin/dashboard").await.assert_redirect_to("/login");

    // Public registration forces Guest role regardless of injected payload.
    app.post("/register")
        .form([
            ("name", "Tariq Ramadan"),
            ("email", "tariq.ramadan@example.org"),
            ("phone", "+62 812-0001-9988"),
            ("password", "StrongPass123!"),
            ("password_confirmation", "StrongPass123!"),
            ("role", "admin"),
        ])
        .await
        .assert_redirect_to("/my-bookings");

    let tariq = User::first_where(User::email.eq("tariq.ramadan@example.org"))
        .await?
        .expect("registered user exists");
    assert_eq!(tariq.role, UserRole::Guest);

    // Guest is forbidden from all staff/admin endpoints.
    app.get("/admin/dashboard").acting_as(&tariq).await.assert_forbidden();
    app.get("/admin/reservations")
        .acting_as(&tariq)
        .await
        .assert_forbidden();
    app.get("/admin/staff").acting_as(&tariq).await.assert_forbidden();

    // Cross-tenant isolation: Tariq cannot view or cancel Daniel's reservation (returns 404).
    let daniel_booking = Reservation::first_where(Reservation::booking_code.eq("AUR-2026-1002"))
        .await?
        .expect("seeded Daniel reservation exists");

    app.get(format!("/my-bookings/{}", daniel_booking.id))
        .acting_as(&tariq)
        .await
        .assert_not_found();

    app.post(format!("/my-bookings/{}/cancel", daniel_booking.id))
        .acting_as(&tariq)
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test]
async fn staff_roles_enforce_strict_rbac_boundaries(app: Application) -> laravel::Result<()> {
    app.command("migrate").await.assert_successful();
    app::seeders::hotel_seeder().await?;

    let hk = User::first_where(User::email.eq("budi.santoso@aureliagrand.com"))
        .await?
        .expect("housekeeping user exists");
    let receptionist = User::first_where(User::email.eq("rafi.pratama@aureliagrand.com"))
        .await?
        .expect("receptionist user exists");
    let admin = User::first_where(User::email.eq("nadia.kusuma@aureliagrand.com"))
        .await?
        .expect("admin user exists");

    // Housekeeping can access dashboard & housekeeping board, but NOT front desk or staff management.
    app.get("/admin/dashboard").acting_as(&hk).await.assert_ok();
    app.get("/admin/housekeeping").acting_as(&hk).await.assert_ok();
    app.get("/admin/reservations").acting_as(&hk).await.assert_forbidden();
    app.get("/admin/staff").acting_as(&hk).await.assert_forbidden();

    let pending_task = HousekeepingTask::first_where(HousekeepingTask::status.eq(HousekeepingStatus::Pending))
        .await?
        .expect("seeded pending housekeeping task");
    app.patch(format!("/admin/housekeeping/{}", pending_task.id))
        .acting_as(&hk)
        .form([("status", "in_progress")])
        .await
        .assert_redirect();

    let updated_task = HousekeepingTask::find_or_fail(pending_task.id).await?;
    assert_eq!(updated_task.status, HousekeepingStatus::InProgress);

    // Receptionist can access front desk & guests, but NOT admin-only endpoints.
    app.get("/admin/reservations")
        .acting_as(&receptionist)
        .await
        .assert_ok();
    app.get("/admin/staff")
        .acting_as(&receptionist)
        .await
        .assert_forbidden();
    app.post("/admin/night-audit")
        .acting_as(&receptionist)
        .form([("audit_date", &laravel::time::today().to_string())])
        .await
        .assert_forbidden();

    let some_folio_item = FolioItem::query()
        .filter(FolioItem::is_voided.eq(false))
        .first()
        .await?
        .expect("non-voided folio item");

    app.post(format!("/admin/folio-items/{}/void", some_folio_item.id))
        .acting_as(&receptionist)
        .form([("void_reason", "Should be denied")])
        .await
        .assert_forbidden();

    // Admin CAN void folio items, provision staff, and close night audit.
    app.post(format!("/admin/folio-items/{}/void", some_folio_item.id))
        .acting_as(&admin)
        .form([("void_reason", "Executive courtesy adjustment")])
        .await
        .assert_redirect();
    assert!(FolioItem::find_or_fail(some_folio_item.id).await?.is_voided);

    app.post("/admin/staff")
        .acting_as(&admin)
        .form([
            ("name", "Lina Permata"),
            ("email", "lina.permata@aureliagrand.com"),
            ("phone", "+62 812-3000-4455"),
            ("role", "receptionist"),
            ("password", "StaffPass123!"),
        ])
        .await
        .assert_redirect();

    app.assert_database_has(
        "users",
        json!({ "email": "lina.permata@aureliagrand.com", "role": "receptionist" }),
    )
    .await;

    app.post("/admin/night-audit")
        .acting_as(&admin)
        .form([("audit_date", &laravel::time::today().to_string())])
        .await
        .assert_redirect();

    app.assert_database_has(
        "night_audits",
        json!({ "audit_date": laravel::time::today().to_string() }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn public_booking_and_full_front_desk_http_workflow_succeeds(app: Application) -> laravel::Result<()> {
    app.command("migrate").await.assert_successful();
    app::seeders::hotel_seeder().await?;

    let dlx = RoomType::first_where(RoomType::code.eq("DLX"))
        .await?
        .expect("DLX exists");
    let check_in = laravel::time::today();
    let check_out = check_in.plus(1.days());

    // Public guest checks availability on home page and books a room.
    app.get(format!(
        "/?check_in={check_in}&check_out={check_out}&adults=2&children=0&promo_code=CORP15"
    ))
    .await
    .assert_ok();

    let guest = Guest::factory().create().await?;
    let clean_dlx = Room::query()
        .filter(Room::room_type_id.eq(dlx.id))
        .filter(Room::status.eq(RoomStatus::Available))
        .first()
        .await?
        .expect("available DLX room");

    let receptionist = User::first_where(User::email.eq("rafi.pratama@aureliagrand.com"))
        .await?
        .expect("receptionist exists");

    let booking = create_reservation(NewReservationRequest {
        guest: &guest,
        room_type: &dlx,
        preferred_room_id: Some(clean_dlx.id),
        check_in_date: check_in,
        check_out_date: check_out,
        adults: 2,
        children: 0,
        promo_code: None,
        source: ReservationSource::WalkIn,
        special_requests: None,
        actor: Some(&receptionist),
    })
    .await?;

    // Check in via HTTP endpoint.
    app.post(format!("/admin/reservations/{}/check-in", booking.id))
        .acting_as(&receptionist)
        .form([("room_id", &clean_dlx.id.to_string())])
        .await
        .assert_redirect();

    assert_eq!(Room::find_or_fail(clean_dlx.id).await?.status, RoomStatus::Occupied);

    // Post extra service charge via HTTP endpoint.
    let svc = ServiceItem::first_where(ServiceItem::code.eq("FNB-BRK"))
        .await?
        .expect("breakfast service exists");
    app.post(format!("/admin/reservations/{}/charges", booking.id))
        .acting_as(&receptionist)
        .form([("service_item_id", svc.id.to_string().as_str()), ("quantity", "2")])
        .await
        .assert_redirect();

    // Record full settlement payment.
    let summary = app::actions::folios::compute_folio_summary(booking.id).await?;
    app.post(format!("/admin/reservations/{}/payments", booking.id))
        .acting_as(&receptionist)
        .form([
            ("payment_type", "settlement"),
            ("method", "qris"),
            ("amount", &summary.balance_due.to_string()),
            ("reference_number", "QRIS-E2E-001"),
        ])
        .await
        .assert_redirect();

    // Check out via HTTP endpoint.
    app.post(format!("/admin/reservations/{}/check-out", booking.id))
        .acting_as(&receptionist)
        .await
        .assert_redirect();

    assert_eq!(Room::find_or_fail(clean_dlx.id).await?.status, RoomStatus::Dirty);

    Ok(())
}

use laravel::db::{Json, seeder};
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::time::{Dates, ToSpan};

use crate::models::{
    AdjustmentType, FolioItem, FolioItemType, Guest, HousekeepingStatus, HousekeepingTask, HousekeepingTaskType,
    IdType, NightAudit, Payment, PaymentMethod, PaymentType, RatePlan, RateRuleType, Reservation, ReservationSource,
    ReservationStatus, ReservationStatusLog, Room, RoomStatus, RoomType, ServiceCategory, ServiceItem, TaskPriority,
    User, UserRole, VipTier,
};

fn dec(value: &str) -> Decimal {
    value.parse().expect("valid decimal literal")
}

#[seeder(without_events)]
pub async fn hotel() -> laravel::Result<()> {
    if RoomType::query().count().await? > 0 {
        return Ok(());
    }

    let now = laravel::now();
    let today = now.date();

    let admin = create!(User {
        name: "Nadia Kusuma",
        email: "nadia.kusuma@aureliagrand.com",
        phone: Some("+62 811-2340-8810".to_owned()),
        role: UserRole::Admin,
        is_active: true,
        email_verified_at: &now,
        password: "Password123!",
    })
    .await?;

    let receptionist_1 = create!(User {
        name: "Rafi Pratama",
        email: "rafi.pratama@aureliagrand.com",
        phone: Some("+62 812-8891-4420".to_owned()),
        role: UserRole::Receptionist,
        is_active: true,
        email_verified_at: &now,
        password: "Password123!",
    })
    .await?;

    let _receptionist_2 = create!(User {
        name: "Clara Wijaya",
        email: "clara.wijaya@aureliagrand.com",
        phone: Some("+62 813-7745-1092".to_owned()),
        role: UserRole::Receptionist,
        is_active: true,
        email_verified_at: &now,
        password: "Password123!",
    })
    .await?;

    let hk_1 = create!(User {
        name: "Budi Santoso",
        email: "budi.santoso@aureliagrand.com",
        phone: Some("+62 856-9120-3304".to_owned()),
        role: UserRole::Housekeeping,
        is_active: true,
        email_verified_at: &now,
        password: "Password123!",
    })
    .await?;

    let hk_2 = create!(User {
        name: "Siti Rahmawati",
        email: "siti.rahmawati@aureliagrand.com",
        phone: Some("+62 857-4402-7195".to_owned()),
        role: UserRole::Housekeeping,
        is_active: true,
        email_verified_at: &now,
        password: "Password123!",
    })
    .await?;

    let guest_user_1 = create!(User {
        name: "Daniel Hartono",
        email: "daniel.hartono@hartonocapital.co.id",
        phone: Some("+62 811-8809-3120".to_owned()),
        role: UserRole::Guest,
        is_active: true,
        email_verified_at: &now,
        password: "Password123!",
    })
    .await?;

    let guest_user_2 = create!(User {
        name: "Maya Putri",
        email: "maya.putri@studiomaya.id",
        phone: Some("+62 818-0921-5540".to_owned()),
        role: UserRole::Guest,
        is_active: true,
        email_verified_at: &now,
        password: "Password123!",
    })
    .await?;

    let guest_user_3 = create!(User {
        name: "Kenji Takahashi",
        email: "k.takahashi@takahashi-arch.jp",
        phone: Some("+81 90-4812-3390".to_owned()),
        role: UserRole::Guest,
        is_active: true,
        email_verified_at: &now,
        password: "Password123!",
    })
    .await?;

    // Room Types
    let std_type = create!(RoomType {
        code: "STD",
        name: "Standard Urban Queen",
        slug: "standard-urban-queen",
        description: "Refined urban sanctuary with acoustic glazing, rain shower, and ergonomic workspace tailored for short city stays.",
        base_rate: dec("135.00"),
        max_adults: 2,
        max_children: 1,
        bed_configuration: "1 Queen Bed",
        area_sqm: 28,
        amenities: Json(vec![
            "High-Speed Wi-Fi".into(),
            "Rain Shower".into(),
            "50-inch Smart TV".into(),
            "In-Room Safe".into(),
            "Artisan Coffee Set".into(),
        ]),
        image_url: Some("https://images.unsplash.com/photo-1631049307264-da0ec9d70304?w=1200&q=80".to_owned()),
        is_active: true,
    })
    .await?;

    let dlx_type = create!(RoomType {
        code: "DLX",
        name: "Deluxe City King",
        slug: "deluxe-city-king",
        description: "Elevated skyline views, signature king bedding with Egyptian cotton linens, marble vanity, and curated minibar.",
        base_rate: dec("195.00"),
        max_adults: 2,
        max_children: 1,
        bed_configuration: "1 King Bed",
        area_sqm: 36,
        amenities: Json(vec![
            "High-Speed Wi-Fi".into(),
            "Deep Soaking Tub".into(),
            "Nespresso Bar".into(),
            "Skyline View".into(),
            "55-inch OLED TV".into(),
            "24h Room Service".into(),
        ]),
        image_url: Some("https://images.unsplash.com/photo-1618773928121-c32242e63f39?w=1200&q=80".to_owned()),
        is_active: true,
    })
    .await?;

    let exs_type = create!(RoomType {
        code: "EXS",
        name: "Executive Corner Suite",
        slug: "executive-corner-suite",
        description: "Corner wrap-around windows, separate parlor lounge, executive club access, and complimentary garment pressing.",
        base_rate: dec("310.00"),
        max_adults: 3,
        max_children: 2,
        bed_configuration: "1 King Bed + Sofa Lounge",
        area_sqm: 54,
        amenities: Json(vec![
            "Club Lounge Access".into(),
            "Separate Living Room".into(),
            "Soaking Tub & Rain Shower".into(),
            "Espresso & Tea Bar".into(),
            "Complimentary Breakfast".into(),
            "Late Check-out Priority".into(),
        ]),
        image_url: Some("https://images.unsplash.com/photo-1582719478250-c89cae4dc85b?w=1200&q=80".to_owned()),
        is_active: true,
    })
    .await?;

    let prs_type = create!(RoomType {
        code: "PRS",
        name: "Aurelia Penthouse Suite",
        slug: "aurelia-penthouse-suite",
        description: "Top-floor private residence featuring dining salon, private terrace, butler service, and chauffeur airport transfer.",
        base_rate: dec("560.00"),
        max_adults: 4,
        max_children: 2,
        bed_configuration: "2 King Beds + Dining Salon",
        area_sqm: 92,
        amenities: Json(vec![
            "Dedicated Butler".into(),
            "Private Terrace".into(),
            "Airport Limousine".into(),
            "Full Dining Salon".into(),
            "Club Lounge Access".into(),
            "Spa Suite Credit".into(),
        ]),
        image_url: Some("https://images.unsplash.com/photo-1590490360182-c33d57733427?w=1200&q=80".to_owned()),
        is_active: true,
    })
    .await?;

    // 24 Rooms across Floors 2-4
    let mut rooms_200 = Vec::new();
    for num in 201..=208 {
        let status = match num {
            201 | 202 => RoomStatus::Occupied,
            203 => RoomStatus::Dirty,
            204 => RoomStatus::Cleaning,
            207 => RoomStatus::Maintenance,
            _ => RoomStatus::Available,
        };
        let notes = if num == 207 {
            Some("Scheduled HVAC thermostat calibration".to_owned())
        } else {
            None
        };
        let room = create!(Room {
            room_type: &std_type,
            room_number: num.to_string(),
            floor: 2,
            status: status,
            housekeeping_notes: notes,
            is_active: true,
        })
        .await?;
        rooms_200.push(room);
    }

    let mut rooms_300 = Vec::new();
    for num in 301..=308 {
        let status = match num {
            301..=303 => RoomStatus::Occupied,
            304 => RoomStatus::Dirty,
            _ => RoomStatus::Available,
        };
        let room = create!(Room {
            room_type: &dlx_type,
            room_number: num.to_string(),
            floor: 3,
            status: status,
            is_active: true,
        })
        .await?;
        rooms_300.push(room);
    }

    let mut rooms_400 = Vec::new();
    for num in 401..=405 {
        let status = match num {
            401 | 402 => RoomStatus::Occupied,
            _ => RoomStatus::Available,
        };
        let room = create!(Room {
            room_type: &exs_type,
            room_number: num.to_string(),
            floor: 4,
            status: status,
            is_active: true,
        })
        .await?;
        rooms_400.push(room);
    }

    let mut rooms_penthouse = Vec::new();
    for num in 406..=408 {
        let status = if num == 406 {
            RoomStatus::Occupied
        } else {
            RoomStatus::Available
        };
        let room = create!(Room {
            room_type: &prs_type,
            room_number: num.to_string(),
            floor: 4,
            status: status,
            is_active: true,
        })
        .await?;
        rooms_penthouse.push(room);
    }

    // Rate Plans
    let _weekend_rate = create!(RatePlan {
        name: "Weekend Escape Uplift (+15%)",
        rule_type: RateRuleType::Weekend,
        adjustment_type: AdjustmentType::Percentage,
        adjustment_value: dec("15.00"),
        days_of_week: Json(vec![5, 6]),
        is_active: true,
    })
    .await?;

    let _festive_rate = create!(RatePlan {
        name: "Year-End Festive Peak (+20%)",
        rule_type: RateRuleType::Seasonal,
        adjustment_type: AdjustmentType::Percentage,
        adjustment_value: dec("20.00"),
        start_date: Some(today.plus(14.days())),
        end_date: Some(today.plus(30.days())),
        days_of_week: Json(vec![]),
        is_active: true,
    })
    .await?;

    let corp_promo = create!(RatePlan {
        name: "Corporate Partner Privilege (-15%)",
        rule_type: RateRuleType::Promo,
        promo_code: Some("CORP15".to_owned()),
        adjustment_type: AdjustmentType::Percentage,
        adjustment_value: dec("15.00"),
        days_of_week: Json(vec![]),
        is_active: true,
    })
    .await?;

    // Service Catalog
    let svc_transfer = create!(ServiceItem {
        code: "TRN-AIR",
        name: "Airport Chauffeur Transfer",
        category: ServiceCategory::Transport,
        unit_price: dec("45.00"),
        is_taxable: true,
        is_active: true,
    })
    .await?;

    let svc_breakfast = create!(ServiceItem {
        code: "FNB-BRK",
        name: "Artisan Breakfast Buffet",
        category: ServiceCategory::Fnb,
        unit_price: dec("24.00"),
        is_taxable: true,
        is_active: true,
    })
    .await?;

    let svc_laundry = create!(ServiceItem {
        code: "LND-EXP",
        name: "Express Same-Day Pressing & Laundry",
        category: ServiceCategory::Laundry,
        unit_price: dec("18.50"),
        is_taxable: true,
        is_active: true,
    })
    .await?;

    let svc_spa = create!(ServiceItem {
        code: "SPA-BAL",
        name: "60-Min Balinese Aromatherapy Massage",
        category: ServiceCategory::Spa,
        unit_price: dec("75.00"),
        is_taxable: true,
        is_active: true,
    })
    .await?;

    let _svc_bed = create!(ServiceItem {
        code: "EXT-BED",
        name: "Extra Rollaway Bed",
        category: ServiceCategory::ExtraBed,
        unit_price: dec("35.00"),
        is_taxable: true,
        is_active: true,
    })
    .await?;

    let _svc_late = create!(ServiceItem {
        code: "LCO-1600",
        name: "Late Check-Out Until 16:00",
        category: ServiceCategory::LateCheckout,
        unit_price: dec("50.00"),
        is_taxable: true,
        is_active: true,
    })
    .await?;

    // Guests
    let g_daniel = create!(Guest {
        user: &guest_user_1,
        full_name: "Daniel Hartono",
        email: "daniel.hartono@hartonocapital.co.id",
        phone: "+62 811-8809-3120",
        id_type: IdType::Ktp,
        id_number: Some("3174011904880004".to_owned()),
        nationality: "Indonesia",
        vip_tier: VipTier::Platinum,
        preferences_notes: Some("High floor, firm pillows, espresso pods restocked daily".to_owned()),
    })
    .await?;

    let g_maya = create!(Guest {
        user: &guest_user_2,
        full_name: "Maya Putri",
        email: "maya.putri@studiomaya.id",
        phone: "+62 818-0921-5540",
        id_type: IdType::Ktp,
        id_number: Some("3171045209910002".to_owned()),
        nationality: "Indonesia",
        vip_tier: VipTier::Gold,
        preferences_notes: Some("Quiet wing away from elevator".to_owned()),
    })
    .await?;

    let g_kenji = create!(Guest {
        user: &guest_user_3,
        full_name: "Kenji Takahashi",
        email: "k.takahashi@takahashi-arch.jp",
        phone: "+81 90-4812-3390",
        id_type: IdType::Passport,
        id_number: Some("TR88429104".to_owned()),
        nationality: "Japan",
        vip_tier: VipTier::Gold,
        preferences_notes: Some("Green tea selection & early morning airport car".to_owned()),
    })
    .await?;

    let g_sarah = create!(Guest {
        full_name: "Sarah Tanuwijaya",
        email: "sarah.tanuwijaya@meridianlaw.sg",
        phone: "+65 9124-7731",
        id_type: IdType::Passport,
        id_number: Some("E7128490K".to_owned()),
        nationality: "Singapore",
        vip_tier: VipTier::Silver,
    })
    .await?;

    let g_hendra = create!(Guest {
        full_name: "Hendra Gunawan",
        email: "hendra.gunawan@nusantaralogistics.co.id",
        phone: "+62 812-3310-9842",
        id_type: IdType::Ktp,
        id_number: Some("3273081103820007".to_owned()),
        nationality: "Indonesia",
        vip_tier: VipTier::Standard,
    })
    .await?;

    let g_elena = create!(Guest {
        full_name: "Elena Rostova",
        email: "elena.rostova@nordicventures.eu",
        phone: "+46 70-481-2290",
        id_type: IdType::Passport,
        id_number: Some("SE9031284".to_owned()),
        nationality: "Sweden",
        vip_tier: VipTier::Platinum,
        preferences_notes: Some("Allergic to down feathers; synthetic pillows requested".to_owned()),
    })
    .await?;

    let g_marcus = create!(Guest {
        full_name: "Marcus Vance",
        email: "m.vance@apexpacific.com.au",
        phone: "+61 412-903-118",
        id_type: IdType::Passport,
        id_number: Some("PA5529104".to_owned()),
        nationality: "Australia",
        vip_tier: VipTier::Silver,
    })
    .await?;

    let g_ayu = create!(Guest {
        full_name: "Ayu Lestari",
        email: "ayu.lestari@kreasidigital.id",
        phone: "+62 819-0023-4481",
        id_type: IdType::Ktp,
        id_number: Some("3175026107940001".to_owned()),
        nationality: "Indonesia",
        vip_tier: VipTier::Standard,
    })
    .await?;

    // Reservations (Checked-Out past stay, In-House active stays, Today's Arrivals, Upcoming, Cancelled)
    let res_past = create!(Reservation {
        booking_code: "AUR-2026-1001",
        guest: &g_sarah,
        room_type: &dlx_type,
        room: &rooms_300[3], // 304 (dirty)
        source: ReservationSource::Corporate,
        status: ReservationStatus::CheckedOut,
        check_in_date: today.minus(3.days()),
        check_out_date: today,
        actual_checked_in_at: Some(now.minus(3.days()).timestamp()),
        actual_checked_out_at: Some(now.minus(2.hours()).timestamp()),
        adults: 1,
        children: 0,
        nightly_rate_snapshot: dec("195.00"),
        subtotal_amount: dec("585.00"),
        discount_amount: dec("0.00"),
        service_charge_amount: dec("58.50"),
        tax_amount: dec("70.79"),
        total_amount: dec("714.29"),
        created_by: &receptionist_1,
    })
    .await?;

    create!(FolioItem {
        reservation: &res_past,
        item_type: FolioItemType::RoomCharge,
        description: "Deluxe City King (3 nights)",
        quantity: 3,
        unit_price: dec("195.00"),
        tax_amount: dec("129.29"),
        total_amount: dec("714.29"),
        posted_date: today.minus(3.days()),
        posted_by: &receptionist_1,
        is_voided: false,
    })
    .await?;

    create!(FolioItem {
        reservation: &res_past,
        service_item: &svc_transfer,
        item_type: FolioItemType::ExtraService,
        description: "Airport Chauffeur Transfer",
        quantity: 1,
        unit_price: dec("45.00"),
        tax_amount: dec("4.95"),
        total_amount: dec("49.95"),
        posted_date: today.minus(1.days()),
        posted_by: &receptionist_1,
        is_voided: false,
    })
    .await?;

    create!(Payment {
        reservation: &res_past,
        receipt_number: "RCP-2026-90001",
        payment_type: PaymentType::Settlement,
        method: PaymentMethod::CreditCard,
        amount: dec("764.24"),
        reference_number: Some("VISA-4491-8820".to_owned()),
        received_by: &receptionist_1,
        paid_at: now.minus(2.hours()).timestamp(),
    })
    .await?;

    // Active Checked-In Reservations (8 occupied rooms: 201, 202, 301, 302, 303, 401, 402, 406)
    let res_daniel = create!(Reservation {
        booking_code: "AUR-2026-1002",
        guest: &g_daniel,
        room_type: &prs_type,
        room: &rooms_penthouse[0], // 406
        rate_plan: &corp_promo,
        source: ReservationSource::Website,
        status: ReservationStatus::CheckedIn,
        check_in_date: today.minus(1.days()),
        check_out_date: today.plus(2.days()),
        actual_checked_in_at: Some(now.minus(20.hours()).timestamp()),
        adults: 2,
        children: 0,
        nightly_rate_snapshot: dec("560.00"),
        subtotal_amount: dec("1680.00"),
        discount_amount: dec("252.00"),
        service_charge_amount: dec("142.80"),
        tax_amount: dec("172.79"),
        total_amount: dec("1743.59"),
        special_requests: Some("Late evening arrival with private driver".to_owned()),
        created_by: &admin,
    })
    .await?;

    create!(FolioItem {
        reservation: &res_daniel,
        item_type: FolioItemType::RoomCharge,
        description: "Aurelia Penthouse Suite (3 nights, CORP15 applied)",
        quantity: 3,
        unit_price: dec("476.00"),
        tax_amount: dec("315.59"),
        total_amount: dec("1743.59"),
        posted_date: today.minus(1.days()),
        posted_by: &receptionist_1,
        is_voided: false,
    })
    .await?;

    create!(FolioItem {
        reservation: &res_daniel,
        service_item: &svc_spa,
        item_type: FolioItemType::ExtraService,
        description: "60-Min Balinese Aromatherapy Massage",
        quantity: 2,
        unit_price: dec("75.00"),
        tax_amount: dec("16.50"),
        total_amount: dec("166.50"),
        posted_date: today,
        posted_by: &receptionist_1,
        is_voided: false,
    })
    .await?;

    create!(Payment {
        reservation: &res_daniel,
        receipt_number: "RCP-2026-90002",
        payment_type: PaymentType::Deposit,
        method: PaymentMethod::BankTransfer,
        amount: dec("1000.00"),
        reference_number: Some("BCA-TRF-772109".to_owned()),
        received_by: &receptionist_1,
        paid_at: now.minus(20.hours()).timestamp(),
    })
    .await?;

    // Departure due today (room 301)
    let res_maya_dep = create!(Reservation {
        booking_code: "AUR-2026-1003",
        guest: &g_maya,
        room_type: &dlx_type,
        room: &rooms_300[0], // 301
        source: ReservationSource::Website,
        status: ReservationStatus::CheckedIn,
        check_in_date: today.minus(2.days()),
        check_out_date: today,
        actual_checked_in_at: Some(now.minus(2.days()).timestamp()),
        adults: 2,
        children: 0,
        nightly_rate_snapshot: dec("195.00"),
        subtotal_amount: dec("390.00"),
        discount_amount: dec("0.00"),
        service_charge_amount: dec("39.00"),
        tax_amount: dec("47.19"),
        total_amount: dec("476.19"),
        created_by: &receptionist_1,
    })
    .await?;

    create!(FolioItem {
        reservation: &res_maya_dep,
        item_type: FolioItemType::RoomCharge,
        description: "Deluxe City King (2 nights)",
        quantity: 2,
        unit_price: dec("195.00"),
        tax_amount: dec("86.19"),
        total_amount: dec("476.19"),
        posted_date: today.minus(2.days()),
        posted_by: &receptionist_1,
        is_voided: false,
    })
    .await?;

    create!(Payment {
        reservation: &res_maya_dep,
        receipt_number: "RCP-2026-90003",
        payment_type: PaymentType::Settlement,
        method: PaymentMethod::Qris,
        amount: dec("476.19"),
        reference_number: Some("QRIS-8829104".to_owned()),
        received_by: &receptionist_1,
        paid_at: now.minus(12.hours()).timestamp(),
    })
    .await?;

    // Other in-house stays
    let in_house_specs = [
        (
            "AUR-2026-1004",
            &g_hendra,
            &std_type,
            &rooms_200[0],
            1,
            2,
            "135.00",
            "270.00",
            "27.00",
            "32.67",
            "329.67",
        ),
        (
            "AUR-2026-1005",
            &g_ayu,
            &std_type,
            &rooms_200[1],
            1,
            1,
            "135.00",
            "270.00",
            "27.00",
            "32.67",
            "329.67",
        ),
        (
            "AUR-2026-1006",
            &g_marcus,
            &dlx_type,
            &rooms_300[1],
            2,
            1,
            "195.00",
            "585.00",
            "58.50",
            "70.79",
            "714.29",
        ),
        (
            "AUR-2026-1007",
            &g_kenji,
            &dlx_type,
            &rooms_300[2],
            1,
            3,
            "195.00",
            "780.00",
            "78.00",
            "94.38",
            "952.38",
        ),
        (
            "AUR-2026-1008",
            &g_elena,
            &exs_type,
            &rooms_400[0],
            2,
            2,
            "310.00",
            "1240.00",
            "124.00",
            "150.04",
            "1514.04",
        ),
        (
            "AUR-2026-1009",
            &g_sarah,
            &exs_type,
            &rooms_400[1],
            1,
            1,
            "310.00",
            "620.00",
            "62.00",
            "75.02",
            "757.02",
        ),
    ];

    for (code, guest, rtype, room, days_ago, days_ahead, rate, sub, svc, tax, tot) in in_house_specs {
        let res = create!(Reservation {
            booking_code: code,
            guest: guest.clone(),
            room_type: rtype.clone(),
            room: room.clone(),
            source: ReservationSource::WalkIn,
            status: ReservationStatus::CheckedIn,
            check_in_date: today.minus(days_ago.days()),
            check_out_date: today.plus(days_ahead.days()),
            actual_checked_in_at: Some(now.minus(days_ago.days()).timestamp()),
            adults: 2,
            children: 0,
            nightly_rate_snapshot: dec(rate),
            subtotal_amount: dec(sub),
            discount_amount: dec("0.00"),
            service_charge_amount: dec(svc),
            tax_amount: dec(tax),
            total_amount: dec(tot),
            created_by: &receptionist_1,
        })
        .await?;

        let nights = days_ago + days_ahead;
        create!(FolioItem {
            reservation: &res,
            item_type: FolioItemType::RoomCharge,
            description: format!("{} ({nights} nights)", rtype.name),
            quantity: nights,
            unit_price: dec(rate),
            tax_amount: dec(svc) + dec(tax),
            total_amount: dec(tot),
            posted_date: today.minus(days_ago.days()),
            posted_by: &receptionist_1,
            is_voided: false,
        })
        .await?;
    }

    // Today's Confirmed Arrivals (unassigned rooms ready for check-in)
    let res_arrival_today = create!(Reservation {
        booking_code: "AUR-2026-1010",
        guest: &g_kenji,
        room_type: &exs_type,
        room: &rooms_400[2], // 403 available
        source: ReservationSource::Website,
        status: ReservationStatus::Confirmed,
        check_in_date: today,
        check_out_date: today.plus(3.days()),
        adults: 2,
        children: 0,
        nightly_rate_snapshot: dec("310.00"),
        subtotal_amount: dec("930.00"),
        discount_amount: dec("0.00"),
        service_charge_amount: dec("93.00"),
        tax_amount: dec("112.53"),
        total_amount: dec("1135.53"),
        special_requests: Some("Airport pickup requested at 14:00".to_owned()),
        created_by: &guest_user_3,
    })
    .await?;

    create!(FolioItem {
        reservation: &res_arrival_today,
        service_item: &svc_breakfast,
        item_type: FolioItemType::ExtraService,
        description: "Artisan Breakfast Buffet (Pre-booked)",
        quantity: 2,
        unit_price: dec("24.00"),
        tax_amount: dec("5.28"),
        total_amount: dec("53.28"),
        posted_date: today,
        posted_by: &receptionist_1,
        is_voided: false,
    })
    .await?;

    // Upcoming Confirmed & Pending reservations
    let _res_upcoming = create!(Reservation {
        booking_code: "AUR-2026-1011",
        guest: &g_maya,
        room_type: &std_type,
        source: ReservationSource::Website,
        status: ReservationStatus::Confirmed,
        check_in_date: today.plus(2.days()),
        check_out_date: today.plus(5.days()),
        adults: 2,
        children: 1,
        nightly_rate_snapshot: dec("135.00"),
        subtotal_amount: dec("405.00"),
        discount_amount: dec("0.00"),
        service_charge_amount: dec("40.50"),
        tax_amount: dec("49.01"),
        total_amount: dec("494.51"),
        created_by: &guest_user_2,
    })
    .await?;

    let _res_pending = create!(Reservation {
        booking_code: "AUR-2026-1012",
        guest: &g_daniel,
        room_type: &dlx_type,
        source: ReservationSource::Phone,
        status: ReservationStatus::Pending,
        check_in_date: today.plus(4.days()),
        check_out_date: today.plus(6.days()),
        adults: 1,
        children: 0,
        nightly_rate_snapshot: dec("195.00"),
        subtotal_amount: dec("390.00"),
        discount_amount: dec("0.00"),
        service_charge_amount: dec("39.00"),
        tax_amount: dec("47.19"),
        total_amount: dec("476.19"),
        created_by: &receptionist_1,
    })
    .await?;

    // Status logs
    create!(ReservationStatusLog {
        reservation: &res_past,
        from_status: Some("checked_in".to_owned()),
        to_status: "checked_out".to_owned(),
        changed_by: &receptionist_1,
        reason: Some("Express morning departure".to_owned()),
    })
    .await?;

    create!(ReservationStatusLog {
        reservation: &res_daniel,
        from_status: Some("confirmed".to_owned()),
        to_status: "checked_in".to_owned(),
        changed_by: &receptionist_1,
        reason: Some("VIP penthouse check-in".to_owned()),
    })
    .await?;

    // Extra charge on Maya's stay for laundry demo
    create!(FolioItem {
        reservation: &res_maya_dep,
        service_item: &svc_laundry,
        item_type: FolioItemType::ExtraService,
        description: "Express Same-Day Pressing & Laundry",
        quantity: 1,
        unit_price: dec("18.50"),
        tax_amount: dec("2.04"),
        total_amount: dec("20.54"),
        posted_date: today.minus(1.days()),
        posted_by: &receptionist_1,
        is_voided: true,
        void_reason: Some("Complimentary VIP amenity waiver".to_owned()),
    })
    .await?;

    // Housekeeping Tasks matching rooms 203 (dirty), 204 (cleaning), 304 (dirty), 207 (maintenance)
    create!(HousekeepingTask {
        room: &rooms_200[2], // 203
        assigned_to: &hk_1,
        task_type: HousekeepingTaskType::CheckoutClean,
        priority: TaskPriority::Urgent,
        status: HousekeepingStatus::Pending,
        notes: Some("Same-day arrival standby for Floor 2".to_owned()),
    })
    .await?;

    create!(HousekeepingTask {
        room: &rooms_200[3], // 204
        assigned_to: &hk_2,
        task_type: HousekeepingTaskType::CheckoutClean,
        priority: TaskPriority::High,
        status: HousekeepingStatus::InProgress,
        started_at: Some(now.minus(25.minutes()).timestamp()),
        notes: Some("Sanitizing bath and replacing minibar seal".to_owned()),
    })
    .await?;

    create!(HousekeepingTask {
        room: &rooms_300[3], // 304
        reservation: &res_past,
        assigned_to: &hk_1,
        task_type: HousekeepingTaskType::CheckoutClean,
        priority: TaskPriority::High,
        status: HousekeepingStatus::Pending,
        notes: Some("Post check-out turnover from AUR-2026-1001".to_owned()),
    })
    .await?;

    create!(HousekeepingTask {
        room: &rooms_200[6], // 207
        assigned_to: &hk_2,
        task_type: HousekeepingTaskType::MaintenanceCheck,
        priority: TaskPriority::Normal,
        status: HousekeepingStatus::Pending,
        notes: Some("Verify HVAC calibration with engineering team".to_owned()),
    })
    .await?;

    // 7 days of historical Night Audits
    let historical = [
        (
            7, 24, 15, "62.50", "218.40", "136.50", "3276.00", "410.00", "3450.00", 0,
        ),
        (
            6, 24, 17, "70.83", "225.10", "159.45", "3826.70", "520.50", "4120.00", 0,
        ),
        (
            5, 24, 19, "79.17", "242.80", "192.22", "4613.20", "680.00", "5100.00", 0,
        ),
        (
            4, 24, 21, "87.50", "258.00", "225.75", "5418.00", "745.00", "6050.00", 0,
        ),
        (
            3, 24, 18, "75.00", "235.50", "176.63", "4239.00", "495.00", "4580.00", 0,
        ),
        (
            2, 24, 16, "66.67", "229.00", "152.67", "3664.00", "380.00", "3940.00", 0,
        ),
        (
            1, 24, 18, "75.00", "246.25", "184.69", "4432.50", "612.00", "4920.00", 0,
        ),
    ];

    for (days_ago, avail, occ, occ_rate, adr, revpar, room_rev, extra_rev, collected, unsettled) in historical {
        create!(NightAudit {
            audit_date: today.minus(days_ago.days()),
            rooms_available: avail,
            rooms_occupied: occ,
            occupancy_rate: dec(occ_rate),
            adr: dec(adr),
            revpar: dec(revpar),
            room_revenue: dec(room_rev),
            extra_revenue: dec(extra_rev),
            total_payments_collected: dec(collected),
            unsettled_departures_count: unsettled,
            closed_by: &admin,
            closed_at: now.minus(days_ago.days()).timestamp(),
        })
        .await?;
    }

    Ok(())
}

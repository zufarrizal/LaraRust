use laravel::db::Json;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::civil::Date;
use laravel::validation::invalid;
use serde::Serialize;

use crate::actions::housekeeping::update_room_status;
use crate::models::{
    AdjustmentType, RatePlan, RatePlanPolicy, RateRuleType, Reservation, ReservationStatus, Room, RoomPolicy,
    RoomStatus, RoomType, RoomTypePolicy, ServiceCategory, ServiceItem, ServiceItemPolicy, User,
};

#[derive(Serialize)]
struct RoomWithTypeView {
    id: u64,
    room_type_id: u64,
    room_type_name: String,
    room_type_code: String,
    base_rate: Decimal,
    room_number: String,
    floor: i32,
    status: RoomStatus,
    housekeeping_notes: Option<String>,
    is_active: bool,
    current_guest_name: Option<String>,
    current_booking_code: Option<String>,
    current_reservation_id: Option<u64>,
    current_check_out: Option<Date>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct RoomTypeInput {
    #[validate(required, max_length(16))]
    pub code: String,
    #[validate(required, max_length(120))]
    pub name: String,
    #[validate(required, max_length(1000))]
    pub description: String,
    #[validate(required)]
    pub base_rate: Decimal,
    #[validate(required, min_value(1), max_value(8))]
    pub max_adults: i32,
    #[validate(min_value(0), max_value(6))]
    pub max_children: i32,
    #[validate(required, max_length(120))]
    pub bed_configuration: String,
    #[validate(required, min_value(10), max_value(500))]
    pub area_sqm: i32,
    pub amenities: Option<String>,
    #[validate(max_length(500))]
    pub image_url: Option<String>,
    #[serde(default = "default_true")]
    pub is_active: bool,
}

#[laravel::input]
#[validate(authenticated)]
pub struct RoomInput {
    #[validate(required)]
    pub room_type_id: u64,
    #[validate(required, max_length(16))]
    pub room_number: String,
    #[validate(required, min_value(1), max_value(99))]
    pub floor: i32,
    pub status: Option<RoomStatus>,
    #[validate(max_length(500))]
    pub housekeeping_notes: Option<String>,
    #[serde(default = "default_true")]
    pub is_active: bool,
}

#[laravel::input]
#[validate(authenticated)]
pub struct RoomStatusInput {
    #[validate(required)]
    pub status: RoomStatus,
    #[validate(max_length(500))]
    pub housekeeping_notes: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct RatePlanInput {
    pub room_type_id: Option<u64>,
    #[validate(required, max_length(120))]
    pub name: String,
    #[validate(required)]
    pub rule_type: RateRuleType,
    #[validate(max_length(32))]
    pub promo_code: Option<String>,
    #[validate(required)]
    pub adjustment_type: AdjustmentType,
    #[validate(required)]
    pub adjustment_value: Decimal,
    pub start_date: Option<Date>,
    pub end_date: Option<Date>,
    #[serde(default = "default_true")]
    pub is_active: bool,
}

#[laravel::input]
#[validate(authenticated)]
pub struct ServiceItemInput {
    #[validate(required, max_length(32))]
    pub code: String,
    #[validate(required, max_length(120))]
    pub name: String,
    #[validate(required)]
    pub category: ServiceCategory,
    #[validate(required)]
    pub unit_price: Decimal,
    #[serde(default = "default_true")]
    pub is_taxable: bool,
    #[serde(default = "default_true")]
    pub is_active: bool,
}

fn default_true() -> bool {
    true
}

fn parse_amenities(raw: Option<&str>) -> Vec<String> {
    raw.unwrap_or("")
        .split(',')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
        .collect()
}

async fn load_rooms_with_context() -> laravel::Result<Vec<RoomWithTypeView>> {
    let rooms = Room::query()
        .with(Room::room_type)
        .order_by(Room::floor.asc())
        .order_by(Room::room_number.asc())
        .get()
        .await?;

    let in_house = Reservation::query()
        .filter(Reservation::status.eq(ReservationStatus::CheckedIn))
        .with(Reservation::guest)
        .get()
        .await?;

    let mut out = Vec::with_capacity(rooms.len());
    for room in rooms {
        let rt = &*room.room_type;
        let active_res = in_house.iter().find(|r| r.room_id == Some(room.id));
        let guest_name = active_res.map(|r| r.guest.full_name.clone());

        out.push(RoomWithTypeView {
            id: room.id,
            room_type_id: room.room_type_id,
            room_type_name: rt.name.clone(),
            room_type_code: rt.code.clone(),
            base_rate: rt.base_rate.clone(),
            room_number: room.room_number,
            floor: room.floor,
            status: room.status,
            housekeeping_notes: room.housekeeping_notes,
            is_active: room.is_active,
            current_guest_name: guest_name,
            current_booking_code: active_res.map(|r| r.booking_code.clone()),
            current_reservation_id: active_res.map(|r| r.id),
            current_check_out: active_res.map(|r| r.check_out_date),
        });
    }

    Ok(out)
}

pub async fn index() -> laravel::Result<Page> {
    let room_types = RoomType::query().order_by(RoomType::base_rate.asc()).get().await?;
    let rooms = load_rooms_with_context().await?;
    let rate_plans = RatePlan::query().order_by(RatePlan::id.desc()).get().await?;
    let service_items = ServiceItem::query()
        .order_by(ServiceItem::category.asc())
        .order_by(ServiceItem::name.asc())
        .get()
        .await?;

    Ok(inertia::render(
        "Admin/Rooms/Index",
        props! {
            roomTypes => room_types,
            rooms,
            ratePlans => rate_plans,
            serviceItems => service_items,
        },
    ))
}

pub async fn room_rack() -> laravel::Result<Page> {
    let rooms = load_rooms_with_context().await?;
    let room_types = RoomType::query()
        .filter(RoomType::is_active.eq(true))
        .order_by(RoomType::base_rate.asc())
        .get()
        .await?;

    Ok(inertia::render(
        "Admin/RoomRack/Index",
        props! {
            rooms,
            roomTypes => room_types,
        },
    ))
}

pub async fn store_room_type(
    Authenticated(actor): Authenticated<User>,
    Valid(input): Valid<RoomTypeInput>,
) -> laravel::Result<Redirect> {
    actor.authorize(RoomTypePolicy::create, ()).await?;

    let code = input.code.trim().to_uppercase();
    if RoomType::query().filter(RoomType::code.eq(&code)).exists().await? {
        invalid!(code => "Room type code already exists.");
    }

    let slug = input.name.slug();
    create!(RoomType {
        code: code,
        name: input.name.trim(),
        slug: slug,
        description: input.description.trim(),
        base_rate: input.base_rate.round(2),
        max_adults: input.max_adults,
        max_children: input.max_children,
        bed_configuration: input.bed_configuration.trim(),
        area_sqm: input.area_sqm,
        amenities: Json(parse_amenities(input.amenities.as_deref())),
        image_url: input.image_url,
        is_active: input.is_active,
    })
    .await?;

    inertia::flash("toast", "Room category created.")?;
    Ok(Redirect::back())
}

pub async fn update_room_type(
    Authenticated(actor): Authenticated<User>,
    mut room_type: RoomType,
    Valid(input): Valid<RoomTypeInput>,
) -> laravel::Result<Redirect> {
    actor.authorize(RoomTypePolicy::update, ()).await?;

    let code = input.code.trim().to_uppercase();
    update!(room_type {
        code: code,
        name: input.name.trim(),
        description: input.description.trim(),
        base_rate: input.base_rate.round(2),
        max_adults: input.max_adults,
        max_children: input.max_children,
        bed_configuration: input.bed_configuration.trim(),
        area_sqm: input.area_sqm,
        amenities: Json(parse_amenities(input.amenities.as_deref())),
        image_url: input.image_url,
        is_active: input.is_active,
    })
    .await?;

    inertia::flash("toast", "Room category updated.")?;
    Ok(Redirect::back())
}

pub async fn store_room(
    Authenticated(actor): Authenticated<User>,
    Valid(input): Valid<RoomInput>,
) -> laravel::Result<Redirect> {
    actor.authorize(RoomPolicy::create, ()).await?;

    let room_type = RoomType::find_or_fail(input.room_type_id).await?;
    let number = input.room_number.trim().to_owned();
    if Room::query().filter(Room::room_number.eq(&number)).exists().await? {
        invalid!(room_number => "Room number already exists.");
    }

    create!(Room {
        room_type: &room_type,
        room_number: number,
        floor: input.floor,
        status: input.status.unwrap_or(RoomStatus::Available),
        housekeeping_notes: input.housekeeping_notes,
        is_active: input.is_active,
    })
    .await?;

    inertia::flash("toast", "Room created.")?;
    Ok(Redirect::back())
}

pub async fn update_room(
    Authenticated(actor): Authenticated<User>,
    mut room: Room,
    Valid(input): Valid<RoomInput>,
) -> laravel::Result<Redirect> {
    actor.authorize(RoomPolicy::update, ()).await?;

    let _room_type = RoomType::find_or_fail(input.room_type_id).await?;
    update!(room {
        room_type_id: input.room_type_id,
        room_number: input.room_number.trim(),
        floor: input.floor,
        housekeeping_notes: input.housekeeping_notes,
        is_active: input.is_active,
    })
    .await?;

    inertia::flash("toast", "Room updated.")?;
    Ok(Redirect::back())
}

pub async fn set_room_status(
    Authenticated(actor): Authenticated<User>,
    room: Room,
    Valid(input): Valid<RoomStatusInput>,
) -> laravel::Result<Redirect> {
    actor.authorize(RoomPolicy::update_status, ()).await?;
    update_room_status(room, input.status, input.housekeeping_notes.as_deref(), &actor).await?;

    inertia::flash("toast", "Room status updated.")?;
    Ok(Redirect::back())
}

pub async fn store_rate_plan(
    Authenticated(actor): Authenticated<User>,
    Valid(input): Valid<RatePlanInput>,
) -> laravel::Result<Redirect> {
    actor.authorize(RatePlanPolicy::manage, ()).await?;

    let days = if input.rule_type == RateRuleType::Weekend {
        vec![5, 6]
    } else {
        vec![]
    };

    create!(RatePlan {
        room_type_id: input.room_type_id,
        name: input.name.trim(),
        rule_type: input.rule_type,
        promo_code: input
            .promo_code
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_uppercase),
        adjustment_type: input.adjustment_type,
        adjustment_value: input.adjustment_value.round(2),
        start_date: input.start_date,
        end_date: input.end_date,
        days_of_week: Json(days),
        is_active: input.is_active,
    })
    .await?;

    inertia::flash("toast", "Rate plan created.")?;
    Ok(Redirect::back())
}

pub async fn update_rate_plan(
    Authenticated(actor): Authenticated<User>,
    mut rate_plan: RatePlan,
    Valid(input): Valid<RatePlanInput>,
) -> laravel::Result<Redirect> {
    actor.authorize(RatePlanPolicy::manage, ()).await?;

    update!(rate_plan {
        room_type_id: input.room_type_id,
        name: input.name.trim(),
        rule_type: input.rule_type,
        promo_code: input
            .promo_code
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_uppercase),
        adjustment_type: input.adjustment_type,
        adjustment_value: input.adjustment_value.round(2),
        start_date: input.start_date,
        end_date: input.end_date,
        is_active: input.is_active,
    })
    .await?;

    inertia::flash("toast", "Rate plan updated.")?;
    Ok(Redirect::back())
}

pub async fn store_service_item(
    Authenticated(actor): Authenticated<User>,
    Valid(input): Valid<ServiceItemInput>,
) -> laravel::Result<Redirect> {
    actor.authorize(ServiceItemPolicy::manage, ()).await?;

    create!(ServiceItem {
        code: input.code.trim().to_uppercase(),
        name: input.name.trim(),
        category: input.category,
        unit_price: input.unit_price.round(2),
        is_taxable: input.is_taxable,
        is_active: input.is_active,
    })
    .await?;

    inertia::flash("toast", "Service item added.")?;
    Ok(Redirect::back())
}

pub async fn update_service_item(
    Authenticated(actor): Authenticated<User>,
    mut service_item: ServiceItem,
    Valid(input): Valid<ServiceItemInput>,
) -> laravel::Result<Redirect> {
    actor.authorize(ServiceItemPolicy::manage, ()).await?;

    update!(service_item {
        code: input.code.trim().to_uppercase(),
        name: input.name.trim(),
        category: input.category,
        unit_price: input.unit_price.round(2),
        is_taxable: input.is_taxable,
        is_active: input.is_active,
    })
    .await?;

    inertia::flash("toast", "Service item updated.")?;
    Ok(Redirect::back())
}

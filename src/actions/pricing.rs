use std::collections::HashSet;

use laravel::numeric::Decimal;
use laravel::time::{Dates, ToSpan, Weekday, civil::Date};
use laravel::validation::invalid;
use serde::Serialize;

use crate::models::{
    AdjustmentType, RatePlan, RateRuleType, Reservation, ReservationStatus, Room, RoomStatus, RoomType,
};

#[derive(Clone, Debug, Serialize)]
pub struct NightBreakdown {
    pub date: String,
    pub rate: Decimal,
    pub applied_rule: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
pub struct QuoteBreakdown {
    pub nights_count: i64,
    pub nights: Vec<NightBreakdown>,
    pub average_nightly_rate: Decimal,
    pub subtotal: Decimal,
    pub discount_amount: Decimal,
    pub promo_applied: Option<String>,
    pub rate_plan_id: Option<u64>,
    pub service_charge_amount: Decimal,
    pub tax_amount: Decimal,
    pub total_amount: Decimal,
}

#[derive(Clone, Debug, Serialize)]
pub struct AvailableRoomType {
    pub room_type: RoomType,
    pub available_count: usize,
    pub candidate_room_ids: Vec<u64>,
    pub quote: QuoteBreakdown,
}

fn dec(value: &str) -> Decimal {
    value.parse().expect("valid decimal constant")
}

fn weekday_iso_num(weekday: Weekday) -> u8 {
    match weekday {
        Weekday::Monday => 1,
        Weekday::Tuesday => 2,
        Weekday::Wednesday => 3,
        Weekday::Thursday => 4,
        Weekday::Friday => 5,
        Weekday::Saturday => 6,
        Weekday::Sunday => 7,
    }
}

fn apply_adjustment(base: &Decimal, adj_type: AdjustmentType, value: &Decimal) -> Decimal {
    match adj_type {
        AdjustmentType::Percentage => (base * value / Decimal::from(100_i64)).round(2),
        AdjustmentType::Fixed => value.round(2),
    }
}

pub async fn calculate_quote(
    room_type: &RoomType,
    check_in: Date,
    check_out: Date,
    promo_code: Option<&str>,
) -> laravel::Result<QuoteBreakdown> {
    if check_out <= check_in {
        invalid!(check_out_date => "Check-out date must be after check-in date.");
    }

    let nights_count = check_in.diff_in_days(&check_out);
    if nights_count > 60 {
        invalid!(check_out_date => "Single reservations cannot exceed 60 nights.");
    }

    let active_plans = RatePlan::query().filter(RatePlan::is_active.eq(true)).get().await?;

    let normalized_promo = promo_code
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_uppercase);

    let mut matched_promo: Option<&RatePlan> = None;
    if let Some(ref code) = normalized_promo {
        matched_promo = active_plans.iter().find(|plan| {
            plan.rule_type == RateRuleType::Promo
                && plan.promo_code.as_deref().map(str::to_uppercase).as_deref() == Some(code)
                && (plan.room_type_id.is_none() || plan.room_type_id == Some(room_type.id))
                && plan.start_date.is_none_or(|start| check_in >= start)
                && plan.end_date.is_none_or(|end| check_in <= end)
        });
        if matched_promo.is_none() {
            invalid!(promo_code => "Promo code is invalid or not applicable for these dates.");
        }
    }

    let mut nights = Vec::with_capacity(nights_count as usize);
    let mut subtotal = dec("0.00");
    let mut current = check_in;

    for _ in 0..nights_count {
        let mut night_rate = room_type.base_rate.clone();
        let mut applied_rule = None;
        let iso_day = weekday_iso_num(current.weekday());

        for plan in &active_plans {
            if plan.rule_type == RateRuleType::Promo {
                continue;
            }
            if let Some(target_rt) = plan.room_type_id
                && target_rt != room_type.id
            {
                continue;
            }

            let matches_rule = match plan.rule_type {
                RateRuleType::Seasonal => {
                    plan.start_date.is_some_and(|s| current >= s) && plan.end_date.is_some_and(|e| current <= e)
                }
                RateRuleType::Weekend => plan.days_of_week.0.contains(&iso_day),
                RateRuleType::Promo => false,
            };

            if matches_rule {
                let delta = apply_adjustment(&room_type.base_rate, plan.adjustment_type, &plan.adjustment_value);
                night_rate = (&night_rate + &delta).round(2);
                applied_rule = Some(plan.name.clone());
            }
        }

        subtotal = (&subtotal + &night_rate).round(2);
        nights.push(NightBreakdown {
            date: current.to_string(),
            rate: night_rate,
            applied_rule,
        });
        current = current.plus(1.days());
    }

    let mut discount_amount = dec("0.00");
    let mut promo_applied = None;
    let mut rate_plan_id = None;

    if let Some(promo) = matched_promo {
        let raw_discount = apply_adjustment(&subtotal, promo.adjustment_type, &promo.adjustment_value);
        discount_amount = raw_discount.min(subtotal.clone()).round(2);
        promo_applied = promo.promo_code.clone();
        rate_plan_id = Some(promo.id);
    }

    let net_room = (&subtotal - &discount_amount).round(2);
    let service_charge_amount = (&net_room * dec("0.10")).round(2);
    let taxable_base = (&net_room + &service_charge_amount).round(2);
    let tax_amount = (&taxable_base * dec("0.11")).round(2);
    let total_amount = (&taxable_base + &tax_amount).round(2);
    let average_nightly_rate = (&subtotal / Decimal::from(nights_count)).round(2);

    Ok(QuoteBreakdown {
        nights_count,
        nights,
        average_nightly_rate,
        subtotal,
        discount_amount,
        promo_applied,
        rate_plan_id,
        service_charge_amount,
        tax_amount,
        total_amount,
    })
}

pub async fn available_rooms_for_type(
    room_type_id: u64,
    check_in: Date,
    check_out: Date,
) -> laravel::Result<Vec<Room>> {
    let rooms = Room::query()
        .filter(Room::room_type_id.eq(room_type_id))
        .filter(Room::is_active.eq(true))
        .filter(Room::status.ne(RoomStatus::Maintenance))
        .order_by(Room::room_number.asc())
        .get()
        .await?;

    let overlapping = Reservation::query()
        .filter(Reservation::room_type_id.eq(room_type_id))
        .filter(Reservation::status.is_in([
            ReservationStatus::Pending,
            ReservationStatus::Confirmed,
            ReservationStatus::CheckedIn,
        ]))
        .filter(Reservation::check_in_date.lt(check_out))
        .filter(Reservation::check_out_date.gt(check_in))
        .get()
        .await?;

    let assigned_ids: HashSet<u64> = overlapping.iter().filter_map(|res| res.room_id).collect();
    let unassigned_count = overlapping.iter().filter(|res| res.room_id.is_none()).count();

    let mut free_rooms: Vec<Room> = rooms
        .into_iter()
        .filter(|room| !assigned_ids.contains(&room.id))
        .collect();

    // Prioritize clean Available rooms first so auto-assignment picks ready rooms.
    free_rooms.sort_by_key(|room| match room.status {
        RoomStatus::Available => 0,
        RoomStatus::Cleaning => 1,
        RoomStatus::Dirty => 2,
        RoomStatus::Occupied => 3,
        RoomStatus::Maintenance => 4,
    });

    if unassigned_count >= free_rooms.len() {
        return Ok(Vec::new());
    }

    let remaining = free_rooms.len() - unassigned_count;
    free_rooms.truncate(remaining);
    Ok(free_rooms)
}

pub async fn search_availability(
    check_in: Date,
    check_out: Date,
    adults: i32,
    children: i32,
    promo_code: Option<&str>,
) -> laravel::Result<Vec<AvailableRoomType>> {
    if check_out <= check_in {
        invalid!(check_out_date => "Check-out date must be after check-in date.");
    }

    let room_types = RoomType::query()
        .filter(RoomType::is_active.eq(true))
        .filter(RoomType::max_adults.ge(adults))
        .filter(RoomType::max_children.ge(children))
        .order_by(RoomType::base_rate.asc())
        .get()
        .await?;

    let mut results = Vec::with_capacity(room_types.len());
    for rt in room_types {
        let free_rooms = available_rooms_for_type(rt.id, check_in, check_out).await?;
        let candidate_room_ids: Vec<u64> = free_rooms.iter().map(|r| r.id).collect();
        let available_count = candidate_room_ids.len();

        // Only compute promo validation if promo_code is supplied; skip type-restricted promos cleanly if needed.
        let quote = match calculate_quote(&rt, check_in, check_out, promo_code).await {
            Ok(q) => q,
            Err(_) if promo_code.is_some() => calculate_quote(&rt, check_in, check_out, None).await?,
            Err(err) => return Err(err),
        };

        results.push(AvailableRoomType {
            room_type: rt,
            available_count,
            candidate_room_ids,
            quote,
        });
    }

    Ok(results)
}

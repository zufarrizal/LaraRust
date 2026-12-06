use laravel::auth::policy;
use laravel::db::Json;
use laravel::model::{Faker, HasMany, IntoCreate, create, factory, model};
use laravel::numeric::Decimal;
use laravel::time::Timestamp;

use crate::models::{Room, User};

#[model]
pub struct RoomType {
    pub id: u64,
    pub code: String,
    pub name: String,
    pub slug: String,
    pub description: String,
    pub base_rate: Decimal,
    #[default]
    pub max_adults: i32,
    #[default]
    pub max_children: i32,
    pub bed_configuration: String,
    #[default]
    pub area_sqm: i32,
    #[default]
    pub amenities: Json<Vec<String>>,
    pub image_url: Option<String>,
    #[default]
    pub is_active: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub rooms: HasMany<Room>,
}

pub struct RoomTypePolicy;

#[policy]
impl RoomTypePolicy {
    pub fn view_any(user: &User) -> bool {
        user.is_staff()
    }

    pub fn create(user: &User) -> bool {
        user.is_admin()
    }

    pub fn update(user: &User) -> bool {
        user.is_admin()
    }

    pub fn delete(user: &User) -> bool {
        user.is_admin()
    }
}

#[factory(RoomType)]
pub struct RoomTypeFactory;

impl RoomTypeFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<RoomType> {
        let code = format!("RM{}", fake.number(100_i32..=999_i32));
        create!(RoomType {
            code: code.clone(),
            name: format!("Suite {code}"),
            slug: format!("suite-{}", code.to_lowercase()),
            description: "Spacious guest room with panoramic city view and dedicated work desk.",
            base_rate: "180.00".parse::<Decimal>().unwrap(),
            max_adults: 2,
            max_children: 1,
            bed_configuration: "1 King Bed",
            area_sqm: 36,
            amenities: Json(vec![
                "High-Speed Wi-Fi".into(),
                "Rain Shower".into(),
                "Espresso Machine".into()
            ]),
            is_active: true,
        })
    }
}

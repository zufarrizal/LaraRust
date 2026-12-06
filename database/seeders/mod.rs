mod hotel;

use laravel::db::seeder;

pub use hotel::hotel as hotel_seeder;

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    hotel_seeder().await
}

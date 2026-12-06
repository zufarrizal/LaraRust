use laravel::testing::prelude::*;

#[laravel::test]
async fn the_welcome_page_renders(app: Application) -> laravel::Result<()> {
    app.command("migrate").await.assert_successful();
    app::seeders::hotel_seeder().await?;

    app.get("/")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Portal/Home")
        .has("availableRoomTypes");

    Ok(())
}

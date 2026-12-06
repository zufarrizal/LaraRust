use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("guests", |table| {
            table.id();
            table
                .foreign_id("user_id")
                .nullable()
                .constrained()
                .null_on_delete();
            table.string("full_name");
            table.string("email").index();
            table.string("phone").length(32);
            table.string("id_type").length(32).default("passport");
            table.string("id_number").length(64).nullable();
            table.string("nationality").length(64).default("Indonesia");
            table.string("vip_tier").length(32).default("standard").index();
            table.text("preferences_notes").nullable();
            table.timestamps();
        })
        .await
}

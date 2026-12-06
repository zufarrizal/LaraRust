use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("room_types", |table| {
            table.id();
            table.string("code").length(16).unique();
            table.string("name");
            table.string("slug").unique();
            table.text("description");
            table.decimal("base_rate", 12, 2);
            table.integer("max_adults").default(2);
            table.integer("max_children").default(1);
            table.string("bed_configuration");
            table.integer("area_sqm").default(32);
            table.json("amenities").default("[]");
            table.string("image_url").nullable();
            table.boolean("is_active").default(true).index();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("rooms", |table| {
            table.id();
            table
                .foreign_id("room_type_id")
                .constrained()
                .restrict_on_delete();
            table.string("room_number").length(16).unique();
            table.integer("floor").index();
            table
                .string("status")
                .length(32)
                .default("available")
                .index();
            table.text("housekeeping_notes").nullable();
            table.boolean("is_active").default(true);
            table.timestamps();
        })
        .await
}

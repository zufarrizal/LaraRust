use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("rate_plans", |table| {
            table.id();
            table
                .foreign_id("room_type_id")
                .nullable()
                .constrained()
                .cascade_on_delete();
            table.string("name");
            table.string("rule_type").length(32).index();
            table.string("promo_code").length(32).nullable().unique();
            table.string("adjustment_type").length(32);
            table.decimal("adjustment_value", 12, 2);
            table.date("start_date").nullable();
            table.date("end_date").nullable();
            table.json("days_of_week").default("[]");
            table.boolean("is_active").default(true).index();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("service_items", |table| {
            table.id();
            table.string("code").length(32).unique();
            table.string("name");
            table.string("category").length(32).index();
            table.decimal("unit_price", 12, 2);
            table.boolean("is_taxable").default(true);
            table.boolean("is_active").default(true).index();
            table.timestamps();
        })
        .await
}

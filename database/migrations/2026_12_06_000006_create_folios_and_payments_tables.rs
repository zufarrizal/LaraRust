use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("folio_items", |table| {
            table.id();
            table
                .foreign_id("reservation_id")
                .constrained()
                .cascade_on_delete();
            table
                .foreign_id("service_item_id")
                .nullable()
                .constrained()
                .null_on_delete();
            table.string("item_type").length(32).index();
            table.string("description");
            table.integer("quantity").default(1);
            table.decimal("unit_price", 12, 2);
            table.decimal("tax_amount", 12, 2).default("0.00");
            table.decimal("total_amount", 12, 2);
            table.date("posted_date");
            table
                .foreign_id("posted_by_user_id")
                .nullable()
                .references("users")
                .null_on_delete();
            table.boolean("is_voided").default(false).index();
            table.string("void_reason").nullable();
            table.timestamp("created_at").use_current();
        })
        .await?;

    tx.schema()
        .create("payments", |table| {
            table.id();
            table
                .foreign_id("reservation_id")
                .constrained()
                .cascade_on_delete();
            table.string("receipt_number").length(48).unique();
            table.string("payment_type").length(32).index();
            table.string("method").length(32).index();
            table.decimal("amount", 12, 2);
            table.string("reference_number").length(64).nullable();
            table.text("notes").nullable();
            table
                .foreign_id("received_by_user_id")
                .nullable()
                .references("users")
                .null_on_delete();
            table.timestamp("paid_at").use_current();
            table.timestamp("created_at").use_current();
        })
        .await
}

use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("housekeeping_tasks", |table| {
            table.id();
            table
                .foreign_id("room_id")
                .constrained()
                .cascade_on_delete();
            table
                .foreign_id("reservation_id")
                .nullable()
                .constrained()
                .null_on_delete();
            table
                .foreign_id("assigned_to_user_id")
                .nullable()
                .references("users")
                .null_on_delete();
            table.string("task_type").length(32).index();
            table.string("priority").length(32).default("normal").index();
            table.string("status").length(32).default("pending").index();
            table.text("notes").nullable();
            table.timestamp("started_at").nullable();
            table.timestamp("completed_at").nullable();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("night_audits", |table| {
            table.id();
            table.date("audit_date").unique();
            table.integer("rooms_available");
            table.integer("rooms_occupied");
            table.decimal("occupancy_rate", 6, 2);
            table.decimal("adr", 12, 2);
            table.decimal("revpar", 12, 2);
            table.decimal("room_revenue", 12, 2);
            table.decimal("extra_revenue", 12, 2);
            table.decimal("total_payments_collected", 12, 2);
            table.integer("unsettled_departures_count").default(0);
            table
                .foreign_id("closed_by_user_id")
                .nullable()
                .references("users")
                .null_on_delete();
            table.timestamp("closed_at").use_current();
        })
        .await
}

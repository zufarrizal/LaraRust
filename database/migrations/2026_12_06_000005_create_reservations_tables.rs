use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("reservations", |table| {
            table.id();
            table.string("booking_code").length(32).unique();
            table
                .foreign_id("guest_id")
                .constrained()
                .restrict_on_delete();
            table
                .foreign_id("room_type_id")
                .constrained()
                .restrict_on_delete();
            table
                .foreign_id("room_id")
                .nullable()
                .constrained()
                .null_on_delete();
            table
                .foreign_id("rate_plan_id")
                .nullable()
                .constrained()
                .null_on_delete();
            table.string("source").length(32).default("website");
            table
                .string("status")
                .length(32)
                .default("confirmed")
                .index();
            table.date("check_in_date").index();
            table.date("check_out_date").index();
            table.timestamp("actual_checked_in_at").nullable();
            table.timestamp("actual_checked_out_at").nullable();
            table.integer("adults").default(2);
            table.integer("children").default(0);
            table.decimal("nightly_rate_snapshot", 12, 2);
            table.decimal("subtotal_amount", 12, 2);
            table.decimal("discount_amount", 12, 2).default("0.00");
            table.decimal("service_charge_amount", 12, 2).default("0.00");
            table.decimal("tax_amount", 12, 2).default("0.00");
            table.decimal("total_amount", 12, 2);
            table.text("special_requests").nullable();
            table
                .foreign_id("created_by_user_id")
                .nullable()
                .references("users")
                .null_on_delete();
            table.timestamps();

            table.index(["status", "check_in_date", "check_out_date"]);
        })
        .await?;

    tx.schema()
        .create("reservation_status_logs", |table| {
            table.id();
            table
                .foreign_id("reservation_id")
                .constrained()
                .cascade_on_delete();
            table.string("from_status").length(32).nullable();
            table.string("to_status").length(32);
            table
                .foreign_id("changed_by_user_id")
                .nullable()
                .references("users")
                .null_on_delete();
            table.text("reason").nullable();
            table.timestamp("created_at").use_current();
        })
        .await
}

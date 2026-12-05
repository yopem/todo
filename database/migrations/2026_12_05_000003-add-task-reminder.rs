use laravel::db::{AnyTransaction, col};

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("tasks", |table| {
            table.integer("reminder_minutes").nullable();
            table.check(
                "tasks_reminder_requires_schedule",
                col("reminder_minutes").is_null()
                    | (col("reminder_minutes").between(0, 10080)
                        & col("due_date").is_not_null()
                        & col("due_time").is_not_null()),
            );
        })
        .await
}

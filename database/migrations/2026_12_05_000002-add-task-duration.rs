use laravel::db::{AnyTransaction, col};

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("tasks", |table| {
            table.integer("duration_minutes").nullable();
            table.check(
                "tasks_duration_requires_schedule",
                col("duration_minutes").is_null()
                    | (col("duration_minutes").between(1, 1440)
                        & col("due_date").is_not_null()
                        & col("due_time").is_not_null()),
            );
        })
        .await
}

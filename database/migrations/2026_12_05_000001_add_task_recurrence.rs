use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("tasks", |table| {
            table.string("recurrence").length(7).nullable();
            table.boolean("recurrence_advanced").default(false);
        })
        .await
}

use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("task_comments", |table| {
            table.text("id").primary();
            table.text("task_id");
            table.text("user_id").index();
            table.text("body");
            table.timestamp("created_at");
            table.timestamp("updated_at");
            table.foreign(["task_id"]).references("tasks", ["id"]).cascade_on_delete();
            table.foreign(["user_id"]).references("users", ["id"]).cascade_on_delete();
            table.index(["task_id", "created_at", "id"]);
        })
        .await
}

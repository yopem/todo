use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("saved_filters", |table| {
            table.text("id").primary();
            table.text("workspace_id");
            table.foreign(["workspace_id"]).references("workspaces", ["id"]).cascade_on_delete();
            table.text("user_id");
            table.foreign(["user_id"]).references("users", ["id"]).cascade_on_delete();
            table.string("name").length(100);
            table.string("expression").length(500);
            table.timestamp("created_at");
            table.timestamp("updated_at");
            table.index(["user_id", "workspace_id"]);
        })
        .await
}

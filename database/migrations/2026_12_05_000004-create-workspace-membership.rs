use laravel::db::{AnyTransaction, col};

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("workspaces", |table| {
            table.id();
            table.string("name");
            table.timestamp("created_at");
            table.timestamp("updated_at");
        })
        .await?;

    tx.schema()
        .create("workspace_members", |table| {
            table.id();
            table.foreign_id("workspace_id").constrained().cascade_on_delete();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("role");
            table.timestamp("created_at");
            table.timestamp("updated_at");
            table.unique(["workspace_id", "user_id"]);
            table.index("user_id");
            table.check(
                "workspace_members_role_check",
                col("role").eq("owner") | col("role").eq("member"),
            );
        })
        .await
}

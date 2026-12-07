use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query(
        "CREATE TABLE project_templates (
            id text PRIMARY KEY CHECK (id ~ '^[A-Za-z0-9]{21}$'),
            workspace_id text NOT NULL REFERENCES workspaces (id) ON DELETE CASCADE,
            owner_id text NOT NULL REFERENCES users (id) ON DELETE CASCADE,
            name varchar(255) NOT NULL,
            snapshot jsonb NOT NULL
        );
        CREATE INDEX project_templates_workspace_owner_index ON project_templates (workspace_id, owner_id);",
    )
    .unprepared()
    .await?;
    Ok(())
}

use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query(
        "ALTER TABLE tasks ADD COLUMN assignee_id text;
        ALTER TABLE tasks ADD FOREIGN KEY (workspace_id, assignee_id)
            REFERENCES workspace_members (workspace_id, user_id) ON DELETE SET NULL (assignee_id);
        CREATE INDEX tasks_workspace_assignee_index ON tasks (workspace_id, assignee_id)
            WHERE assignee_id IS NOT NULL;",
    )
    .unprepared()
    .await?;
    Ok(())
}

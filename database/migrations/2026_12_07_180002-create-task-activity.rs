use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query(
        "CREATE TABLE task_activity (
            id bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
            workspace_id text NOT NULL,
            task_id text NOT NULL,
            actor_id text REFERENCES users (id) ON DELETE SET NULL,
            action varchar(16) NOT NULL CHECK (action IN ('created', 'updated', 'completed', 'reopened', 'trashed', 'restored')),
            captured_at timestamptz NOT NULL,
            FOREIGN KEY (workspace_id, task_id) REFERENCES tasks (workspace_id, id) ON DELETE CASCADE
        );
        CREATE INDEX task_activity_workspace_id_index ON task_activity (workspace_id, id DESC);
        CREATE INDEX task_activity_task_id_index ON task_activity (task_id);
        CREATE INDEX task_activity_actor_id_index ON task_activity (actor_id);",
    )
    .unprepared()
    .await?;
    Ok(())
}

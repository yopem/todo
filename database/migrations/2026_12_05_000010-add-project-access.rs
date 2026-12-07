use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query(
        "ALTER TABLE projects ADD COLUMN restricted boolean NOT NULL DEFAULT false;
        ALTER TABLE workspace_members ADD UNIQUE (workspace_id, id);
        CREATE TABLE project_members (
            workspace_id text NOT NULL,
            project_id text NOT NULL,
            membership_id text NOT NULL,
            PRIMARY KEY (membership_id, project_id),
            FOREIGN KEY (workspace_id, project_id) REFERENCES projects (workspace_id, id) ON DELETE CASCADE,
            FOREIGN KEY (workspace_id, membership_id) REFERENCES workspace_members (workspace_id, id) ON DELETE CASCADE
        );
        CREATE INDEX project_members_project_id_index ON project_members (project_id);",
    )
    .unprepared()
    .await?;
    Ok(())
}

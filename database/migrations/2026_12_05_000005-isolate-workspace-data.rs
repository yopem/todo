use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query(
        "ALTER TABLE projects ADD COLUMN workspace_id bigint;
         ALTER TABLE sections ADD COLUMN workspace_id bigint;
         ALTER TABLE labels ADD COLUMN workspace_id bigint;
         ALTER TABLE tasks ADD COLUMN workspace_id bigint;
         ALTER TABLE label_task ADD COLUMN workspace_id bigint;

         DO $$
         DECLARE legacy_id bigint;
         BEGIN
             IF NOT EXISTS (SELECT 1 FROM projects)
                AND NOT EXISTS (SELECT 1 FROM labels)
                AND NOT EXISTS (SELECT 1 FROM tasks) THEN
                 RETURN;
             END IF;

             INSERT INTO workspaces (name, created_at, updated_at)
             VALUES ('Legacy workspace', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP)
             RETURNING id INTO legacy_id;

             UPDATE projects SET workspace_id = legacy_id;
             UPDATE sections SET workspace_id = legacy_id;
             UPDATE labels SET workspace_id = legacy_id;
             UPDATE tasks SET workspace_id = legacy_id;
             UPDATE label_task SET workspace_id = legacy_id;
         END $$;

         ALTER TABLE projects
             ALTER COLUMN workspace_id SET NOT NULL,
             ADD FOREIGN KEY (workspace_id) REFERENCES workspaces (id) ON DELETE CASCADE,
             ADD UNIQUE (workspace_id, id);
         ALTER TABLE labels
             ALTER COLUMN workspace_id SET NOT NULL,
             ADD FOREIGN KEY (workspace_id) REFERENCES workspaces (id) ON DELETE CASCADE,
             ADD UNIQUE (workspace_id, id);
         ALTER TABLE sections
             ALTER COLUMN workspace_id SET NOT NULL,
             DROP CONSTRAINT sections_project_id_foreign,
             ADD FOREIGN KEY (workspace_id, project_id) REFERENCES projects (workspace_id, id) ON DELETE CASCADE,
             ADD UNIQUE (workspace_id, id);
         ALTER TABLE tasks
             ALTER COLUMN workspace_id SET NOT NULL,
             DROP CONSTRAINT tasks_project_id_foreign,
             DROP CONSTRAINT tasks_section_id_foreign,
             DROP CONSTRAINT tasks_parent_id_foreign,
             ADD FOREIGN KEY (workspace_id) REFERENCES workspaces (id) ON DELETE CASCADE,
             ADD FOREIGN KEY (workspace_id, project_id) REFERENCES projects (workspace_id, id) ON DELETE CASCADE,
             ADD FOREIGN KEY (workspace_id, section_id) REFERENCES sections (workspace_id, id) ON DELETE SET NULL (section_id),
             ADD FOREIGN KEY (workspace_id, parent_id) REFERENCES tasks (workspace_id, id) ON DELETE CASCADE,
             ADD UNIQUE (workspace_id, id);
         ALTER TABLE label_task
             ALTER COLUMN workspace_id SET NOT NULL,
             DROP CONSTRAINT label_task_task_id_foreign,
             DROP CONSTRAINT label_task_label_id_foreign,
             ADD FOREIGN KEY (workspace_id, task_id) REFERENCES tasks (workspace_id, id) ON DELETE CASCADE,
             ADD FOREIGN KEY (workspace_id, label_id) REFERENCES labels (workspace_id, id) ON DELETE CASCADE;",
    )
    .unprepared()
    .await?;
    Ok(())
}

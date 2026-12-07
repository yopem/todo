use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query("ALTER TABLE tasks ADD COLUMN reminder_offsets jsonb NOT NULL DEFAULT '[]'")
        .statement()
        .await?;
    tx.query("UPDATE tasks SET reminder_offsets = jsonb_build_array(reminder_minutes) WHERE reminder_minutes IS NOT NULL")
        .statement()
        .await?;
    tx.query("DROP VIEW active_planner_tasks").statement().await?;
    tx.query(
        r#"ALTER TABLE tasks DROP COLUMN reminder_minutes,
           ADD CONSTRAINT tasks_reminders_valid CHECK (
               jsonb_typeof(reminder_offsets) = 'array'
               AND (reminder_offsets = '[]' OR (due_date IS NOT NULL AND due_time IS NOT NULL))
               AND NOT jsonb_path_exists(reminder_offsets,
                   '$[*] ? (@.type() != "number" || @ < 0 || @ > 10080 || @ != @.floor())')
           )"#,
    )
    .statement()
    .await?;
    tx.query(
        "CREATE VIEW active_planner_tasks AS
        WITH RECURSIVE visible AS (
            SELECT tasks.* FROM tasks
            WHERE status = 'active' AND parent_id IS NULL
              AND (project_id IS NULL OR EXISTS (SELECT 1 FROM projects WHERE id = tasks.project_id AND status = 'active'))
              AND (section_id IS NULL OR EXISTS (SELECT 1 FROM sections WHERE id = tasks.section_id AND status = 'active'))
            UNION ALL
            SELECT tasks.* FROM tasks JOIN visible ON tasks.parent_id = visible.id
            WHERE tasks.status = 'active'
              AND (tasks.project_id IS NULL OR EXISTS (SELECT 1 FROM projects WHERE id = tasks.project_id AND status = 'active'))
              AND (tasks.section_id IS NULL OR EXISTS (SELECT 1 FROM sections WHERE id = tasks.section_id AND status = 'active'))
        ) SELECT * FROM visible",
    )
    .statement()
    .await?;
    Ok(())
}

use laravel::db::{AnyTransaction, sqlx::AssertSqlSafe};

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    for table in ["projects", "sections", "labels", "tasks"] {
        tx.query(AssertSqlSafe(format!(
            "ALTER TABLE {table}
                ADD COLUMN status text NOT NULL DEFAULT 'active' CHECK (status IN ('active', 'draft', 'in_trash')),
                ADD COLUMN trashed_from_draft boolean NOT NULL DEFAULT false,
                ADD CHECK (status = 'in_trash' OR NOT trashed_from_draft)"
        )))
        .statement()
        .await?;
    }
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
    .statement().await?;
    Ok(())
}

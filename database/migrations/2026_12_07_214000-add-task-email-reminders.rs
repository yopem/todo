use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query(
        "CREATE TABLE task_email_subscriptions (
            workspace_id text NOT NULL,
            task_id text NOT NULL,
            user_id text NOT NULL,
            timezone text NOT NULL,
            enabled_at timestamptz NOT NULL,
            PRIMARY KEY (workspace_id, task_id, user_id),
            FOREIGN KEY (workspace_id, task_id) REFERENCES tasks (workspace_id, id) ON DELETE CASCADE,
            FOREIGN KEY (workspace_id, user_id) REFERENCES workspace_members (workspace_id, user_id) ON DELETE CASCADE
        );
        CREATE INDEX task_email_subscriptions_member ON task_email_subscriptions (workspace_id, user_id);
        CREATE TABLE task_email_attempts (
            task_id text NOT NULL REFERENCES tasks (id) ON DELETE CASCADE,
            user_id text NOT NULL REFERENCES users (id) ON DELETE CASCADE,
            due_date varchar(10) NOT NULL,
            due_time varchar(5) NOT NULL,
            minutes_before integer NOT NULL,
            claimed_at timestamptz NOT NULL DEFAULT clock_timestamp(),
            PRIMARY KEY (task_id, user_id, due_date, due_time, minutes_before)
        );
        CREATE VIEW task_email_occurrences AS
        SELECT subscription.workspace_id, subscription.task_id, subscription.user_id,
               subscription.enabled_at, task.due_date, task.due_time, task.title, item.value::integer AS minutes_before,
               CASE WHEN task.due_date >= '0001-01-01' THEN
                   ((task.due_date::date + task.due_time::time) AT TIME ZONE subscription.timezone)
                     - make_interval(mins => item.value::integer)
               END AS send_at
        FROM task_email_subscriptions subscription
        JOIN active_planner_tasks task ON (task.workspace_id, task.id) = (subscription.workspace_id, subscription.task_id)
        CROSS JOIN LATERAL jsonb_array_elements_text(task.reminder_offsets) AS item(value)
        WHERE NOT task.completed AND task.due_date IS NOT NULL AND task.due_time IS NOT NULL;",
    )
    .unprepared()
    .await?;
    Ok(())
}

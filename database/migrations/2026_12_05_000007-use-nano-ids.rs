use laravel::db::{AnyTransaction, sqlx::AssertSqlSafe};
use nid::{Nanoid, alphabet::Base62Alphabet};

const COLUMNS: &[(&str, &[(&str, &str)])] = &[
    ("users", &[("id", "users")]),
    ("workspaces", &[("id", "workspaces")]),
    (
        "workspace_members",
        &[
            ("id", "workspace_members"),
            ("workspace_id", "workspaces"),
            ("user_id", "users"),
        ],
    ),
    ("projects", &[("id", "projects"), ("workspace_id", "workspaces")]),
    (
        "sections",
        &[
            ("id", "sections"),
            ("workspace_id", "workspaces"),
            ("project_id", "projects"),
        ],
    ),
    ("labels", &[("id", "labels"), ("workspace_id", "workspaces")]),
    (
        "tasks",
        &[
            ("id", "tasks"),
            ("workspace_id", "workspaces"),
            ("project_id", "projects"),
            ("section_id", "sections"),
            ("parent_id", "tasks"),
        ],
    ),
    (
        "label_task",
        &[
            ("workspace_id", "workspaces"),
            ("task_id", "tasks"),
            ("label_id", "labels"),
        ],
    ),
    ("sessions", &[("user_id", "users")]),
    ("calendar_sync_connections", &[("workspace_id", "workspaces")]),
    (
        "calendar_sync_events",
        &[("workspace_id", "workspaces"), ("task_id", "tasks")],
    ),
];

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    let tables = COLUMNS.iter().map(|(table, _)| *table).collect::<Vec<_>>().join(", ");
    tx.query(AssertSqlSafe(format!("LOCK TABLE {tables} IN ACCESS EXCLUSIVE MODE")))
        .statement()
        .await?;
    tx.query("CREATE TEMP TABLE todo_id_map (resource text, old_id bigint, new_id text UNIQUE, PRIMARY KEY (resource, old_id)) ON COMMIT DROP")
        .statement().await?;
    for &(resource, columns) in COLUMNS {
        if columns.first().is_none_or(|(column, _)| *column != "id") {
            continue;
        }
        let ids = match resource {
            "tasks" => "SELECT id FROM tasks UNION SELECT task_id FROM calendar_sync_events".to_owned(),
            "users" => "SELECT id FROM users UNION SELECT user_id FROM sessions WHERE user_id IS NOT NULL".to_owned(),
            _ => format!("SELECT id FROM {resource}"),
        };
        let mut last_id = None::<i64>;
        loop {
            let query =
                format!("SELECT id FROM ({ids}) AS ids WHERE $1::bigint IS NULL OR id > $1 ORDER BY id LIMIT 1000");
            let batch = tx.query(AssertSqlSafe(query)).bind(last_id).select_as::<i64>().await?;
            let Some(id) = batch.last() else { break };
            last_id = Some(*id);
            let rows: Vec<_> = batch
                .into_iter()
                .map(|old_id| serde_json::json!({"old_id": old_id, "new_id": Nanoid::<21, Base62Alphabet>::new().to_string()}))
                .collect();
            let rows = serde_json::Value::Array(rows).to_string();
            tx.query("INSERT INTO todo_id_map SELECT $1, old_id, new_id FROM jsonb_to_recordset($2::text::jsonb) AS ids(old_id bigint, new_id text)")
                .bind(resource).bind(rows).statement().await?;
        }
    }
    tx.query(
        "CREATE FUNCTION pg_temp.todo_id(resource_name text, legacy_id bigint) RETURNS text
            LANGUAGE SQL STABLE STRICT AS $$
                SELECT new_id FROM todo_id_map WHERE resource = resource_name AND old_id = legacy_id
            $$;
        CREATE TEMP TABLE todo_id_foreign_keys ON COMMIT DROP AS
            SELECT conrelid::regclass AS target, conname AS name, pg_get_constraintdef(oid) AS definition
            FROM pg_constraint
            WHERE contype = 'f' AND confrelid IN (
                'users'::regclass, 'workspaces'::regclass, 'workspace_members'::regclass,
                'projects'::regclass, 'sections'::regclass, 'labels'::regclass, 'tasks'::regclass,
                'calendar_sync_connections'::regclass
            );
        DO $$ DECLARE fk record; BEGIN
            FOR fk IN SELECT * FROM todo_id_foreign_keys LOOP
                EXECUTE format('ALTER TABLE %s DROP CONSTRAINT %I', fk.target, fk.name);
            END LOOP;
        END $$;",
    )
    .unprepared()
    .await?;
    tx.query("ALTER TABLE tasks ADD COLUMN legacy_calendar_uid text; UPDATE tasks SET legacy_calendar_uid = 'task-' || id || '@todo.local'").unprepared().await?;
    for table in ["projects", "sections", "labels", "tasks"] {
        tx.query(AssertSqlSafe(format!(
            "ALTER TABLE {table} ADD COLUMN sort_created_at timestamptz NOT NULL DEFAULT clock_timestamp();
            WITH ordered AS (SELECT id, row_number() OVER (ORDER BY id) AS position FROM {table})
            UPDATE {table} SET sort_created_at = timestamp with time zone '2000-01-01 00:00:00+00' + ordered.position * interval '1 microsecond'
            FROM ordered WHERE {table}.id = ordered.id"
        ))).unprepared().await?;
    }
    for &(table, columns) in COLUMNS {
        let mut alterations = Vec::new();
        if columns.first().is_some_and(|(column, _)| *column == "id") {
            alterations.push("ALTER COLUMN id DROP DEFAULT".to_owned());
        }
        alterations.extend(columns.iter().map(|(column, resource)| {
            format!("ALTER COLUMN {column} TYPE text USING pg_temp.todo_id('{resource}', {column})")
        }));
        tx.query(AssertSqlSafe(format!("ALTER TABLE {table} {}", alterations.join(", "))))
            .statement()
            .await?;
        if columns.first().is_some_and(|(column, _)| *column == "id") {
            tx.query(AssertSqlSafe(format!(
                "ALTER TABLE {table} ADD CHECK (id ~ '^[A-Za-z0-9_-]{{21}}$');
                 DROP SEQUENCE IF EXISTS {table}_id_seq"
            )))
            .unprepared()
            .await?;
        }
    }
    tx.query(
        "DO $$ DECLARE fk record; BEGIN
            FOR fk IN SELECT * FROM todo_id_foreign_keys LOOP
                EXECUTE format('ALTER TABLE %s ADD CONSTRAINT %I %s', fk.target, fk.name, fk.definition);
            END LOOP;
        END $$;
        DROP FUNCTION pg_temp.todo_id(text, bigint);",
    )
    .unprepared()
    .await?;
    Ok(())
}

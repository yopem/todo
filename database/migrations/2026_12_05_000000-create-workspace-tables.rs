use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query(
        "CREATE TABLE workspaces (
            id text PRIMARY KEY CHECK (id ~ '^[A-Za-z0-9]{21}$'),
            name varchar(255) NOT NULL,
            created_at timestamptz NOT NULL,
            updated_at timestamptz NOT NULL
        );
        CREATE TABLE workspace_members (
            id text PRIMARY KEY CHECK (id ~ '^[A-Za-z0-9]{21}$'),
            workspace_id text NOT NULL REFERENCES workspaces (id) ON DELETE CASCADE,
            user_id text NOT NULL REFERENCES users (id) ON DELETE CASCADE,
            role varchar(255) NOT NULL CHECK (role IN ('owner', 'member')),
            created_at timestamptz NOT NULL,
            updated_at timestamptz NOT NULL,
            UNIQUE (workspace_id, user_id)
        );
        CREATE INDEX workspace_members_user_id_index ON workspace_members (user_id);
        CREATE TABLE projects (
            id text PRIMARY KEY CHECK (id ~ '^[A-Za-z0-9]{21}$'),
            workspace_id text NOT NULL REFERENCES workspaces (id) ON DELETE CASCADE,
            name varchar(255) NOT NULL,
            color varchar(32) NOT NULL,
            sort_created_at timestamptz NOT NULL DEFAULT clock_timestamp(),
            UNIQUE (workspace_id, id)
        );
        CREATE TABLE sections (
            id text PRIMARY KEY CHECK (id ~ '^[A-Za-z0-9]{21}$'),
            workspace_id text NOT NULL,
            project_id text NOT NULL,
            name varchar(255) NOT NULL,
            sort_created_at timestamptz NOT NULL DEFAULT clock_timestamp(),
            FOREIGN KEY (workspace_id, project_id) REFERENCES projects (workspace_id, id) ON DELETE CASCADE,
            UNIQUE (workspace_id, id)
        );
        CREATE INDEX sections_project_id_index ON sections (project_id);
        CREATE TABLE labels (
            id text PRIMARY KEY CHECK (id ~ '^[A-Za-z0-9]{21}$'),
            workspace_id text NOT NULL REFERENCES workspaces (id) ON DELETE CASCADE,
            name varchar(255) NOT NULL,
            color varchar(32) NOT NULL,
            sort_created_at timestamptz NOT NULL DEFAULT clock_timestamp(),
            UNIQUE (workspace_id, id)
        );
        CREATE TABLE tasks (
            id text PRIMARY KEY CHECK (id ~ '^[A-Za-z0-9]{21}$'),
            workspace_id text NOT NULL REFERENCES workspaces (id) ON DELETE CASCADE,
            project_id text,
            section_id text,
            parent_id text,
            title varchar(255) NOT NULL,
            description text,
            due_date varchar(10),
            due_time varchar(5),
            priority smallint NOT NULL CHECK (priority BETWEEN 1 AND 4),
            completed boolean NOT NULL,
            sort_created_at timestamptz NOT NULL DEFAULT clock_timestamp(),
            UNIQUE (workspace_id, id),
            FOREIGN KEY (workspace_id, project_id) REFERENCES projects (workspace_id, id) ON DELETE CASCADE,
            FOREIGN KEY (workspace_id, section_id) REFERENCES sections (workspace_id, id) ON DELETE SET NULL (section_id),
            FOREIGN KEY (workspace_id, parent_id) REFERENCES tasks (workspace_id, id) ON DELETE CASCADE
        );
        CREATE INDEX tasks_project_id_index ON tasks (project_id);
        CREATE INDEX tasks_section_id_index ON tasks (section_id);
        CREATE INDEX tasks_parent_id_index ON tasks (parent_id);
        CREATE TABLE label_task (
            workspace_id text NOT NULL,
            task_id text NOT NULL,
            label_id text NOT NULL,
            UNIQUE (task_id, label_id),
            FOREIGN KEY (workspace_id, task_id) REFERENCES tasks (workspace_id, id) ON DELETE CASCADE,
            FOREIGN KEY (workspace_id, label_id) REFERENCES labels (workspace_id, id) ON DELETE CASCADE
        );
        CREATE INDEX label_task_label_id_index ON label_task (label_id);",
    )
    .unprepared()
    .await?;
    Ok(())
}

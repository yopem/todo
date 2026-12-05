use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query(
        "CREATE TABLE calendar_sync_connections (
            workspace_id bigint PRIMARY KEY REFERENCES workspaces (id) ON DELETE RESTRICT,
            collection_url text NOT NULL,
            username text NOT NULL,
            namespace uuid NOT NULL UNIQUE DEFAULT gen_random_uuid(),
            running boolean NOT NULL DEFAULT false
        );
        CREATE UNIQUE INDEX calendar_sync_collection ON calendar_sync_connections (md5(collection_url));
        CREATE TABLE calendar_sync_events (
            workspace_id bigint NOT NULL REFERENCES calendar_sync_connections (workspace_id) ON DELETE CASCADE,
            task_id bigint NOT NULL,
            href text NOT NULL,
            uid text NOT NULL,
            accepted text,
            pending text,
            CHECK (accepted IS NOT NULL OR pending IS NOT NULL),
            PRIMARY KEY (workspace_id, task_id)
        );
        CREATE UNIQUE INDEX calendar_sync_event_href ON calendar_sync_events (workspace_id, md5(href));
        CREATE UNIQUE INDEX calendar_sync_event_uid ON calendar_sync_events (workspace_id, md5(uid));",
    )
    .unprepared()
    .await?;
    Ok(())
}

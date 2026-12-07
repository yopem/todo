use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query(
        "ALTER TABLE tasks ADD COLUMN repeat_from_completion boolean NOT NULL DEFAULT false
            CHECK (NOT repeat_from_completion OR recurrence IS NOT NULL)",
    )
    .unprepared()
    .await?;
    Ok(())
}

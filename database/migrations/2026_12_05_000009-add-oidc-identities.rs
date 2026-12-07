use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query(
        "CREATE TABLE oidc_identities (
            issuer text NOT NULL,
            subject text NOT NULL,
            user_id text NOT NULL REFERENCES users (id) ON DELETE CASCADE,
            PRIMARY KEY (issuer, subject),
            UNIQUE (issuer, user_id)
        )",
    )
    .unprepared()
    .await?;
    Ok(())
}

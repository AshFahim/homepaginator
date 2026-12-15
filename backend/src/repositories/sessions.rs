use chrono::{DateTime, Utc};
use sqlx::PgExecutor;
use uuid::Uuid;

pub struct ValidSession {
    pub id: Uuid,
    pub user_id: Uuid,
    pub last_seen_at: DateTime<Utc>,
}

pub async fn insert(
    db: impl PgExecutor<'_>,
    id: Uuid,
    user_id: Uuid,
    token_hash: &[u8],
    user_agent: Option<&str>,
    expires_at: DateTime<Utc>,
) -> sqlx::Result<()> {
    sqlx::query!(
        "INSERT INTO sessions (id, user_id, token_hash, user_agent, expires_at) VALUES ($1, $2, $3, $4, $5)",
        id,
        user_id,
        token_hash,
        user_agent,
        expires_at
    )
    .execute(db)
    .await?;
    Ok(())
}

/// A session is valid while not past its absolute expiry, not idle for longer than
/// `idle_cutoff`, and its user is not deleted.
pub async fn find_valid(
    db: impl PgExecutor<'_>,
    token_hash: &[u8],
    idle_cutoff: DateTime<Utc>,
) -> sqlx::Result<Option<ValidSession>> {
    sqlx::query_as!(
        ValidSession,
        r#"SELECT s.id, s.user_id, s.last_seen_at
           FROM sessions s JOIN users u ON u.id = s.user_id
           WHERE s.token_hash = $1 AND s.expires_at > now() AND s.last_seen_at > $2 AND u.deleted_at IS NULL"#,
        token_hash,
        idle_cutoff
    )
    .fetch_optional(db)
    .await
}

pub async fn touch(db: impl PgExecutor<'_>, id: Uuid) -> sqlx::Result<()> {
    sqlx::query!("UPDATE sessions SET last_seen_at = now() WHERE id = $1", id).execute(db).await?;
    Ok(())
}

pub async fn delete(db: impl PgExecutor<'_>, id: Uuid) -> sqlx::Result<()> {
    sqlx::query!("DELETE FROM sessions WHERE id = $1", id).execute(db).await?;
    Ok(())
}

pub async fn delete_for_user(db: impl PgExecutor<'_>, user_id: Uuid, keep: Option<Uuid>) -> sqlx::Result<u64> {
    let result = sqlx::query!(
        "DELETE FROM sessions WHERE user_id = $1 AND ($2::uuid IS NULL OR id <> $2)",
        user_id,
        keep
    )
    .execute(db)
    .await?;
    Ok(result.rows_affected())
}

pub async fn purge_expired(db: impl PgExecutor<'_>, idle_cutoff: DateTime<Utc>) -> sqlx::Result<u64> {
    let result = sqlx::query!("DELETE FROM sessions WHERE expires_at <= now() OR last_seen_at <= $1", idle_cutoff)
        .execute(db)
        .await?;
    Ok(result.rows_affected())
}

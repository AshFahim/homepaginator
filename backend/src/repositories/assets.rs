use sqlx::{PgConnection, PgExecutor};
use uuid::Uuid;

use crate::models::Asset;

pub struct NewAsset<'a> {
    pub id: Uuid,
    pub user_id: Uuid,
    pub homepage_id: Option<Uuid>,
    pub kind: &'a str,
    pub storage_key: &'a str,
    pub original_filename: &'a str,
    pub content_type: &'a str,
    pub file_size: i64,
    pub width: Option<i32>,
    pub height: Option<i32>,
    pub sha256: &'a str,
}

pub async fn insert(db: impl PgExecutor<'_>, a: NewAsset<'_>) -> sqlx::Result<Asset> {
    sqlx::query_as!(
        Asset,
        r#"INSERT INTO homepage_assets
             (id, user_id, homepage_id, kind, storage_key, original_filename, content_type, file_size, width, height, sha256)
           VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)
           ON CONFLICT ON CONSTRAINT uq_homepage_assets_storage_key
             DO UPDATE SET original_filename = homepage_assets.original_filename
           RETURNING id, user_id, homepage_id, kind, storage_key, original_filename, content_type, file_size,
                     width, height, created_at"#,
        a.id,
        a.user_id,
        a.homepage_id,
        a.kind,
        a.storage_key,
        a.original_filename,
        a.content_type,
        a.file_size,
        a.width,
        a.height,
        a.sha256
    )
    .fetch_one(db)
    .await
}

pub async fn list_for_user(db: impl PgExecutor<'_>, user_id: Uuid, kind: &str) -> sqlx::Result<Vec<Asset>> {
    sqlx::query_as!(
        Asset,
        r#"SELECT id, user_id, homepage_id, kind, storage_key, original_filename, content_type, file_size,
                  width, height, created_at
           FROM homepage_assets WHERE user_id = $1 AND kind = $2 ORDER BY created_at DESC LIMIT 500"#,
        user_id,
        kind
    )
    .fetch_all(db)
    .await
}

pub async fn find_owned(db: impl PgExecutor<'_>, id: Uuid, user_id: Uuid) -> sqlx::Result<Option<Asset>> {
    sqlx::query_as!(
        Asset,
        r#"SELECT id, user_id, homepage_id, kind, storage_key, original_filename, content_type, file_size,
                  width, height, created_at
           FROM homepage_assets WHERE id = $1 AND user_id = $2"#,
        id,
        user_id
    )
    .fetch_optional(db)
    .await
}

pub async fn find_by_key(db: impl PgExecutor<'_>, storage_key: &str) -> sqlx::Result<Option<Asset>> {
    sqlx::query_as!(
        Asset,
        r#"SELECT id, user_id, homepage_id, kind, storage_key, original_filename, content_type, file_size,
                  width, height, created_at
           FROM homepage_assets WHERE storage_key = $1"#,
        storage_key
    )
    .fetch_optional(db)
    .await
}

pub async fn owned_ids(db: impl PgExecutor<'_>, user_id: Uuid, ids: &[Uuid]) -> sqlx::Result<Vec<Uuid>> {
    sqlx::query_scalar!("SELECT id FROM homepage_assets WHERE user_id = $1 AND id = ANY($2)", user_id, ids)
        .fetch_all(db)
        .await
}

/// Deletes the row and queues its storage object for deletion, atomically.
pub async fn delete_and_queue(db: &mut PgConnection, id: Uuid) -> sqlx::Result<()> {
    sqlx::query!(
        r#"WITH d AS (DELETE FROM homepage_assets WHERE id = $1 RETURNING storage_key)
           INSERT INTO asset_deletions (storage_key) SELECT storage_key FROM d ON CONFLICT DO NOTHING"#,
        id
    )
    .execute(db)
    .await?;
    Ok(())
}

pub async fn queue_all_for_user(db: &mut PgConnection, user_id: Uuid) -> sqlx::Result<()> {
    sqlx::query!(
        r#"WITH d AS (DELETE FROM homepage_assets WHERE user_id = $1 RETURNING storage_key)
           INSERT INTO asset_deletions (storage_key) SELECT storage_key FROM d ON CONFLICT DO NOTHING"#,
        user_id
    )
    .execute(db)
    .await?;
    Ok(())
}

pub async fn take_deletions(db: impl PgExecutor<'_>, limit: i64) -> sqlx::Result<Vec<String>> {
    sqlx::query_scalar!("SELECT storage_key FROM asset_deletions ORDER BY queued_at LIMIT $1", limit)
        .fetch_all(db)
        .await
}

pub async fn finish_deletion(db: impl PgExecutor<'_>, storage_key: &str) -> sqlx::Result<()> {
    sqlx::query!("DELETE FROM asset_deletions WHERE storage_key = $1", storage_key).execute(db).await?;
    Ok(())
}

pub async fn find_by_id(db: impl PgExecutor<'_>, id: Uuid) -> sqlx::Result<Option<Asset>> {
    sqlx::query_as!(
        Asset,
        r#"SELECT id, user_id, homepage_id, kind, storage_key, original_filename, content_type, file_size,
                  width, height, created_at
           FROM homepage_assets WHERE id = $1"#,
        id
    )
    .fetch_optional(db)
    .await
}

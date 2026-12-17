use chrono::{DateTime, Utc};
use serde_json::Value;
use sqlx::{PgConnection, PgExecutor};
use uuid::Uuid;

use crate::models::{Homepage, PublicHomepage};

pub struct NewHomepage<'a> {
    pub id: Uuid,
    pub user_id: Uuid,
    pub name: &'a str,
    pub description: Option<&'a str>,
    pub configuration: &'a Value,
    pub schema_version: i32,
    pub is_default: bool,
}

pub async fn insert(db: impl PgExecutor<'_>, h: NewHomepage<'_>) -> sqlx::Result<Homepage> {
    sqlx::query_as!(
        Homepage,
        r#"INSERT INTO homepages (id, user_id, name, description, draft_configuration, schema_version, is_default)
           VALUES ($1, $2, $3, $4, $5, $6, $7)
           RETURNING id, user_id, name, slug, description, status, visibility, is_default, draft_revision,
                     published_revision, published_version_id, schema_version, published_at, created_at, updated_at"#,
        h.id,
        h.user_id,
        h.name,
        h.description,
        h.configuration,
        h.schema_version,
        h.is_default
    )
    .fetch_one(db)
    .await
}

/// Keyset-paginated listing for a user's dashboard, newest first.
pub async fn list_for_user(
    db: impl PgExecutor<'_>,
    user_id: Uuid,
    after: Option<(DateTime<Utc>, Uuid)>,
    limit: i64,
) -> sqlx::Result<Vec<Homepage>> {
    let (after_ts, after_id) = after.unzip();
    sqlx::query_as!(
        Homepage,
        r#"SELECT id, user_id, name, slug, description, status, visibility, is_default, draft_revision,
                  published_revision, published_version_id, schema_version, published_at, created_at, updated_at
           FROM homepages
           WHERE user_id = $1 AND deleted_at IS NULL
             AND ($2::timestamptz IS NULL OR (updated_at, id) < ($2, $3))
           ORDER BY updated_at DESC, id DESC
           LIMIT $4"#,
        user_id,
        after_ts,
        after_id,
        limit
    )
    .fetch_all(db)
    .await
}

pub struct Counts {
    pub total: i64,
    pub published: i64,
}

pub async fn counts_for_user(db: impl PgExecutor<'_>, user_id: Uuid) -> sqlx::Result<Counts> {
    sqlx::query_as!(
        Counts,
        r#"SELECT count(*) AS "total!", count(*) FILTER (WHERE status = 'published') AS "published!"
           FROM homepages WHERE user_id = $1 AND deleted_at IS NULL"#,
        user_id
    )
    .fetch_one(db)
    .await
}

pub async fn find_owned(db: impl PgExecutor<'_>, id: Uuid, user_id: Uuid) -> sqlx::Result<Option<Homepage>> {
    sqlx::query_as!(
        Homepage,
        r#"SELECT id, user_id, name, slug, description, status, visibility, is_default, draft_revision,
                  published_revision, published_version_id, schema_version, published_at, created_at, updated_at
           FROM homepages WHERE id = $1 AND user_id = $2 AND deleted_at IS NULL"#,
        id,
        user_id
    )
    .fetch_optional(db)
    .await
}

/// Locks the row for the rest of the transaction.
pub async fn lock_owned(db: &mut PgConnection, id: Uuid, user_id: Uuid) -> sqlx::Result<Option<Homepage>> {
    sqlx::query_as!(
        Homepage,
        r#"SELECT id, user_id, name, slug, description, status, visibility, is_default, draft_revision,
                  published_revision, published_version_id, schema_version, published_at, created_at, updated_at
           FROM homepages WHERE id = $1 AND user_id = $2 AND deleted_at IS NULL FOR UPDATE"#,
        id,
        user_id
    )
    .fetch_optional(db)
    .await
}

pub async fn draft_configuration(db: impl PgExecutor<'_>, id: Uuid, user_id: Uuid) -> sqlx::Result<Option<(Value, i64)>> {
    let row = sqlx::query!(
        "SELECT draft_configuration, draft_revision FROM homepages WHERE id = $1 AND user_id = $2 AND deleted_at IS NULL",
        id,
        user_id
    )
    .fetch_optional(db)
    .await?;
    Ok(row.map(|r| (r.draft_configuration, r.draft_revision)))
}

/// Compare-and-swap draft save. Returns the new revision, or `None` if the row is missing
/// or `expected_revision` is stale.
pub async fn save_draft(
    db: impl PgExecutor<'_>,
    id: Uuid,
    user_id: Uuid,
    expected_revision: i64,
    configuration: &Value,
    schema_version: i32,
) -> sqlx::Result<Option<i64>> {
    sqlx::query_scalar!(
        r#"UPDATE homepages
           SET draft_configuration = $4, schema_version = $5, draft_revision = draft_revision + 1
           WHERE id = $1 AND user_id = $2 AND deleted_at IS NULL AND draft_revision = $3
           RETURNING draft_revision"#,
        id,
        user_id,
        expected_revision,
        configuration,
        schema_version
    )
    .fetch_optional(db)
    .await
}

/// Unconditional draft replacement inside a transaction that already holds the row lock.
pub async fn replace_draft(
    db: &mut PgConnection,
    id: Uuid,
    configuration: &Value,
    schema_version: i32,
) -> sqlx::Result<i64> {
    sqlx::query_scalar!(
        r#"UPDATE homepages
           SET draft_configuration = $2, schema_version = $3, draft_revision = draft_revision + 1
           WHERE id = $1 RETURNING draft_revision"#,
        id,
        configuration,
        schema_version
    )
    .fetch_one(db)
    .await
}

pub struct MetaUpdate<'a> {
    pub name: &'a str,
    pub description: Option<&'a str>,
    pub slug: Option<&'a str>,
    pub visibility: &'a str,
    pub status: &'a str,
}

pub async fn update_meta(db: &mut PgConnection, id: Uuid, m: MetaUpdate<'_>) -> sqlx::Result<Homepage> {
    sqlx::query_as!(
        Homepage,
        r#"UPDATE homepages SET name = $2, description = $3, slug = $4, visibility = $5, status = $6
           WHERE id = $1
           RETURNING id, user_id, name, slug, description, status, visibility, is_default, draft_revision,
                     published_revision, published_version_id, schema_version, published_at, created_at, updated_at"#,
        id,
        m.name,
        m.description,
        m.slug,
        m.visibility,
        m.status
    )
    .fetch_one(db)
    .await
}

pub async fn clear_default(db: &mut PgConnection, user_id: Uuid) -> sqlx::Result<()> {
    sqlx::query!("UPDATE homepages SET is_default = false WHERE user_id = $1 AND is_default AND deleted_at IS NULL", user_id)
        .execute(db)
        .await?;
    Ok(())
}

pub async fn set_default(db: &mut PgConnection, id: Uuid) -> sqlx::Result<()> {
    sqlx::query!("UPDATE homepages SET is_default = true WHERE id = $1", id).execute(db).await?;
    Ok(())
}

/// Picks the most recently updated remaining homepage as the new default.
pub async fn promote_next_default(db: &mut PgConnection, user_id: Uuid) -> sqlx::Result<()> {
    sqlx::query!(
        r#"UPDATE homepages SET is_default = true
           WHERE id = (SELECT id FROM homepages WHERE user_id = $1 AND deleted_at IS NULL
                       ORDER BY updated_at DESC LIMIT 1)
             AND NOT EXISTS (SELECT 1 FROM homepages WHERE user_id = $1 AND is_default AND deleted_at IS NULL)"#,
        user_id
    )
    .execute(db)
    .await?;
    Ok(())
}

pub async fn has_default(db: impl PgExecutor<'_>, user_id: Uuid) -> sqlx::Result<bool> {
    sqlx::query_scalar!(
        r#"SELECT EXISTS (SELECT 1 FROM homepages WHERE user_id = $1 AND is_default AND deleted_at IS NULL) AS "e!""#,
        user_id
    )
    .fetch_one(db)
    .await
}

pub async fn soft_delete(db: &mut PgConnection, id: Uuid) -> sqlx::Result<()> {
    sqlx::query!(
        "UPDATE homepages SET deleted_at = now(), is_default = false, slug = NULL WHERE id = $1",
        id
    )
    .execute(db)
    .await?;
    Ok(())
}

pub async fn soft_delete_all_for_user(db: &mut PgConnection, user_id: Uuid) -> sqlx::Result<()> {
    sqlx::query!(
        "UPDATE homepages SET deleted_at = now(), is_default = false, slug = NULL WHERE user_id = $1 AND deleted_at IS NULL",
        user_id
    )
    .execute(db)
    .await?;
    Ok(())
}

pub async fn mark_published(
    db: &mut PgConnection,
    id: Uuid,
    configuration: &Value,
    version_id: Uuid,
    revision: i64,
) -> sqlx::Result<Homepage> {
    sqlx::query_as!(
        Homepage,
        r#"UPDATE homepages
           SET published_configuration = $2, published_version_id = $3, published_revision = $4,
               status = 'published', published_at = now()
           WHERE id = $1
           RETURNING id, user_id, name, slug, description, status, visibility, is_default, draft_revision,
                     published_revision, published_version_id, schema_version, published_at, created_at, updated_at"#,
        id,
        configuration,
        version_id,
        revision
    )
    .fetch_one(db)
    .await
}

pub async fn mark_unpublished(db: &mut PgConnection, id: Uuid) -> sqlx::Result<Homepage> {
    sqlx::query_as!(
        Homepage,
        r#"UPDATE homepages SET status = 'draft' WHERE id = $1
           RETURNING id, user_id, name, slug, description, status, visibility, is_default, draft_revision,
                     published_revision, published_version_id, schema_version, published_at, created_at, updated_at"#,
        id
    )
    .fetch_one(db)
    .await
}

/// Hot path: the published default page of a user (public or unlisted only).
pub async fn public_by_username(db: impl PgExecutor<'_>, username: &str) -> sqlx::Result<Option<PublicHomepage>> {
    sqlx::query_as!(
        PublicHomepage,
        r#"SELECT h.id AS homepage_id, h.name, h.description, h.visibility, h.published_configuration,
                  h.published_version_id, h.published_at, u.username, u.display_name
           FROM users u
           JOIN homepages h ON h.user_id = u.id
           WHERE u.username = $1 AND u.deleted_at IS NULL
             AND h.is_default AND h.status = 'published' AND h.visibility <> 'private' AND h.deleted_at IS NULL"#,
        username
    )
    .fetch_optional(db)
    .await
}

pub async fn public_by_slug(db: impl PgExecutor<'_>, slug: &str) -> sqlx::Result<Option<PublicHomepage>> {
    sqlx::query_as!(
        PublicHomepage,
        r#"SELECT h.id AS homepage_id, h.name, h.description, h.visibility, h.published_configuration,
                  h.published_version_id, h.published_at, u.username, u.display_name
           FROM homepages h
           JOIN users u ON u.id = h.user_id
           WHERE h.slug = $1 AND h.status = 'published' AND h.visibility <> 'private'
             AND h.deleted_at IS NULL AND u.deleted_at IS NULL"#,
        slug
    )
    .fetch_optional(db)
    .await
}

/// Whether a published, non-private homepage currently serves this version.
pub async fn version_is_public(db: impl PgExecutor<'_>, version_id: Uuid) -> sqlx::Result<Option<Value>> {
    sqlx::query_scalar!(
        r#"SELECT v.configuration FROM homepage_versions v
           JOIN homepages h ON h.id = v.homepage_id
           JOIN users u ON u.id = h.user_id
           WHERE v.id = $1 AND h.published_version_id = v.id AND h.status = 'published'
             AND h.visibility <> 'private' AND h.deleted_at IS NULL AND u.deleted_at IS NULL"#,
        version_id
    )
    .fetch_optional(db)
    .await
}

/// Usernames whose public cache entries must be invalidated for a homepage.
pub async fn owner_username(db: impl PgExecutor<'_>, user_id: Uuid) -> sqlx::Result<Option<String>> {
    sqlx::query_scalar!("SELECT username FROM users WHERE id = $1", user_id).fetch_optional(db).await
}

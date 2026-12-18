use serde_json::Value;
use sqlx::{PgConnection, PgExecutor};
use uuid::Uuid;

use crate::models::HomepageVersion;

/// Inserts the next version snapshot. Must run while holding the homepage row lock.
pub async fn insert_next(
    db: &mut PgConnection,
    id: Uuid,
    homepage_id: Uuid,
    configuration: &Value,
    schema_version: i32,
    published_by: Uuid,
) -> sqlx::Result<HomepageVersion> {
    sqlx::query_as!(
        HomepageVersion,
        r#"INSERT INTO homepage_versions (id, homepage_id, version_number, configuration, schema_version, published_by)
           VALUES ($1, $2,
                   (SELECT COALESCE(MAX(version_number), 0) + 1 FROM homepage_versions WHERE homepage_id = $2),
                   $3, $4, $5)
           RETURNING id, homepage_id, version_number, schema_version, created_at"#,
        id,
        homepage_id,
        configuration,
        schema_version,
        published_by
    )
    .fetch_one(db)
    .await
}

pub async fn list(db: impl PgExecutor<'_>, homepage_id: Uuid) -> sqlx::Result<Vec<HomepageVersion>> {
    sqlx::query_as!(
        HomepageVersion,
        r#"SELECT id, homepage_id, version_number, schema_version, created_at
           FROM homepage_versions WHERE homepage_id = $1 ORDER BY version_number DESC LIMIT 200"#,
        homepage_id
    )
    .fetch_all(db)
    .await
}

pub async fn configuration(db: impl PgExecutor<'_>, homepage_id: Uuid, version_id: Uuid) -> sqlx::Result<Option<Value>> {
    sqlx::query_scalar!(
        "SELECT configuration FROM homepage_versions WHERE id = $1 AND homepage_id = $2",
        version_id,
        homepage_id
    )
    .fetch_optional(db)
    .await
}

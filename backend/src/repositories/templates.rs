use sqlx::PgExecutor;
use uuid::Uuid;

use crate::models::Template;

pub async fn list_public(db: impl PgExecutor<'_>, category: Option<&str>) -> sqlx::Result<Vec<Template>> {
    sqlx::query_as!(
        Template,
        r#"SELECT id, name, slug, description, category, preview_image, configuration, created_at
           FROM templates WHERE is_public AND ($1::text IS NULL OR category = $1)
           ORDER BY name"#,
        category
    )
    .fetch_all(db)
    .await
}

pub async fn find_public(db: impl PgExecutor<'_>, id: Uuid) -> sqlx::Result<Option<Template>> {
    sqlx::query_as!(
        Template,
        r#"SELECT id, name, slug, description, category, preview_image, configuration, created_at
           FROM templates WHERE id = $1 AND is_public"#,
        id
    )
    .fetch_optional(db)
    .await
}

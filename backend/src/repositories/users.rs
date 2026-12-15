use sqlx::PgExecutor;
use uuid::Uuid;

use crate::models::User;

pub struct Credentials {
    pub id: Uuid,
    pub password_hash: String,
}

pub async fn insert(
    db: impl PgExecutor<'_>,
    id: Uuid,
    email: &str,
    password_hash: &str,
    username: &str,
    display_name: &str,
) -> sqlx::Result<User> {
    sqlx::query_as!(
        User,
        r#"INSERT INTO users (id, email, password_hash, username, display_name)
           VALUES ($1, $2, $3, $4, $5)
           RETURNING id, email, username, display_name, avatar_url, created_at, updated_at"#,
        id,
        email,
        password_hash,
        username,
        display_name
    )
    .fetch_one(db)
    .await
}

pub async fn find_credentials_by_email(db: impl PgExecutor<'_>, email: &str) -> sqlx::Result<Option<Credentials>> {
    sqlx::query_as!(
        Credentials,
        "SELECT id, password_hash FROM users WHERE email = $1 AND deleted_at IS NULL",
        email
    )
    .fetch_optional(db)
    .await
}

pub async fn find_password_hash(db: impl PgExecutor<'_>, id: Uuid) -> sqlx::Result<Option<String>> {
    sqlx::query_scalar!("SELECT password_hash FROM users WHERE id = $1 AND deleted_at IS NULL", id)
        .fetch_optional(db)
        .await
}

pub async fn find_by_id(db: impl PgExecutor<'_>, id: Uuid) -> sqlx::Result<Option<User>> {
    sqlx::query_as!(
        User,
        r#"SELECT id, email, username, display_name, avatar_url, created_at, updated_at
           FROM users WHERE id = $1 AND deleted_at IS NULL"#,
        id
    )
    .fetch_optional(db)
    .await
}

pub async fn update_profile(
    db: impl PgExecutor<'_>,
    id: Uuid,
    username: &str,
    display_name: &str,
    avatar_url: Option<&str>,
) -> sqlx::Result<User> {
    sqlx::query_as!(
        User,
        r#"UPDATE users SET username = $2, display_name = $3, avatar_url = $4
           WHERE id = $1 AND deleted_at IS NULL
           RETURNING id, email, username, display_name, avatar_url, created_at, updated_at"#,
        id,
        username,
        display_name,
        avatar_url
    )
    .fetch_one(db)
    .await
}

pub async fn update_password(db: impl PgExecutor<'_>, id: Uuid, password_hash: &str) -> sqlx::Result<()> {
    sqlx::query!("UPDATE users SET password_hash = $2 WHERE id = $1 AND deleted_at IS NULL", id, password_hash)
        .execute(db)
        .await?;
    Ok(())
}

pub async fn soft_delete(db: impl PgExecutor<'_>, id: Uuid) -> sqlx::Result<()> {
    sqlx::query!("UPDATE users SET deleted_at = now() WHERE id = $1 AND deleted_at IS NULL", id).execute(db).await?;
    Ok(())
}

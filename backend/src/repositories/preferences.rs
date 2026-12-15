use serde_json::Value;
use sqlx::PgExecutor;
use uuid::Uuid;

pub struct Preference {
    pub preference_key: String,
    pub preference_value: Value,
}

pub async fn list(db: impl PgExecutor<'_>, user_id: Uuid) -> sqlx::Result<Vec<Preference>> {
    sqlx::query_as!(
        Preference,
        "SELECT preference_key, preference_value FROM user_preferences WHERE user_id = $1 ORDER BY preference_key",
        user_id
    )
    .fetch_all(db)
    .await
}

pub async fn upsert(db: impl PgExecutor<'_>, user_id: Uuid, key: &str, value: &Value) -> sqlx::Result<()> {
    sqlx::query!(
        r#"INSERT INTO user_preferences (user_id, preference_key, preference_value) VALUES ($1, $2, $3)
           ON CONFLICT ON CONSTRAINT uq_user_preferences_user_key DO UPDATE SET preference_value = EXCLUDED.preference_value"#,
        user_id,
        key,
        value
    )
    .execute(db)
    .await?;
    Ok(())
}

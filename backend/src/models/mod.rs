//! Database row structs. Never serialised directly to API clients; see `schemas::dto`.

use chrono::{DateTime, Utc};
use serde_json::Value;
use uuid::Uuid;

#[derive(Debug, Clone)]
pub struct User {
    pub id: Uuid,
    pub email: String,
    pub username: String,
    pub display_name: String,
    pub avatar_url: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone)]
pub struct Homepage {
    pub id: Uuid,
    pub user_id: Uuid,
    pub name: String,
    pub slug: Option<String>,
    pub description: Option<String>,
    pub status: String,
    pub visibility: String,
    pub is_default: bool,
    pub draft_revision: i64,
    pub published_revision: Option<i64>,
    pub published_version_id: Option<Uuid>,
    pub schema_version: i32,
    pub published_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone)]
pub struct HomepageVersion {
    pub id: Uuid,
    pub homepage_id: Uuid,
    pub version_number: i32,
    pub schema_version: i32,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone)]
pub struct PublicHomepage {
    pub homepage_id: Uuid,
    pub name: String,
    pub description: Option<String>,
    pub visibility: String,
    pub published_configuration: Option<Value>,
    pub published_version_id: Option<Uuid>,
    pub published_at: Option<DateTime<Utc>>,
    pub username: String,
    pub display_name: String,
}

#[derive(Debug, Clone)]
pub struct Template {
    pub id: Uuid,
    pub name: String,
    pub slug: String,
    pub description: Option<String>,
    pub category: String,
    pub preview_image: Option<String>,
    pub configuration: Value,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone)]
pub struct Asset {
    pub id: Uuid,
    pub user_id: Uuid,
    pub homepage_id: Option<Uuid>,
    pub kind: String,
    pub storage_key: String,
    pub original_filename: String,
    pub content_type: String,
    pub file_size: i64,
    pub width: Option<i32>,
    pub height: Option<i32>,
    pub created_at: DateTime<Utc>,
}

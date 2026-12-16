//! Request/response DTOs. Row models are mapped explicitly; never serialised directly.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};
use serde_json::Value;
use uuid::Uuid;

use crate::models::{Asset, Homepage, HomepageVersion, Template, User};

// ---------- auth & users ----------

#[derive(Debug, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct RegisterRequest {
    pub email: String,
    pub password: String,
    pub username: String,
    pub display_name: String,
}

#[derive(Debug, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct LoginRequest {
    pub email: String,
    pub password: String,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct SessionResponse {
    pub token: String,
    pub expires_at: DateTime<Utc>,
    pub user: UserResponse,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct UserResponse {
    pub id: Uuid,
    pub email: String,
    pub username: String,
    pub display_name: String,
    pub avatar_url: Option<String>,
    pub created_at: DateTime<Utc>,
}

impl From<User> for UserResponse {
    fn from(u: User) -> Self {
        Self {
            id: u.id,
            email: u.email,
            username: u.username,
            display_name: u.display_name,
            avatar_url: u.avatar_url,
            created_at: u.created_at,
        }
    }
}

/// `null` clears a field; an absent field leaves it unchanged.
fn double_option<'de, D, T>(de: D) -> Result<Option<Option<T>>, D::Error>
where
    D: serde::Deserializer<'de>,
    T: Deserialize<'de>,
{
    Option::<T>::deserialize(de).map(Some)
}

#[derive(Debug, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct UpdateProfileRequest {
    pub username: Option<String>,
    pub display_name: Option<String>,
    #[serde(default, deserialize_with = "double_option")]
    #[schema(value_type = Option<Uuid>)]
    pub avatar_asset_id: Option<Option<Uuid>>,
}

#[derive(Debug, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct ChangePasswordRequest {
    pub current_password: String,
    pub new_password: String,
}

#[derive(Debug, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct DeleteAccountRequest {
    pub password: String,
}

#[derive(Debug, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct PutPreferenceRequest {
    #[schema(value_type = Object)]
    pub value: Value,
}

// ---------- homepages ----------

#[derive(Debug, Serialize, ToSchema)]
pub struct HomepageResponse {
    pub id: Uuid,
    pub name: String,
    pub slug: Option<String>,
    pub description: Option<String>,
    pub status: String,
    pub visibility: String,
    pub is_default: bool,
    pub draft_revision: i64,
    pub published_revision: Option<i64>,
    pub published_version_id: Option<Uuid>,
    pub has_unpublished_changes: bool,
    pub schema_version: i32,
    pub published_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl From<Homepage> for HomepageResponse {
    fn from(h: Homepage) -> Self {
        let has_unpublished_changes = h.status == "published" && h.published_revision != Some(h.draft_revision);
        Self {
            id: h.id,
            name: h.name,
            slug: h.slug,
            description: h.description,
            status: h.status,
            visibility: h.visibility,
            is_default: h.is_default,
            draft_revision: h.draft_revision,
            published_revision: h.published_revision,
            published_version_id: h.published_version_id,
            has_unpublished_changes,
            schema_version: h.schema_version,
            published_at: h.published_at,
            created_at: h.created_at,
            updated_at: h.updated_at,
        }
    }
}

#[derive(Debug, Serialize, ToSchema)]
pub struct HomepageCounts {
    pub total: i64,
    pub published: i64,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct HomepageListResponse {
    pub items: Vec<HomepageResponse>,
    pub next_cursor: Option<String>,
    pub counts: HomepageCounts,
}

#[derive(Debug, Deserialize, IntoParams)]
pub struct ListQuery {
    pub cursor: Option<String>,
    pub limit: Option<i64>,
}

#[derive(Debug, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct CreateHomepageRequest {
    pub name: String,
    #[serde(default)]
    pub description: Option<String>,
    /// `false` creates an empty page instead of the starter layout.
    #[serde(default = "yes")]
    pub starter: bool,
}

fn yes() -> bool {
    true
}

#[derive(Debug, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct CreateFromTemplateRequest {
    #[serde(default)]
    pub name: Option<String>,
}

#[derive(Debug, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct UpdateHomepageRequest {
    pub name: Option<String>,
    #[serde(default, deserialize_with = "double_option")]
    #[schema(value_type = Option<String>)]
    pub description: Option<Option<String>>,
    #[serde(default, deserialize_with = "double_option")]
    #[schema(value_type = Option<String>)]
    pub slug: Option<Option<String>>,
    pub visibility: Option<String>,
    /// `true` archives (and unpublishes); `false` restores an archived page to draft.
    pub archived: Option<bool>,
    /// Only `true` is accepted: makes this the page served at `/u/{username}`.
    pub is_default: Option<bool>,
}

#[derive(Debug, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct DuplicateRequest {
    #[serde(default)]
    pub name: Option<String>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ConfigurationResponse {
    #[schema(value_type = Object)]
    pub configuration: Value,
    pub draft_revision: i64,
    pub schema_version: i32,
}

#[derive(Debug, Deserialize, Default, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct PublishRequest {
    /// The draft revision the user reviewed; publishing fails with 409 if it changed.
    pub expected_revision: Option<i64>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct VersionResponse {
    pub id: Uuid,
    pub version_number: i32,
    pub schema_version: i32,
    pub created_at: DateTime<Utc>,
    pub is_current: bool,
}

impl VersionResponse {
    pub fn new(v: HomepageVersion, current: Option<Uuid>) -> Self {
        Self {
            is_current: current == Some(v.id),
            id: v.id,
            version_number: v.version_number,
            schema_version: v.schema_version,
            created_at: v.created_at,
        }
    }
}

#[derive(Debug, Serialize, ToSchema)]
pub struct VersionDetailResponse {
    pub version: VersionResponse,
    #[schema(value_type = Object)]
    pub configuration: Value,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct PreviewTokenResponse {
    pub token: String,
    pub expires_at: DateTime<Utc>,
}

// ---------- templates ----------

#[derive(Debug, Deserialize, IntoParams)]
pub struct TemplateQuery {
    pub category: Option<String>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct TemplateResponse {
    pub id: Uuid,
    pub name: String,
    pub slug: String,
    pub description: Option<String>,
    pub category: String,
    pub preview_image: Option<String>,
    #[schema(value_type = Object)]
    pub configuration: Value,
    pub created_at: DateTime<Utc>,
}

impl From<Template> for TemplateResponse {
    fn from(t: Template) -> Self {
        Self {
            id: t.id,
            name: t.name,
            slug: t.slug,
            description: t.description,
            category: t.category,
            preview_image: t.preview_image,
            configuration: t.configuration,
            created_at: t.created_at,
        }
    }
}

// ---------- assets ----------

#[derive(Debug, Serialize, ToSchema)]
pub struct AssetResponse {
    pub id: Uuid,
    pub kind: String,
    pub url: String,
    pub original_filename: String,
    pub content_type: String,
    pub file_size: i64,
    pub width: Option<i32>,
    pub height: Option<i32>,
    pub created_at: DateTime<Utc>,
}

impl AssetResponse {
    pub fn new(a: Asset, asset_origin: &str) -> Self {
        Self {
            url: format!("{asset_origin}/assets/{}", a.id),
            id: a.id,
            kind: a.kind,
            original_filename: a.original_filename,
            content_type: a.content_type,
            file_size: a.file_size,
            width: a.width,
            height: a.height,
            created_at: a.created_at,
        }
    }
}

#[derive(Debug, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct FaviconRequest {
    pub url: String,
}

#[derive(Debug, Deserialize, IntoParams)]
pub struct AssetListQuery {
    pub kind: Option<String>,
}

// ---------- public ----------

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct PublicOwner {
    pub username: String,
    pub display_name: String,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct PublicHomepageResponse {
    pub homepage_id: Uuid,
    pub version_id: Uuid,
    pub name: String,
    pub description: Option<String>,
    pub visibility: String,
    pub indexable: bool,
    pub published_at: Option<DateTime<Utc>>,
    pub owner: PublicOwner,
    #[schema(value_type = Object)]
    pub configuration: Value,
}

#[derive(Debug, Deserialize, IntoParams)]
pub struct WeatherQuery {
    pub latitude: f64,
    pub longitude: f64,
    pub units: Option<String>,
}

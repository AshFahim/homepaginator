use std::collections::BTreeSet;

use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use chrono::{DateTime, Utc};
use serde_json::{Value, json};
use uuid::Uuid;

use crate::{
    auth::AuthUser,
    errors::{AppError, AppResult, Violation},
    models::Homepage,
    repositories::{assets, homepages, homepages::NewHomepage},
    schemas::{
        config::{self, HomepageConfig, defaults::starter_configuration, types::*, validate::parse_value},
        dto::UpdateHomepageRequest,
    },
    services::validation_context,
    state::AppState,
    utils::text::{clean_line, is_valid_slug},
};

pub const VISIBILITIES: &[&str] = &["public", "unlisted", "private"];

pub struct Page {
    pub items: Vec<Homepage>,
    pub next_cursor: Option<String>,
    pub total: i64,
    pub published: i64,
}

fn encode_cursor(h: &Homepage) -> String {
    URL_SAFE_NO_PAD.encode(format!("{}|{}", h.updated_at.to_rfc3339(), h.id))
}

fn decode_cursor(cursor: &str) -> AppResult<(DateTime<Utc>, Uuid)> {
    let bad = || AppError::BadRequest("Invalid cursor.");
    let raw = URL_SAFE_NO_PAD.decode(cursor).map_err(|_| bad())?;
    let text = String::from_utf8(raw).map_err(|_| bad())?;
    let (ts, id) = text.split_once('|').ok_or_else(bad)?;
    Ok((DateTime::parse_from_rfc3339(ts).map_err(|_| bad())?.with_timezone(&Utc), id.parse().map_err(|_| bad())?))
}

pub async fn list(state: &AppState, auth: AuthUser, cursor: Option<&str>, limit: Option<i64>) -> AppResult<Page> {
    let limit = limit.unwrap_or(24).clamp(1, 100);
    let after = cursor.map(decode_cursor).transpose()?;
    let mut items = homepages::list_for_user(&state.db, auth.user_id, after, limit + 1).await?;
    let next_cursor = if items.len() as i64 > limit {
        items.truncate(limit as usize);
        items.last().map(encode_cursor)
    } else {
        None
    };
    let counts = homepages::counts_for_user(&state.db, auth.user_id).await?;
    Ok(Page { items, next_cursor, total: counts.total, published: counts.published })
}

pub async fn get(state: &AppState, auth: AuthUser, id: Uuid) -> AppResult<Homepage> {
    homepages::find_owned(&state.db, id, auth.user_id).await?.ok_or(AppError::NotFound)
}

fn validate_name(raw: &str) -> Result<String, Violation> {
    match clean_line(raw) {
        Some(n) if n.chars().count() <= 100 => Ok(n),
        Some(_) => Err(Violation::new("/name", "too_long", "Use at most 100 characters.")),
        None => Err(Violation::new("/name", "required", "Give your homepage a name.")),
    }
}

fn validate_description(raw: Option<&str>) -> Result<Option<String>, Violation> {
    match raw.map(str::trim).filter(|s| !s.is_empty()) {
        Some(d) if d.chars().count() > 500 => Err(Violation::new("/description", "too_long", "Use at most 500 characters.")),
        other => Ok(other.map(str::to_owned)),
    }
}

/// Validates a raw configuration and checks that every referenced asset belongs to the user.
pub async fn validate_for_user(state: &AppState, user_id: Uuid, value: Value) -> AppResult<(HomepageConfig, Value)> {
    let cfg = parse_value(value, &validation_context(state)).map_err(AppError::Validation)?;
    check_asset_ownership(state, user_id, &cfg).await?;
    let normalized = serde_json::to_value(&cfg).map_err(|e| AppError::Internal(e.into()))?;
    Ok((cfg, normalized))
}

pub fn referenced_assets(cfg: &HomepageConfig) -> BTreeSet<Uuid> {
    fn icon(set: &mut BTreeSet<Uuid>, p: &ShortcutProps) {
        if let Some(Icon::Favicon { asset_id } | Icon::Asset { asset_id }) = &p.icon {
            set.insert(*asset_id);
        }
    }
    fn component(set: &mut BTreeSet<Uuid>, c: &Component) {
        match c {
            Component::Shortcut { properties, .. } => icon(set, properties),
            Component::Image { properties, .. } => {
                set.insert(properties.asset_id);
            }
            Component::BookmarkCollection { properties, .. } => {
                for ShortcutComponent::Shortcut { properties, .. } in &properties.items {
                    icon(set, properties);
                }
            }
            _ => {}
        }
    }
    let mut set = BTreeSet::new();
    if let Background::Image { asset_id, .. } = &cfg.theme.background {
        set.insert(*asset_id);
    }
    for section in &cfg.sections {
        match section {
            Section::ShortcutGroup { components, .. } => {
                for ShortcutComponent::Shortcut { properties, .. } in components {
                    icon(&mut set, properties);
                }
            }
            Section::Content { components, .. } => components.iter().for_each(|c| component(&mut set, c)),
            Section::Widget { component: c, .. } => component(&mut set, c),
        }
    }
    set
}

async fn check_asset_ownership(state: &AppState, user_id: Uuid, cfg: &HomepageConfig) -> AppResult<()> {
    let ids: Vec<Uuid> = referenced_assets(cfg).into_iter().collect();
    if ids.is_empty() {
        return Ok(());
    }
    let owned: BTreeSet<Uuid> = assets::owned_ids(&state.db, user_id, &ids).await?.into_iter().collect();
    let missing: Vec<Violation> = ids
        .iter()
        .filter(|id| !owned.contains(id))
        .map(|id| Violation::new("", "unknown_asset", format!("Image {id} is not one of your uploads.")))
        .collect();
    if missing.is_empty() { Ok(()) } else { Err(AppError::Validation(missing)) }
}

fn empty_configuration(name: &str) -> Value {
    json!({
        "schema_version": config::CURRENT_SCHEMA_VERSION,
        "metadata": { "name": name },
        "theme": { "mode": "dark", "background": { "type": "solid", "value": "#101218" },
                   "accent": "#7c9cff", "font_family": "inter", "radius": 12 },
        "layout": { "type": "stack", "max_width": 1040, "gap": 24 },
        "sections": []
    })
}

/// Creates a homepage from a validated configuration. The first homepage becomes the default.
pub async fn create_with_configuration(
    state: &AppState,
    auth: AuthUser,
    name: &str,
    description: Option<&str>,
    mut configuration: Value,
) -> AppResult<Homepage> {
    if let Some(meta) = configuration.get_mut("metadata").and_then(Value::as_object_mut) {
        meta.insert("name".into(), Value::String(name.to_owned()));
    }
    let (cfg, normalized) = validate_for_user(state, auth.user_id, configuration).await?;
    let mut tx = state.db.begin().await?;
    let is_default = !homepages::has_default(&mut *tx, auth.user_id).await?;
    let homepage = homepages::insert(
        &mut *tx,
        NewHomepage {
            id: Uuid::now_v7(),
            user_id: auth.user_id,
            name,
            description,
            configuration: &normalized,
            schema_version: cfg.schema_version as i32,
            is_default,
        },
    )
    .await?;
    tx.commit().await?;
    Ok(homepage)
}

pub async fn create(state: &AppState, auth: AuthUser, name: &str, description: Option<&str>, starter: bool) -> AppResult<Homepage> {
    let mut violations = Vec::new();
    let name = validate_name(name).map_err(|v| violations.push(v)).ok();
    let description = validate_description(description).map_err(|v| violations.push(v)).ok();
    let (Some(name), Some(description)) = (name, description) else { return Err(AppError::Validation(violations)) };
    let cfg = if starter { starter_configuration(&name) } else { empty_configuration(&name) };
    create_with_configuration(state, auth, &name, description.as_deref(), cfg).await
}

pub async fn duplicate(state: &AppState, auth: AuthUser, id: Uuid, name: Option<&str>) -> AppResult<Homepage> {
    let source = get(state, auth, id).await?;
    let (cfg, _) = homepages::draft_configuration(&state.db, id, auth.user_id).await?.ok_or(AppError::NotFound)?;
    let default_name: String = format!("{} (copy)", source.name).chars().take(100).collect();
    let name = validate_name(name.unwrap_or(&default_name)).map_err(|v| AppError::Validation(vec![v]))?;
    create_with_configuration(state, auth, &name, source.description.as_deref(), cfg).await
}

pub async fn update(state: &AppState, auth: AuthUser, id: Uuid, req: UpdateHomepageRequest) -> AppResult<Homepage> {
    let mut tx = state.db.begin().await?;
    let current = homepages::lock_owned(&mut tx, id, auth.user_id).await?.ok_or(AppError::NotFound)?;
    let mut violations = Vec::new();
    let name = match &req.name {
        Some(n) => validate_name(n).map_err(|v| violations.push(v)).ok(),
        None => Some(current.name.clone()),
    };
    let description = match &req.description {
        Some(d) => validate_description(d.as_deref()).map_err(|v| violations.push(v)).ok(),
        None => Some(current.description.clone()),
    };
    let slug = match &req.slug {
        Some(Some(s)) => {
            let s = s.trim().to_lowercase();
            if is_valid_slug(&s) {
                Some(Some(s))
            } else {
                violations.push(Violation::new("/slug", "invalid_slug", "Use 3–64 lowercase letters, numbers or hyphens."));
                None
            }
        }
        Some(None) => Some(None),
        None => Some(current.slug.clone()),
    };
    let visibility = match &req.visibility {
        Some(v) if VISIBILITIES.contains(&v.as_str()) => v.clone(),
        Some(_) => {
            violations.push(Violation::new("/visibility", "invalid_visibility", "Choose public, unlisted or private."));
            current.visibility.clone()
        }
        None => current.visibility.clone(),
    };
    if req.is_default == Some(false) {
        violations.push(Violation::new("/is_default", "invalid_default", "Choose another homepage as the default instead."));
    }
    let (Some(name), Some(description), Some(slug), true) = (name, description, slug, violations.is_empty()) else {
        return Err(AppError::Validation(violations));
    };
    let status = match (req.archived, current.status.as_str()) {
        (Some(true), _) => "archived",
        (Some(false), "archived") => "draft",
        (_, s) => s,
    }
    .to_owned();
    if status == "archived" && current.status != "archived" {
        tracing::info!(target: "audit", event = "homepage_archived", user_id = %auth.user_id, homepage_id = %id);
    }
    let updated = homepages::update_meta(
        &mut tx,
        id,
        homepages::MetaUpdate {
            name: &name,
            description: description.as_deref(),
            slug: slug.as_deref(),
            visibility: &visibility,
            status: &status,
        },
    )
    .await?;
    if req.is_default == Some(true) && !current.is_default {
        homepages::clear_default(&mut tx, auth.user_id).await?;
        homepages::set_default(&mut tx, id).await?;
    }
    let updated = homepages::find_owned(&mut *tx, id, auth.user_id).await?.unwrap_or(updated);
    tx.commit().await?;
    if current.visibility != updated.visibility {
        tracing::info!(target: "audit", event = "visibility_changed", user_id = %auth.user_id, homepage_id = %id, visibility = %updated.visibility);
    }
    invalidate(state, auth.user_id, [current.slug.as_deref(), updated.slug.as_deref()]).await;
    Ok(updated)
}

pub async fn delete(state: &AppState, auth: AuthUser, id: Uuid) -> AppResult<()> {
    let mut tx = state.db.begin().await?;
    let current = homepages::lock_owned(&mut tx, id, auth.user_id).await?.ok_or(AppError::NotFound)?;
    homepages::soft_delete(&mut tx, id).await?;
    if current.is_default {
        homepages::promote_next_default(&mut tx, auth.user_id).await?;
    }
    tx.commit().await?;
    tracing::info!(target: "audit", event = "homepage_deleted", user_id = %auth.user_id, homepage_id = %id);
    invalidate(state, auth.user_id, [current.slug.as_deref(), None]).await;
    Ok(())
}

pub async fn configuration(state: &AppState, auth: AuthUser, id: Uuid) -> AppResult<(Value, i64, i32)> {
    let (cfg, revision) = homepages::draft_configuration(&state.db, id, auth.user_id).await?.ok_or(AppError::NotFound)?;
    let upgraded = config::upgrade(cfg).map_err(|e| AppError::Internal(anyhow::anyhow!("stored config: {e}")))?;
    Ok((upgraded, revision, config::CURRENT_SCHEMA_VERSION as i32))
}

/// Optimistic-concurrency draft save. `expected_revision` comes from `If-Match`.
pub async fn save_configuration(
    state: &AppState,
    auth: AuthUser,
    id: Uuid,
    expected_revision: i64,
    body: &[u8],
) -> AppResult<(i64, Value)> {
    let cfg = config::validate::parse_document(body, &validation_context(state)).map_err(AppError::Validation)?;
    check_asset_ownership(state, auth.user_id, &cfg).await?;
    let normalized = serde_json::to_value(&cfg).map_err(|e| AppError::Internal(e.into()))?;
    match homepages::save_draft(&state.db, id, auth.user_id, expected_revision, &normalized, cfg.schema_version as i32).await? {
        Some(revision) => Ok((revision, normalized)),
        None => match homepages::find_owned(&state.db, id, auth.user_id).await? {
            None => Err(AppError::NotFound),
            Some(h) => Err(AppError::Conflict {
                code: "revision_mismatch",
                message: "This homepage was changed somewhere else.",
                details: Some(json!({ "current_revision": h.draft_revision })),
            }),
        },
    }
}

/// Invalidates public cache entries affected by a change to one of the user's homepages.
pub async fn invalidate<'a>(state: &AppState, user_id: Uuid, slugs: impl IntoIterator<Item = Option<&'a str>>) {
    if let Ok(Some(username)) = homepages::owner_username(&state.db, user_id).await {
        state.public_cache.invalidate_username(&username).await;
    }
    for slug in slugs.into_iter().flatten() {
        state.public_cache.invalidate_slug(slug).await;
    }
}

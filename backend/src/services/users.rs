use std::collections::BTreeMap;

use serde_json::Value;
use uuid::Uuid;

use crate::{
    auth::AuthUser,
    errors::{AppError, AppResult, Violation},
    models::User,
    repositories::{assets, homepages, preferences, sessions, users},
    schemas::dto::UpdateProfileRequest,
    services::auth::{confirm_password, validate_display_name, validate_username},
    state::AppState,
};

/// Preference keys the client may store (value ≤ 4 KiB, enforced by the database).
pub const PREFERENCE_KEYS: &[&str] = &["dashboard.theme", "editor.viewport", "editor.show_grid", "dashboard.sort"];

pub async fn me(state: &AppState, auth: AuthUser) -> AppResult<User> {
    users::find_by_id(&state.db, auth.user_id).await?.ok_or(AppError::Unauthenticated)
}

pub async fn update_profile(state: &AppState, auth: AuthUser, req: UpdateProfileRequest) -> AppResult<User> {
    let current = me(state, auth).await?;
    let mut violations: Vec<Violation> = Vec::new();
    let username = match &req.username {
        Some(raw) => validate_username(raw).map_err(|v| violations.push(v)).ok(),
        None => Some(current.username.clone()),
    };
    let display_name = match &req.display_name {
        Some(raw) => validate_display_name(raw).map_err(|v| violations.push(v)).ok(),
        None => Some(current.display_name.clone()),
    };
    let avatar_url = match req.avatar_asset_id {
        None => current.avatar_url.clone(),
        Some(None) => None,
        Some(Some(asset_id)) => {
            if assets::find_owned(&state.db, asset_id, auth.user_id).await?.is_none() {
                violations.push(Violation::new("/avatar_asset_id", "unknown_asset", "Upload the image first."));
            }
            Some(format!("{}/assets/{asset_id}", state.config.asset_origin))
        }
    };
    let (Some(username), Some(display_name), true) = (username, display_name, violations.is_empty()) else {
        return Err(AppError::Validation(violations));
    };
    let user = users::update_profile(&state.db, auth.user_id, &username, &display_name, avatar_url.as_deref()).await?;
    if user.username != current.username {
        tracing::info!(target: "audit", event = "username_changed", user_id = %auth.user_id);
        state.public_cache.invalidate_username(&current.username).await;
    }
    state.public_cache.invalidate_username(&user.username).await;
    Ok(user)
}

/// Soft-deletes the account, its homepages and sessions; queues stored files for deletion.
pub async fn delete_account(state: &AppState, auth: AuthUser, password: String) -> AppResult<()> {
    confirm_password(state, auth, password).await?;
    let user = me(state, auth).await?;
    let mut tx = state.db.begin().await?;
    homepages::soft_delete_all_for_user(&mut tx, auth.user_id).await?;
    assets::queue_all_for_user(&mut tx, auth.user_id).await?;
    sessions::delete_for_user(&mut *tx, auth.user_id, None).await?;
    users::soft_delete(&mut *tx, auth.user_id).await?;
    tx.commit().await?;
    state.public_cache.invalidate_username(&user.username).await;
    state.public_cache.invalidate_all_slugs().await;
    tracing::info!(target: "audit", event = "account_deleted", user_id = %auth.user_id);
    Ok(())
}

pub async fn preferences(state: &AppState, auth: AuthUser) -> AppResult<BTreeMap<String, Value>> {
    Ok(preferences::list(&state.db, auth.user_id)
        .await?
        .into_iter()
        .map(|p| (p.preference_key, p.preference_value))
        .collect())
}

pub async fn set_preference(state: &AppState, auth: AuthUser, key: &str, value: Value) -> AppResult<()> {
    if !PREFERENCE_KEYS.contains(&key) {
        return Err(AppError::NotFound);
    }
    if serde_json::to_vec(&value).map_or(true, |v| v.len() > 4096) {
        return Err(AppError::PayloadTooLarge);
    }
    preferences::upsert(&state.db, auth.user_id, key, &value).await?;
    Ok(())
}

pub fn ensure_owner(owner: Uuid, auth: AuthUser) -> AppResult<()> {
    if owner == auth.user_id { Ok(()) } else { Err(AppError::NotFound) }
}

use serde_json::{Value, json};
use uuid::Uuid;

use crate::{
    auth::AuthUser,
    errors::{AppError, AppResult},
    models::{Homepage, HomepageVersion},
    repositories::{homepages, versions},
    schemas::config,
    services::homepages::{invalidate, validate_for_user},
    state::AppState,
};

/// Publishes the current draft as a new immutable version (single transaction).
pub async fn publish(state: &AppState, auth: AuthUser, id: Uuid, expected_revision: Option<i64>) -> AppResult<Homepage> {
    let mut tx = state.db.begin().await?;
    let current = homepages::lock_owned(&mut tx, id, auth.user_id).await?.ok_or(AppError::NotFound)?;
    if current.status == "archived" {
        return Err(AppError::conflict("homepage_archived", "Restore this homepage from the archive before publishing."));
    }
    if let Some(expected) = expected_revision {
        if expected != current.draft_revision {
            return Err(AppError::Conflict {
                code: "revision_mismatch",
                message: "The draft changed since you reviewed it. Review the latest version and publish again.",
                details: Some(json!({ "current_revision": current.draft_revision })),
            });
        }
    }
    let (draft, _) = homepages::draft_configuration(&mut *tx, id, auth.user_id).await?.ok_or(AppError::NotFound)?;
    let draft = config::upgrade(draft).map_err(|e| AppError::Internal(anyhow::anyhow!("stored config: {e}")))?;
    // Re-validate: rules may have tightened since the draft was saved.
    let (cfg, normalized) = validate_for_user(state, auth.user_id, draft).await?;
    let version =
        versions::insert_next(&mut tx, Uuid::now_v7(), id, &normalized, cfg.schema_version as i32, auth.user_id).await?;
    let mut updated = homepages::mark_published(&mut tx, id, &normalized, version.id, current.draft_revision).await?;
    if !homepages::has_default(&mut *tx, auth.user_id).await? {
        homepages::set_default(&mut tx, id).await?;
        updated.is_default = true;
    }
    tx.commit().await?;
    tracing::info!(target: "audit", event = "publish", user_id = %auth.user_id, homepage_id = %id, version = version.version_number);
    invalidate(state, auth.user_id, [updated.slug.as_deref()]).await;
    Ok(updated)
}

pub async fn unpublish(state: &AppState, auth: AuthUser, id: Uuid) -> AppResult<Homepage> {
    let mut tx = state.db.begin().await?;
    let current = homepages::lock_owned(&mut tx, id, auth.user_id).await?.ok_or(AppError::NotFound)?;
    if current.status != "published" {
        return Ok(current);
    }
    let updated = homepages::mark_unpublished(&mut tx, id).await?;
    tx.commit().await?;
    tracing::info!(target: "audit", event = "unpublish", user_id = %auth.user_id, homepage_id = %id);
    invalidate(state, auth.user_id, [updated.slug.as_deref()]).await;
    Ok(updated)
}

pub async fn list_versions(state: &AppState, auth: AuthUser, id: Uuid) -> AppResult<(Homepage, Vec<HomepageVersion>)> {
    let homepage = homepages::find_owned(&state.db, id, auth.user_id).await?.ok_or(AppError::NotFound)?;
    let list = versions::list(&state.db, id).await?;
    Ok((homepage, list))
}

pub async fn version_configuration(state: &AppState, auth: AuthUser, id: Uuid, version_id: Uuid) -> AppResult<Value> {
    homepages::find_owned(&state.db, id, auth.user_id).await?.ok_or(AppError::NotFound)?;
    let cfg = versions::configuration(&state.db, id, version_id).await?.ok_or(AppError::NotFound)?;
    config::upgrade(cfg).map_err(|e| AppError::Internal(anyhow::anyhow!("stored version: {e}")))
}

/// Copies a published version into the draft. Does not publish.
pub async fn restore(state: &AppState, auth: AuthUser, id: Uuid, version_id: Uuid) -> AppResult<(i64, Value)> {
    let mut tx = state.db.begin().await?;
    homepages::lock_owned(&mut tx, id, auth.user_id).await?.ok_or(AppError::NotFound)?;
    let cfg = versions::configuration(&mut *tx, id, version_id).await?.ok_or(AppError::NotFound)?;
    let cfg = config::upgrade(cfg).map_err(|e| AppError::Internal(anyhow::anyhow!("stored version: {e}")))?;
    let (parsed, normalized) = validate_for_user(state, auth.user_id, cfg).await?;
    let revision = homepages::replace_draft(&mut tx, id, &normalized, parsed.schema_version as i32).await?;
    tx.commit().await?;
    tracing::info!(target: "audit", event = "version_restored", user_id = %auth.user_id, homepage_id = %id, version_id = %version_id);
    Ok((revision, normalized))
}

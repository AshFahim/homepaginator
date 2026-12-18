//! Public homepage reads: the hot path. One indexed query on a cache miss, pre-serialised
//! JSON on a hit, single-flight loading, and commit-time invalidation.

use std::{sync::Arc, time::Duration};

use bytes::Bytes;
use moka::future::Cache;
use serde_json::Value;

use crate::{
    errors::{AppError, AppResult},
    models::PublicHomepage,
    repositories::homepages,
    schemas::{
        config::{self, HomepageConfig, types::*},
        dto::{PublicHomepageResponse, PublicOwner},
    },
    state::AppState,
    utils::text::is_valid_slug,
};

#[derive(Debug)]
pub struct PublicEntry {
    pub body: Bytes,
    pub etag: String,
    pub indexable: bool,
}

pub struct PublicHomepageCache {
    hits: Cache<String, Arc<PublicEntry>>,
    misses: Cache<String, ()>,
}

impl PublicHomepageCache {
    pub fn new(ttl: Duration) -> Self {
        Self {
            hits: Cache::builder()
                .max_capacity(64 * 1024 * 1024)
                .weigher(|_k: &String, v: &Arc<PublicEntry>| u32::try_from(v.body.len()).unwrap_or(u32::MAX))
                .time_to_live(ttl)
                .support_invalidation_closures()
                .build(),
            misses: Cache::builder().max_capacity(100_000).time_to_live(Duration::from_secs(10)).build(),
        }
    }

    pub async fn invalidate_username(&self, username: &str) {
        let key = format!("u:{username}");
        self.hits.invalidate(&key).await;
        self.misses.invalidate(&key).await;
    }

    pub async fn invalidate_slug(&self, slug: &str) {
        let key = format!("s:{slug}");
        self.hits.invalidate(&key).await;
        self.misses.invalidate(&key).await;
    }

    pub async fn invalidate_all_slugs(&self) {
        let _ = self.hits.invalidate_entries_if(|k, _| k.starts_with("s:"));
    }
}

/// Removes custom HTML/CSS source from the public payload: it is served only by the sandbox
/// origin, so visitors never receive it on the primary origin.
fn strip_custom_html(cfg: &mut HomepageConfig) {
    fn strip(c: &mut Component) {
        if let Component::CustomHtml { properties, .. } = c {
            properties.html.clear();
            properties.css.clear();
        }
    }
    for section in &mut cfg.sections {
        match section {
            Section::Content { components, .. } => components.iter_mut().for_each(strip),
            Section::Widget { component, .. } => strip(component),
            Section::ShortcutGroup { .. } => {}
        }
    }
}

fn build_entry(row: PublicHomepage) -> AppResult<PublicEntry> {
    let (Some(raw), Some(version_id)) = (row.published_configuration, row.published_version_id) else {
        return Err(AppError::NotFound);
    };
    let upgraded = config::upgrade(raw).map_err(|e| AppError::Internal(anyhow::anyhow!("published config: {e}")))?;
    let mut cfg: HomepageConfig =
        serde_json::from_value(upgraded).map_err(|e| AppError::Internal(anyhow::anyhow!("published config: {e}")))?;
    strip_custom_html(&mut cfg);
    let indexable = row.visibility == "public";
    let dto = PublicHomepageResponse {
        homepage_id: row.homepage_id,
        version_id,
        name: row.name,
        description: row.description,
        visibility: row.visibility,
        indexable,
        published_at: row.published_at,
        owner: PublicOwner { username: row.username, display_name: row.display_name },
        configuration: serde_json::to_value(cfg).map_err(|e| AppError::Internal(e.into()))?,
    };
    let body = Bytes::from(serde_json::to_vec(&dto).map_err(|e| AppError::Internal(e.into()))?);
    Ok(PublicEntry { body, etag: format!("\"{version_id}\""), indexable })
}

async fn cached(state: &AppState, key: String, load: impl Future<Output = AppResult<Option<PublicHomepage>>>) -> AppResult<Arc<PublicEntry>> {
    if state.public_cache.misses.contains_key(&key) {
        return Err(AppError::NotFound);
    }
    let result = state
        .public_cache
        .hits
        .try_get_with(key.clone(), async move {
            let row = load.await?.ok_or(AppError::NotFound)?;
            build_entry(row).map(Arc::new)
        })
        .await;
    match result {
        Ok(entry) => Ok(entry),
        Err(err) => match &*err {
            AppError::NotFound => {
                state.public_cache.misses.insert(key, ()).await;
                Err(AppError::NotFound)
            }
            other => Err(AppError::Internal(anyhow::anyhow!("public load failed: {other}"))),
        },
    }
}

pub async fn by_username(state: &AppState, username: &str) -> AppResult<Arc<PublicEntry>> {
    let username = username.to_lowercase();
    if crate::utils::text::normalize_username(&username).is_err() {
        return Err(AppError::NotFound);
    }
    let db = state.db.clone();
    let lookup = username.clone();
    cached(state, format!("u:{username}"), async move { Ok(homepages::public_by_username(&db, &lookup).await?) }).await
}

pub async fn by_slug(state: &AppState, slug: &str) -> AppResult<Arc<PublicEntry>> {
    let slug = slug.to_lowercase();
    if !is_valid_slug(&slug) {
        return Err(AppError::NotFound);
    }
    let db = state.db.clone();
    let lookup = slug.clone();
    cached(state, format!("s:{slug}"), async move { Ok(homepages::public_by_slug(&db, &lookup).await?) }).await
}

/// Returns the published configuration for a version only if a public/unlisted page serves it.
pub async fn public_version_configuration(state: &AppState, version_id: uuid::Uuid) -> AppResult<Value> {
    homepages::version_is_public(&state.db, version_id).await?.ok_or(AppError::NotFound)
}

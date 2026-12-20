//! Background housekeeping: expired sessions, queued storage deletions, rate-limit state.

use std::time::Duration;

use chrono::Utc;
use object_store::path::Path as StorePath;

use crate::{repositories::{assets, sessions}, services::assets::{VARIANT_WIDTHS, variant_key}, state::AppState};

pub async fn run(state: AppState) {
    let mut interval = tokio::time::interval(Duration::from_secs(600));
    loop {
        interval.tick().await;
        if let Err(e) = tick(&state).await {
            tracing::warn!(error = ?e, "maintenance tick failed");
        }
    }
}

pub async fn tick(state: &AppState) -> anyhow::Result<()> {
    let idle = chrono::Duration::from_std(state.config.session_idle_timeout)?;
    let purged = sessions::purge_expired(&state.db, Utc::now() - idle).await?;
    let keys = assets::take_deletions(&state.db, 200).await?;
    for key in &keys {
        let mut all = vec![key.clone()];
        all.extend(VARIANT_WIDTHS.iter().map(|w| variant_key(key, *w)));
        for k in all {
            match state.storage.delete(&StorePath::from(k)).await {
                Ok(()) | Err(object_store::Error::NotFound { .. }) => {}
                Err(e) => return Err(anyhow::anyhow!("storage delete failed: {e}")),
            }
        }
        assets::finish_deletion(&state.db, key).await?;
    }
    state.rate_limits.cleanup();
    tracing::debug!(purged_sessions = purged, deleted_objects = keys.len(), "maintenance");
    Ok(())
}

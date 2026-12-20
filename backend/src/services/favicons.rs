//! Server-side favicon retrieval through the SSRF-safe fetcher. Results are stored as
//! `favicon` assets so public pages never hot-link third-party sites.

use bytes::Bytes;
use image::ImageFormat;
use url::Url;

use crate::{
    auth::AuthUser,
    errors::{AppError, AppResult},
    models::Asset,
    services::assets::{process_image, store_processed},
    state::AppState,
    utils::{safe_fetch, url::normalize_web_url},
};

const MAX_FAVICON_BYTES: usize = 512 * 1024;
const FAVICON_FORMATS: &[ImageFormat] = &[ImageFormat::Png, ImageFormat::Ico, ImageFormat::Jpeg, ImageFormat::Gif, ImageFormat::WebP];

pub async fn fetch(state: &AppState, auth: AuthUser, raw_url: &str) -> AppResult<Asset> {
    state.rate_limits.uploads.check(&auth.user_id.to_string())?;
    let normalized = normalize_web_url(raw_url).map_err(|e| AppError::validation("/url", e.code(), e.message()))?;
    let site = Url::parse(&normalized).map_err(|_| AppError::validation("/url", "invalid_url", "Invalid URL."))?;
    let host = site.host_str().unwrap_or_default().to_owned();
    let candidates = ["/apple-touch-icon.png", "/favicon.ico", "/favicon.png"];
    for path in candidates {
        let Ok(url) = site.join(path) else { continue };
        let Ok((_, body)) = safe_fetch::get(&state.safe_http, &url, MAX_FAVICON_BYTES).await else { continue };
        let bytes = Bytes::from(body);
        let processed = tokio::task::spawn_blocking(move || process_image(&bytes, FAVICON_FORMATS, 128))
            .await
            .map_err(|e| AppError::Internal(e.into()))?;
        if let Ok(processed) = processed {
            return store_processed(state, auth.user_id, "favicon", &format!("{host}.png"), processed).await;
        }
    }
    Err(AppError::validation("/url", "favicon_not_found", "No icon could be found for this site."))
}

use axum::{
    extract::{Path, State},
    http::{HeaderValue, StatusCode, header},
    response::{IntoResponse, Response},
};
use uuid::Uuid;

use crate::{errors::AppError, services::sandbox, state::AppState};

fn document(state: &AppState, html: String, cache: &'static str) -> Response {
    let mut res = html.into_response();
    let h = res.headers_mut();
    h.insert(header::CONTENT_TYPE, HeaderValue::from_static("text/html; charset=utf-8"));
    if let Ok(v) = HeaderValue::from_str(&sandbox::content_security_policy(&state.config.asset_origin, &state.config.app_origin)) {
        h.insert(header::CONTENT_SECURITY_POLICY, v);
    }
    h.insert(header::X_CONTENT_TYPE_OPTIONS, HeaderValue::from_static("nosniff"));
    h.insert(header::REFERRER_POLICY, HeaderValue::from_static("no-referrer"));
    h.insert("cross-origin-opener-policy", HeaderValue::from_static("same-origin"));
    h.insert("permissions-policy", HeaderValue::from_static("camera=(), microphone=(), geolocation=(), payment=(), usb=()"));
    h.insert(header::CACHE_CONTROL, HeaderValue::from_static(cache));
    res
}

/// Unknown/unauthorized → 404 with an empty body.
fn not_found(err: AppError) -> Response {
    if let AppError::Internal(e) = &err {
        tracing::error!(error = ?e, "sandbox render failed");
    }
    StatusCode::NOT_FOUND.into_response()
}

pub async fn published(State(state): State<AppState>, Path((version_id, component_id)): Path<(Uuid, String)>) -> Response {
    match sandbox::published_document(&state, version_id, &component_id).await {
        Ok(html) => document(&state, html, "public, max-age=31536000, immutable"),
        Err(e) => not_found(e),
    }
}

pub async fn preview(State(state): State<AppState>, Path((token, component_id)): Path<(String, String)>) -> Response {
    match sandbox::preview_document(&state, &token, &component_id).await {
        Ok(html) => document(&state, html, "no-store"),
        Err(e) => not_found(e),
    }
}

use axum::{
    Json,
    extract::{Path, Query, State},
    http::{HeaderMap, HeaderValue, StatusCode, header},
    response::{IntoResponse, Response},
};
use std::sync::Arc;

use crate::{
    errors::AppResult,
    schemas::dto::{PublicHomepageResponse, WeatherQuery},
    services::{self, public::PublicEntry},
    state::AppState,
};

fn respond(entry: Arc<PublicEntry>, headers: &HeaderMap) -> Response {
    let not_modified = headers
        .get(header::IF_NONE_MATCH)
        .and_then(|v| v.to_str().ok())
        .is_some_and(|v| v.split(',').any(|t| t.trim().trim_start_matches("W/") == entry.etag));
    let mut res = if not_modified {
        StatusCode::NOT_MODIFIED.into_response()
    } else {
        let mut r = entry.body.clone().into_response();
        r.headers_mut().insert(header::CONTENT_TYPE, HeaderValue::from_static("application/json"));
        r
    };
    let h = res.headers_mut();
    if let Ok(v) = HeaderValue::from_str(&entry.etag) {
        h.insert(header::ETAG, v);
    }
    h.insert(header::CACHE_CONTROL, HeaderValue::from_static("public, max-age=0, must-revalidate"));
    if !entry.indexable {
        h.insert("x-robots-tag", HeaderValue::from_static("noindex, nofollow"));
    }
    res
}

#[utoipa::path(
    get,
    path = "/api/v1/public/users/{username}",
    tag = "public",
    params(("username" = String, Path, description = "Owner username")),
    responses((status = 200, body = PublicHomepageResponse), (status = 404, description = "Not found (or not yours)")),
)]
pub async fn by_username(State(state): State<AppState>, Path(username): Path<String>, headers: HeaderMap) -> AppResult<Response> {
    Ok(respond(services::public::by_username(&state, &username).await?, &headers))
}

#[utoipa::path(
    get,
    path = "/api/v1/public/homepages/{slug}",
    tag = "public",
    params(("slug" = String, Path, description = "Custom slug")),
    responses((status = 200, body = PublicHomepageResponse), (status = 404, description = "Not found (or not yours)")),
)]
pub async fn by_slug(State(state): State<AppState>, Path(slug): Path<String>, headers: HeaderMap) -> AppResult<Response> {
    Ok(respond(services::public::by_slug(&state, &slug).await?, &headers))
}

#[utoipa::path(
    get,
    path = "/api/v1/public/weather",
    tag = "public",
    params(WeatherQuery),
    responses((status = 200, body = Object), (status = 400, description = "Bad request")),
)]
pub async fn weather(State(state): State<AppState>, Query(q): Query<WeatherQuery>) -> AppResult<Response> {
    let w = services::weather::current(&state, q.latitude, q.longitude, q.units.as_deref()).await?;
    let mut res = Json(&*w).into_response();
    res.headers_mut().insert(header::CACHE_CONTROL, HeaderValue::from_static("public, max-age=600"));
    Ok(res)
}

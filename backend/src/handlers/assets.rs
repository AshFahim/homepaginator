use axum::{
    Json,
    extract::{Multipart, Path, Query, State},
    http::{HeaderValue, StatusCode, header},
    response::{IntoResponse, Response},
};
use serde_json::json;
use uuid::Uuid;

use crate::{
    auth::AuthUser,
    errors::{AppError, AppResult},
    handlers::extract::ApiJson,
    schemas::dto::{AssetListQuery, AssetResponse, FaviconRequest},
    services::{self, assets::MAX_UPLOAD_BYTES},
    state::AppState,
};

#[utoipa::path(
    post,
    path = "/api/v1/assets/upload",
    tag = "assets",
    request_body(content_type = "multipart/form-data", description = "Form field `file`: PNG, JPEG, WebP or GIF up to 10 MiB"),
    responses((status = 201, body = AssetResponse), (status = 400, description = "Bad request"), (status = 401, description = "Authentication required"), (status = 422, description = "Validation failed (JSON Pointer paths in details)")),
    security(("session" = [])),
)]
pub async fn upload(State(state): State<AppState>, auth: AuthUser, mut multipart: Multipart) -> AppResult<(StatusCode, Json<AssetResponse>)> {
    while let Some(field) = multipart.next_field().await.map_err(|_| AppError::BadRequest("Invalid upload."))? {
        if field.name() != Some("file") {
            continue;
        }
        let filename = field.file_name().unwrap_or("image").to_owned();
        let bytes = field.bytes().await.map_err(|_| AppError::PayloadTooLarge)?;
        if bytes.len() > MAX_UPLOAD_BYTES {
            return Err(AppError::PayloadTooLarge);
        }
        let asset = services::assets::upload(&state, auth, &filename, bytes).await?;
        return Ok((StatusCode::CREATED, Json(AssetResponse::new(asset, &state.config.asset_origin))));
    }
    Err(AppError::validation("/file", "required", "Choose an image to upload."))
}

#[utoipa::path(
    get,
    path = "/api/v1/assets",
    tag = "assets",
    params(AssetListQuery),
    responses((status = 200, body = Object), (status = 400, description = "Bad request"), (status = 401, description = "Authentication required")),
    security(("session" = [])),
)]
pub async fn list(State(state): State<AppState>, auth: AuthUser, Query(q): Query<AssetListQuery>) -> AppResult<Json<serde_json::Value>> {
    let items: Vec<AssetResponse> = services::assets::list(&state, auth, q.kind.as_deref())
        .await?
        .into_iter()
        .map(|a| AssetResponse::new(a, &state.config.asset_origin))
        .collect();
    Ok(Json(json!({ "items": items })))
}

#[utoipa::path(
    delete,
    path = "/api/v1/assets/{id}",
    tag = "assets",
    params(("id" = Uuid, Path, description = "Homepage or resource id")),
    responses((status = 204), (status = 404, description = "Not found (or not yours)"), (status = 401, description = "Authentication required")),
    security(("session" = [])),
)]
pub async fn delete(State(state): State<AppState>, auth: AuthUser, Path(id): Path<Uuid>) -> AppResult<StatusCode> {
    services::assets::delete(&state, auth, id).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    post,
    path = "/api/v1/assets/favicon",
    tag = "assets",
    request_body = FaviconRequest,
    responses((status = 201, body = AssetResponse), (status = 400, description = "Bad request"), (status = 401, description = "Authentication required"), (status = 422, description = "Validation failed (JSON Pointer paths in details)")),
    security(("session" = [])),
)]
pub async fn favicon(
    State(state): State<AppState>,
    auth: AuthUser,
    ApiJson(req): ApiJson<FaviconRequest>,
) -> AppResult<(StatusCode, Json<AssetResponse>)> {
    let asset = services::favicons::fetch(&state, auth, &req.url).await?;
    Ok((StatusCode::CREATED, Json(AssetResponse::new(asset, &state.config.asset_origin))))
}

fn serve(content_type: String, bytes: bytes::Bytes) -> Response {
    let mut res = bytes.into_response();
    let h = res.headers_mut();
    if let Ok(v) = HeaderValue::from_str(&content_type) {
        h.insert(header::CONTENT_TYPE, v);
    }
    h.insert(header::CACHE_CONTROL, HeaderValue::from_static("public, max-age=31536000, immutable"));
    h.insert(header::X_CONTENT_TYPE_OPTIONS, HeaderValue::from_static("nosniff"));
    h.insert("cross-origin-resource-policy", HeaderValue::from_static("cross-origin"));
    h.insert(header::CONTENT_SECURITY_POLICY, HeaderValue::from_static("default-src 'none'; sandbox"));
    h.insert(header::CONTENT_DISPOSITION, HeaderValue::from_static("inline"));
    res
}

/// Asset origin: `GET /assets/{id}`.
pub async fn read(State(state): State<AppState>, Path(id): Path<Uuid>) -> AppResult<Response> {
    let (ct, bytes) = services::assets::read(&state, id, None).await?;
    Ok(serve(ct, bytes))
}

/// Asset origin: `GET /assets/{id}/w/{width}` (resized variant, falls back to original).
pub async fn read_variant(State(state): State<AppState>, Path((id, width)): Path<(Uuid, u32)>) -> AppResult<Response> {
    let (ct, bytes) = services::assets::read(&state, id, Some(width)).await?;
    Ok(serve(ct, bytes))
}

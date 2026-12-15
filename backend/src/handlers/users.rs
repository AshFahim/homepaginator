use std::collections::BTreeMap;

use axum::{Json, extract::{Path, State}, http::StatusCode};
use serde_json::Value;

use crate::{
    auth::AuthUser,
    errors::AppResult,
    handlers::extract::ApiJson,
    schemas::dto::{DeleteAccountRequest, PutPreferenceRequest, UpdateProfileRequest, UserResponse},
    services,
    state::AppState,
};

#[utoipa::path(
    get,
    path = "/api/v1/users/me",
    tag = "users",
    responses((status = 200, body = UserResponse), (status = 400, description = "Bad request"), (status = 401, description = "Authentication required")),
    security(("session" = [])),
)]
pub async fn me(State(state): State<AppState>, auth: AuthUser) -> AppResult<Json<UserResponse>> {
    Ok(Json(services::users::me(&state, auth).await?.into()))
}

#[utoipa::path(
    patch,
    path = "/api/v1/users/me",
    tag = "users",
    request_body = UpdateProfileRequest,
    responses((status = 200, body = UserResponse), (status = 400, description = "Bad request"), (status = 401, description = "Authentication required"), (status = 422, description = "Validation failed (JSON Pointer paths in details)")),
    security(("session" = [])),
)]
pub async fn update_me(
    State(state): State<AppState>,
    auth: AuthUser,
    ApiJson(req): ApiJson<UpdateProfileRequest>,
) -> AppResult<Json<UserResponse>> {
    Ok(Json(services::users::update_profile(&state, auth, req).await?.into()))
}

#[utoipa::path(
    delete,
    path = "/api/v1/users/me",
    tag = "users",
    request_body = DeleteAccountRequest,
    responses((status = 204), (status = 400, description = "Bad request"), (status = 401, description = "Authentication required"), (status = 422, description = "Validation failed (JSON Pointer paths in details)")),
    security(("session" = [])),
)]
pub async fn delete_me(
    State(state): State<AppState>,
    auth: AuthUser,
    ApiJson(req): ApiJson<DeleteAccountRequest>,
) -> AppResult<StatusCode> {
    services::users::delete_account(&state, auth, req.password).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    get,
    path = "/api/v1/users/me/preferences",
    tag = "users",
    responses((status = 200, body = Object), (status = 400, description = "Bad request"), (status = 401, description = "Authentication required")),
    security(("session" = [])),
)]
pub async fn preferences(State(state): State<AppState>, auth: AuthUser) -> AppResult<Json<BTreeMap<String, Value>>> {
    Ok(Json(services::users::preferences(&state, auth).await?))
}

#[utoipa::path(
    put,
    path = "/api/v1/users/me/preferences/{key}",
    tag = "users",
    request_body = PutPreferenceRequest,
    params(("key" = String, Path, description = "Preference key")),
    responses((status = 204), (status = 404, description = "Not found (or not yours)"), (status = 401, description = "Authentication required"), (status = 422, description = "Validation failed (JSON Pointer paths in details)")),
    security(("session" = [])),
)]
pub async fn put_preference(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(key): Path<String>,
    ApiJson(req): ApiJson<PutPreferenceRequest>,
) -> AppResult<StatusCode> {
    services::users::set_preference(&state, auth, &key, req.value).await?;
    Ok(StatusCode::NO_CONTENT)
}

use axum::{Json, extract::State, http::{HeaderMap, StatusCode}};

use crate::{
    auth::AuthUser,
    errors::AppResult,
    handlers::extract::{ApiJson, user_agent},
    schemas::dto::{ChangePasswordRequest, LoginRequest, RegisterRequest, SessionResponse, UserResponse},
    services,
    state::AppState,
};

#[utoipa::path(
    post,
    path = "/api/v1/auth/register",
    tag = "auth",
    request_body = RegisterRequest,
    responses((status = 201, body = SessionResponse), (status = 400, description = "Bad request"), (status = 422, description = "Validation failed (JSON Pointer paths in details)")),
)]
pub async fn register(
    State(state): State<AppState>,
    headers: HeaderMap,
    ApiJson(req): ApiJson<RegisterRequest>,
) -> AppResult<(StatusCode, Json<SessionResponse>)> {
    let s = services::auth::register(&state, req, user_agent(&headers)).await?;
    Ok((StatusCode::CREATED, Json(SessionResponse { token: s.token, expires_at: s.expires_at, user: s.user.into() })))
}

#[utoipa::path(
    post,
    path = "/api/v1/auth/login",
    tag = "auth",
    request_body = LoginRequest,
    responses((status = 200, body = SessionResponse), (status = 400, description = "Bad request"), (status = 422, description = "Validation failed (JSON Pointer paths in details)")),
)]
pub async fn login(
    State(state): State<AppState>,
    headers: HeaderMap,
    ApiJson(req): ApiJson<LoginRequest>,
) -> AppResult<Json<SessionResponse>> {
    let s = services::auth::login(&state, req, user_agent(&headers)).await?;
    Ok(Json(SessionResponse { token: s.token, expires_at: s.expires_at, user: s.user.into() }))
}

#[utoipa::path(
    post,
    path = "/api/v1/auth/logout",
    tag = "auth",
    responses((status = 204), (status = 400, description = "Bad request"), (status = 401, description = "Authentication required")),
    security(("session" = [])),
)]
pub async fn logout(State(state): State<AppState>, auth: AuthUser) -> AppResult<StatusCode> {
    services::auth::logout(&state, auth).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    get,
    path = "/api/v1/auth/me",
    tag = "auth",
    responses((status = 200, body = UserResponse), (status = 400, description = "Bad request"), (status = 401, description = "Authentication required")),
    security(("session" = [])),
)]
pub async fn me(State(state): State<AppState>, auth: AuthUser) -> AppResult<Json<UserResponse>> {
    Ok(Json(services::users::me(&state, auth).await?.into()))
}

#[utoipa::path(
    post,
    path = "/api/v1/auth/password",
    tag = "auth",
    request_body = ChangePasswordRequest,
    responses((status = 204), (status = 400, description = "Bad request"), (status = 401, description = "Authentication required"), (status = 422, description = "Validation failed (JSON Pointer paths in details)")),
    security(("session" = [])),
)]
pub async fn change_password(
    State(state): State<AppState>,
    auth: AuthUser,
    ApiJson(req): ApiJson<ChangePasswordRequest>,
) -> AppResult<StatusCode> {
    services::auth::change_password(&state, auth, req.current_password, req.new_password).await?;
    Ok(StatusCode::NO_CONTENT)
}

use axum::{
    Json,
    body::Bytes,
    extract::{Path, Query, State},
    http::{HeaderMap, HeaderValue, StatusCode, header},
    response::{IntoResponse, Response},
};
use serde_json::json;
use uuid::Uuid;

use crate::{
    auth::AuthUser,
    errors::{AppError, AppResult},
    handlers::extract::{ApiJson, OptionalApiJson, if_match_revision},
    schemas::dto::*,
    services,
    state::AppState,
};

fn with_etag(revision: i64, body: impl IntoResponse) -> Response {
    let mut res = body.into_response();
    if let Ok(v) = HeaderValue::from_str(&format!("\"{revision}\"")) {
        res.headers_mut().insert(header::ETAG, v);
    }
    res
}

#[utoipa::path(
    get,
    path = "/api/v1/homepages",
    tag = "homepages",
    params(ListQuery),
    responses((status = 200, body = HomepageListResponse), (status = 400, description = "Bad request"), (status = 401, description = "Authentication required")),
    security(("session" = [])),
)]
pub async fn list(
    State(state): State<AppState>,
    auth: AuthUser,
    Query(q): Query<ListQuery>,
) -> AppResult<Json<HomepageListResponse>> {
    let page = services::homepages::list(&state, auth, q.cursor.as_deref(), q.limit).await?;
    Ok(Json(HomepageListResponse {
        items: page.items.into_iter().map(Into::into).collect(),
        next_cursor: page.next_cursor,
        counts: HomepageCounts { total: page.total, published: page.published },
    }))
}

#[utoipa::path(
    post,
    path = "/api/v1/homepages",
    tag = "homepages",
    request_body = CreateHomepageRequest,
    responses((status = 201, body = HomepageResponse), (status = 400, description = "Bad request"), (status = 401, description = "Authentication required"), (status = 422, description = "Validation failed (JSON Pointer paths in details)")),
    security(("session" = [])),
)]
pub async fn create(
    State(state): State<AppState>,
    auth: AuthUser,
    ApiJson(req): ApiJson<CreateHomepageRequest>,
) -> AppResult<(StatusCode, Json<HomepageResponse>)> {
    let h = services::homepages::create(&state, auth, &req.name, req.description.as_deref(), req.starter).await?;
    Ok((StatusCode::CREATED, Json(h.into())))
}

#[utoipa::path(
    post,
    path = "/api/v1/homepages/from-template/{template_id}",
    tag = "templates",
    request_body = CreateFromTemplateRequest,
    params(("template_id" = Uuid, Path, description = "Template id")),
    responses((status = 201, body = HomepageResponse), (status = 404, description = "Not found (or not yours)"), (status = 401, description = "Authentication required"), (status = 422, description = "Validation failed (JSON Pointer paths in details)")),
    security(("session" = [])),
)]
pub async fn create_from_template(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(template_id): Path<Uuid>,
    OptionalApiJson(body): OptionalApiJson<CreateFromTemplateRequest>,
) -> AppResult<(StatusCode, Json<HomepageResponse>)> {
    let name = body.and_then(|b| b.name);
    let h = services::templates::create_homepage(&state, auth, template_id, name.as_deref()).await?;
    Ok((StatusCode::CREATED, Json(h.into())))
}

#[utoipa::path(
    get,
    path = "/api/v1/homepages/{id}",
    tag = "homepages",
    params(("id" = Uuid, Path, description = "Homepage or resource id")),
    responses((status = 200, body = HomepageResponse), (status = 404, description = "Not found (or not yours)"), (status = 401, description = "Authentication required")),
    security(("session" = [])),
)]
pub async fn get(State(state): State<AppState>, auth: AuthUser, Path(id): Path<Uuid>) -> AppResult<Json<HomepageResponse>> {
    Ok(Json(services::homepages::get(&state, auth, id).await?.into()))
}

#[utoipa::path(
    patch,
    path = "/api/v1/homepages/{id}",
    tag = "homepages",
    request_body = UpdateHomepageRequest,
    params(("id" = Uuid, Path, description = "Homepage or resource id")),
    responses((status = 200, body = HomepageResponse), (status = 404, description = "Not found (or not yours)"), (status = 401, description = "Authentication required"), (status = 422, description = "Validation failed (JSON Pointer paths in details)")),
    security(("session" = [])),
)]
pub async fn update(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
    ApiJson(req): ApiJson<UpdateHomepageRequest>,
) -> AppResult<Json<HomepageResponse>> {
    Ok(Json(services::homepages::update(&state, auth, id, req).await?.into()))
}

#[utoipa::path(
    delete,
    path = "/api/v1/homepages/{id}",
    tag = "homepages",
    params(("id" = Uuid, Path, description = "Homepage or resource id")),
    responses((status = 204), (status = 404, description = "Not found (or not yours)"), (status = 401, description = "Authentication required")),
    security(("session" = [])),
)]
pub async fn delete(State(state): State<AppState>, auth: AuthUser, Path(id): Path<Uuid>) -> AppResult<StatusCode> {
    services::homepages::delete(&state, auth, id).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    post,
    path = "/api/v1/homepages/{id}/duplicate",
    tag = "homepages",
    request_body = DuplicateRequest,
    params(("id" = Uuid, Path, description = "Homepage or resource id")),
    responses((status = 201, body = HomepageResponse), (status = 404, description = "Not found (or not yours)"), (status = 401, description = "Authentication required"), (status = 422, description = "Validation failed (JSON Pointer paths in details)")),
    security(("session" = [])),
)]
pub async fn duplicate(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
    OptionalApiJson(body): OptionalApiJson<DuplicateRequest>,
) -> AppResult<(StatusCode, Json<HomepageResponse>)> {
    let name = body.and_then(|b| b.name);
    let h = services::homepages::duplicate(&state, auth, id, name.as_deref()).await?;
    Ok((StatusCode::CREATED, Json(h.into())))
}

#[utoipa::path(
    get,
    path = "/api/v1/homepages/{id}/configuration",
    tag = "configuration",
    params(("id" = Uuid, Path, description = "Homepage or resource id")),
    responses((status = 200, body = ConfigurationResponse), (status = 404, description = "Not found (or not yours)"), (status = 401, description = "Authentication required")),
    security(("session" = [])),
)]
pub async fn get_configuration(State(state): State<AppState>, auth: AuthUser, Path(id): Path<Uuid>) -> AppResult<Response> {
    let (configuration, draft_revision, schema_version) = services::homepages::configuration(&state, auth, id).await?;
    Ok(with_etag(draft_revision, Json(ConfigurationResponse { configuration, draft_revision, schema_version })))
}

/// Body: the configuration document. Requires `If-Match: "<draft_revision>"`.
#[utoipa::path(
    put,
    path = "/api/v1/homepages/{id}/configuration",
    tag = "configuration",
    request_body(content = Object, description = "Homepage configuration document (shared/schemas)"),
    params(("id" = Uuid, Path, description = "Homepage or resource id"), ("If-Match" = String, Header, description = "Current draft revision, e.g. \"12\"")),
    responses((status = 200, body = ConfigurationResponse), (status = 404, description = "Not found (or not yours)"), (status = 401, description = "Authentication required"), (status = 422, description = "Validation failed (JSON Pointer paths in details)")),
    security(("session" = [])),
)]
pub async fn put_configuration(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
    headers: HeaderMap,
    body: Bytes,
) -> AppResult<Response> {
    let is_json = headers
        .get(header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .is_some_and(|v| v.starts_with("application/json"));
    if !is_json {
        return Err(AppError::UnsupportedMediaType);
    }
    let expected = if_match_revision(&headers)?;
    let (draft_revision, configuration) = services::homepages::save_configuration(&state, auth, id, expected, &body).await?;
    Ok(with_etag(
        draft_revision,
        Json(ConfigurationResponse { configuration, draft_revision, schema_version: crate::schemas::config::CURRENT_SCHEMA_VERSION as i32 }),
    ))
}

#[utoipa::path(
    post,
    path = "/api/v1/homepages/{id}/preview",
    tag = "configuration",
    params(("id" = Uuid, Path, description = "Homepage or resource id")),
    responses((status = 200, body = PreviewTokenResponse), (status = 404, description = "Not found (or not yours)"), (status = 401, description = "Authentication required")),
    security(("session" = [])),
)]
pub async fn preview_token(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<PreviewTokenResponse>> {
    let (token, expires_at) = services::sandbox::preview_token(&state, auth, id).await?;
    Ok(Json(PreviewTokenResponse { token, expires_at }))
}

#[utoipa::path(
    post,
    path = "/api/v1/homepages/{id}/publish",
    tag = "publishing",
    request_body = PublishRequest,
    params(("id" = Uuid, Path, description = "Homepage or resource id")),
    responses((status = 200, body = HomepageResponse), (status = 404, description = "Not found (or not yours)"), (status = 401, description = "Authentication required"), (status = 422, description = "Validation failed (JSON Pointer paths in details)")),
    security(("session" = [])),
)]
pub async fn publish(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
    OptionalApiJson(body): OptionalApiJson<PublishRequest>,
) -> AppResult<Json<HomepageResponse>> {
    let expected = body.and_then(|b| b.expected_revision);
    Ok(Json(services::publishing::publish(&state, auth, id, expected).await?.into()))
}

#[utoipa::path(
    post,
    path = "/api/v1/homepages/{id}/unpublish",
    tag = "publishing",
    params(("id" = Uuid, Path, description = "Homepage or resource id")),
    responses((status = 200, body = HomepageResponse), (status = 404, description = "Not found (or not yours)"), (status = 401, description = "Authentication required")),
    security(("session" = [])),
)]
pub async fn unpublish(State(state): State<AppState>, auth: AuthUser, Path(id): Path<Uuid>) -> AppResult<Json<HomepageResponse>> {
    Ok(Json(services::publishing::unpublish(&state, auth, id).await?.into()))
}

#[utoipa::path(
    get,
    path = "/api/v1/homepages/{id}/versions",
    tag = "publishing",
    params(("id" = Uuid, Path, description = "Homepage or resource id")),
    responses((status = 200, body = Object), (status = 404, description = "Not found (or not yours)"), (status = 401, description = "Authentication required")),
    security(("session" = [])),
)]
pub async fn versions(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<serde_json::Value>> {
    let (homepage, list) = services::publishing::list_versions(&state, auth, id).await?;
    let current = homepage.published_version_id.filter(|_| homepage.status == "published");
    let items: Vec<VersionResponse> = list.into_iter().map(|v| VersionResponse::new(v, current)).collect();
    Ok(Json(json!({ "items": items })))
}

#[utoipa::path(
    get,
    path = "/api/v1/homepages/{id}/versions/{version_id}",
    tag = "publishing",
    params(("id" = Uuid, Path, description = "Homepage or resource id"), ("version_id" = Uuid, Path, description = "Version id")),
    responses((status = 200, body = Object), (status = 404, description = "Not found (or not yours)"), (status = 401, description = "Authentication required")),
    security(("session" = [])),
)]
pub async fn version(
    State(state): State<AppState>,
    auth: AuthUser,
    Path((id, version_id)): Path<(Uuid, Uuid)>,
) -> AppResult<Json<serde_json::Value>> {
    let configuration = services::publishing::version_configuration(&state, auth, id, version_id).await?;
    Ok(Json(json!({ "id": version_id, "configuration": configuration })))
}

#[utoipa::path(
    post,
    path = "/api/v1/homepages/{id}/versions/{version_id}/restore",
    tag = "publishing",
    params(("id" = Uuid, Path, description = "Homepage or resource id"), ("version_id" = Uuid, Path, description = "Version id")),
    responses((status = 200, body = ConfigurationResponse), (status = 404, description = "Not found (or not yours)"), (status = 401, description = "Authentication required")),
    security(("session" = [])),
)]
pub async fn restore(
    State(state): State<AppState>,
    auth: AuthUser,
    Path((id, version_id)): Path<(Uuid, Uuid)>,
) -> AppResult<Response> {
    let (draft_revision, configuration) = services::publishing::restore(&state, auth, id, version_id).await?;
    Ok(with_etag(
        draft_revision,
        Json(ConfigurationResponse { configuration, draft_revision, schema_version: crate::schemas::config::CURRENT_SCHEMA_VERSION as i32 }),
    ))
}

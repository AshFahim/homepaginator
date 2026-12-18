use axum::{Json, extract::{Path, Query, State}};
use serde_json::json;
use uuid::Uuid;

use crate::{errors::AppResult, schemas::dto::{TemplateQuery, TemplateResponse}, services, state::AppState};

#[utoipa::path(
    get,
    path = "/api/v1/templates",
    tag = "templates",
    params(TemplateQuery),
    responses((status = 200, body = Object), (status = 400, description = "Bad request")),
)]
pub async fn list(State(state): State<AppState>, Query(q): Query<TemplateQuery>) -> AppResult<Json<serde_json::Value>> {
    let items: Vec<TemplateResponse> =
        services::templates::list(&state, q.category.as_deref()).await?.into_iter().map(Into::into).collect();
    Ok(Json(json!({ "items": items, "categories": services::templates::CATEGORIES })))
}

#[utoipa::path(
    get,
    path = "/api/v1/templates/{id}",
    tag = "templates",
    params(("id" = Uuid, Path, description = "Homepage or resource id")),
    responses((status = 200, body = TemplateResponse), (status = 404, description = "Not found (or not yours)")),
)]
pub async fn get(State(state): State<AppState>, Path(id): Path<Uuid>) -> AppResult<Json<TemplateResponse>> {
    Ok(Json(services::templates::get(&state, id).await?.into()))
}

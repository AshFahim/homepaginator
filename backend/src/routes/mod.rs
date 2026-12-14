//! Route table. API routes live under `/api/v1`; `/sandbox/*` and `/assets/*` are served
//! only when the request's Host matches the configured sandbox / asset origin.

use axum::{
    Router,
    extract::{DefaultBodyLimit, Request, State},
    http::{StatusCode, header},
    middleware::{self, Next},
    response::{IntoResponse, Response},
    routing::{get, post, put},
};
use url::Url;

use crate::{
    handlers::{assets, auth, health, homepages, public, sandbox, templates, users},
    middleware::rate_limit::{api_limit, auth_limit, public_limit},
    state::AppState,
};

const API_BODY_LIMIT: usize = 300 * 1024;
const UPLOAD_BODY_LIMIT: usize = 11 * 1024 * 1024;

pub fn api(state: &AppState) -> Router<AppState> {
    let auth_routes = Router::new()
        .route("/auth/register", post(auth::register))
        .route("/auth/login", post(auth::login))
        .route_layer(middleware::from_fn_with_state(state.clone(), auth_limit));

    let uploads = Router::new()
        .route("/assets/upload", post(assets::upload))
        .layer(DefaultBodyLimit::max(UPLOAD_BODY_LIMIT));

    let authed = Router::new()
        .route("/auth/logout", post(auth::logout))
        .route("/auth/me", get(auth::me))
        .route("/auth/password", post(auth::change_password))
        .route("/users/me", get(users::me).patch(users::update_me).delete(users::delete_me))
        .route("/users/me/preferences", get(users::preferences))
        .route("/users/me/preferences/{key}", put(users::put_preference))
        .route("/homepages", get(homepages::list).post(homepages::create))
        .route("/homepages/from-template/{template_id}", post(homepages::create_from_template))
        .route("/homepages/{id}", get(homepages::get).patch(homepages::update).delete(homepages::delete))
        .route("/homepages/{id}/duplicate", post(homepages::duplicate))
        .route("/homepages/{id}/configuration", get(homepages::get_configuration).put(homepages::put_configuration))
        .route("/homepages/{id}/preview", post(homepages::preview_token))
        .route("/homepages/{id}/publish", post(homepages::publish))
        .route("/homepages/{id}/unpublish", post(homepages::unpublish))
        .route("/homepages/{id}/versions", get(homepages::versions))
        .route("/homepages/{id}/versions/{version_id}", get(homepages::version))
        .route("/homepages/{id}/versions/{version_id}/restore", post(homepages::restore))
        .route("/assets", get(assets::list))
        .route("/assets/favicon", post(assets::favicon))
        .route("/assets/{id}", axum::routing::delete(assets::delete))
        .layer(DefaultBodyLimit::max(API_BODY_LIMIT))
        .merge(uploads)
        .route_layer(middleware::from_fn_with_state(state.clone(), api_limit));

    let open = Router::new()
        .route("/templates", get(templates::list))
        .route("/templates/{id}", get(templates::get))
        .route("/public/users/{username}", get(public::by_username))
        .route("/public/homepages/{slug}", get(public::by_slug))
        .route("/public/weather", get(public::weather))
        .route("/openapi.json", get(openapi_json))
        .route_layer(middleware::from_fn_with_state(state.clone(), public_limit));

    Router::new()
        .merge(auth_routes.layer(DefaultBodyLimit::max(API_BODY_LIMIT)))
        .merge(authed)
        .merge(open)
}

async fn openapi_json() -> impl IntoResponse {
    use utoipa::OpenApi;
    axum::Json(crate::openapi::ApiDoc::openapi())
}

fn authority(origin: &str) -> Option<String> {
    let url = Url::parse(origin).ok()?;
    let host = url.host_str()?;
    Some(match url.port() {
        Some(p) => format!("{host}:{p}"),
        None => host.to_owned(),
    })
}

#[derive(Clone)]
struct ExpectedHost(Option<String>);

async fn host_guard(State(expected): State<ExpectedHost>, req: Request, next: Next) -> Response {
    let host = req.headers().get(header::HOST).and_then(|v| v.to_str().ok());
    match (&expected.0, host) {
        (Some(e), Some(h)) if e.eq_ignore_ascii_case(h) => next.run(req).await,
        _ => StatusCode::NOT_FOUND.into_response(),
    }
}

pub fn sandbox(state: &AppState) -> Router<AppState> {
    Router::new()
        .route("/sandbox/v/{version_id}/{component_id}", get(sandbox::published))
        .route("/sandbox/preview/{token}/{component_id}", get(sandbox::preview))
        .route_layer(middleware::from_fn_with_state(ExpectedHost(authority(&state.config.sandbox_origin)), host_guard))
        .route_layer(middleware::from_fn_with_state(state.clone(), public_limit))
}

pub fn asset_files(state: &AppState) -> Router<AppState> {
    Router::new()
        .route("/assets/{id}", get(assets::read))
        .route("/assets/{id}/w/{width}", get(assets::read_variant))
        .route_layer(middleware::from_fn_with_state(ExpectedHost(authority(&state.config.asset_origin)), host_guard))
}

pub fn health() -> Router<AppState> {
    Router::new().route("/health/live", get(health::live)).route("/health/ready", get(health::ready))
}

//! Application error type and the JSON error envelope:
//! `{ "error": { "code", "message", "details?", "request_id" } }`.

use axum::{
    Json,
    http::{HeaderValue, StatusCode, header},
    response::{IntoResponse, Response},
};
use serde::Serialize;
use serde_json::{Value, json};

tokio::task_local! {
    /// Request id of the request being handled (set by `middleware::request_context`).
    pub static REQUEST_ID: String;
}

/// One validation problem, addressed by a JSON Pointer path.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct Violation {
    pub path: String,
    pub code: &'static str,
    pub message: String,
}

impl Violation {
    pub fn new(path: impl Into<String>, code: &'static str, message: impl Into<String>) -> Self {
        Self { path: path.into(), code, message: message.into() }
    }
}

#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("not found")]
    NotFound,
    #[error("authentication required")]
    Unauthenticated,
    #[error("invalid email or password")]
    InvalidCredentials,
    #[error("forbidden")]
    Forbidden,
    #[error("validation failed")]
    Validation(Vec<Violation>),
    #[error("conflict: {code}")]
    Conflict { code: &'static str, message: &'static str, details: Option<Value> },
    #[error("precondition required")]
    PreconditionRequired,
    #[error("payload too large")]
    PayloadTooLarge,
    #[error("unsupported media type")]
    UnsupportedMediaType,
    #[error("rate limited")]
    RateLimited { retry_after_secs: u64 },
    #[error("bad request: {0}")]
    BadRequest(&'static str),
    #[error("upstream unavailable")]
    UpstreamUnavailable,
    #[error(transparent)]
    Internal(#[from] anyhow::Error),
}

impl AppError {
    pub fn conflict(code: &'static str, message: &'static str) -> Self {
        Self::Conflict { code, message, details: None }
    }

    pub fn validation(path: impl Into<String>, code: &'static str, message: impl Into<String>) -> Self {
        Self::Validation(vec![Violation::new(path, code, message)])
    }

    fn parts(&self) -> (StatusCode, &'static str, String) {
        match self {
            Self::NotFound => (StatusCode::NOT_FOUND, "not_found", "The requested resource was not found.".into()),
            Self::Unauthenticated => (StatusCode::UNAUTHORIZED, "unauthenticated", "Please sign in to continue.".into()),
            Self::InvalidCredentials => {
                (StatusCode::UNAUTHORIZED, "invalid_credentials", "Incorrect email or password.".into())
            }
            Self::Forbidden => (StatusCode::FORBIDDEN, "forbidden", "You are not allowed to do that.".into()),
            Self::Validation(_) => {
                (StatusCode::UNPROCESSABLE_ENTITY, "validation_failed", "Some fields are invalid.".into())
            }
            Self::Conflict { code, message, .. } => (StatusCode::CONFLICT, code, (*message).into()),
            Self::PreconditionRequired => (
                StatusCode::PRECONDITION_REQUIRED,
                "precondition_required",
                "An If-Match header with the current revision is required.".into(),
            ),
            Self::PayloadTooLarge => (StatusCode::PAYLOAD_TOO_LARGE, "payload_too_large", "The request is too large.".into()),
            Self::UnsupportedMediaType => {
                (StatusCode::UNSUPPORTED_MEDIA_TYPE, "unsupported_media_type", "This file type is not supported.".into())
            }
            Self::RateLimited { .. } => {
                (StatusCode::TOO_MANY_REQUESTS, "rate_limited", "Too many requests. Please slow down.".into())
            }
            Self::BadRequest(msg) => (StatusCode::BAD_REQUEST, "bad_request", (*msg).into()),
            Self::UpstreamUnavailable => {
                (StatusCode::BAD_GATEWAY, "upstream_unavailable", "An external service is unavailable.".into())
            }
            Self::Internal(_) => {
                (StatusCode::INTERNAL_SERVER_ERROR, "internal_error", "Something went wrong on our side.".into())
            }
        }
    }
}

pub fn current_request_id() -> Option<String> {
    REQUEST_ID.try_with(Clone::clone).ok()
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        if let Self::Internal(err) = &self {
            tracing::error!(error = ?err, "internal error");
        }
        let (status, code, message) = self.parts();
        let details = match &self {
            Self::Validation(v) => Some(json!(v)),
            Self::Conflict { details, .. } => details.clone(),
            _ => None,
        };
        let mut body = json!({ "error": { "code": code, "message": message, "request_id": current_request_id() } });
        if let Some(details) = details {
            body["error"]["details"] = details;
        }
        let mut response = (status, Json(body)).into_response();
        if let Self::RateLimited { retry_after_secs } = self {
            if let Ok(v) = HeaderValue::from_str(&retry_after_secs.to_string()) {
                response.headers_mut().insert(header::RETRY_AFTER, v);
            }
        }
        response
    }
}

/// Maps database errors; unique violations are translated by constraint name.
impl From<sqlx::Error> for AppError {
    fn from(err: sqlx::Error) -> Self {
        if let sqlx::Error::Database(db) = &err {
            match db.constraint() {
                Some("uq_users_email") => return Self::conflict("email_taken", "An account with this email already exists."),
                Some("uq_users_username") => return Self::conflict("username_taken", "This username is already taken."),
                Some("uq_homepages_slug") => return Self::conflict("slug_taken", "This URL slug is already taken."),
                Some("uq_homepages_user_default") => {
                    return Self::conflict("default_conflict", "Another homepage became the default at the same time.");
                }
                Some("uq_homepage_versions_homepage_number") => {
                    return Self::conflict("publish_conflict", "Another publish happened at the same time. Try again.");
                }
                Some("ck_homepages_draft_configuration_size") => return Self::PayloadTooLarge,
                _ => {}
            }
        }
        Self::Internal(anyhow::Error::new(err))
    }
}

pub type AppResult<T> = Result<T, AppError>;

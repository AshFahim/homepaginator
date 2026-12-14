//! Makes the request id available to error responses (task-local) and response headers.

use axum::{extract::Request, middleware::Next, response::Response};

use crate::errors::REQUEST_ID;

pub async fn request_context(req: Request, next: Next) -> Response {
    let id = req
        .headers()
        .get("x-request-id")
        .and_then(|v| v.to_str().ok())
        .filter(|v| v.len() <= 64 && v.chars().all(|c| c.is_ascii_alphanumeric() || c == '-'))
        .map_or_else(|| uuid::Uuid::new_v4().to_string(), str::to_owned);
    REQUEST_ID.scope(id, next.run(req)).await
}

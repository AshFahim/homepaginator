//! In-process keyed rate limiting (governor). Redis-backed limits can replace this when
//! running several instances; Redis stays optional.

use std::{hash::Hash, num::NonZeroU32, sync::Arc, time::Duration};

use axum::{
    extract::{Request, State},
    middleware::Next,
    response::{IntoResponse, Response},
};
use governor::{DefaultKeyedRateLimiter, Quota, RateLimiter, clock::Clock};
use sha2::{Digest, Sha256};

use crate::{errors::AppError, state::AppState, utils::client_ip::client_ip};

pub struct Limiter<K: Hash + Eq + Clone> {
    inner: DefaultKeyedRateLimiter<K>,
}

impl<K: Hash + Eq + Clone> Limiter<K> {
    pub fn per_minute(per_minute: u32, burst: u32) -> Self {
        let quota = Quota::per_minute(NonZeroU32::new(per_minute.max(1)).unwrap_or(NonZeroU32::MIN))
            .allow_burst(NonZeroU32::new(burst.max(1)).unwrap_or(NonZeroU32::MIN));
        Self { inner: RateLimiter::keyed(quota) }
    }

    pub fn check(&self, key: &K) -> Result<(), AppError> {
        self.inner.check_key(key).map_err(|not_until| {
            let wait: Duration = not_until.wait_time_from(governor::clock::DefaultClock::default().now());
            AppError::RateLimited { retry_after_secs: wait.as_secs().max(1) }
        })
    }

    pub fn retain_recent(&self) {
        self.inner.retain_recent();
    }
}

pub struct RateLimits {
    /// Public homepage and sandbox reads, per IP.
    pub public: Limiter<String>,
    /// Login/registration, per IP.
    pub auth_ip: Limiter<String>,
    /// Login attempts per email address.
    pub auth_email: Limiter<String>,
    /// Authenticated API calls, per session.
    pub api: Limiter<String>,
    /// Uploads and favicon fetches, per user.
    pub uploads: Limiter<String>,
}

impl RateLimits {
    pub fn new(auth_per_minute: u32) -> Self {
        Self {
            public: Limiter::per_minute(240, 120),
            auth_ip: Limiter::per_minute(auth_per_minute, auth_per_minute.div_ceil(2)),
            auth_email: Limiter::per_minute(10, 5),
            api: Limiter::per_minute(300, 120),
            uploads: Limiter::per_minute(30, 10),
        }
    }

    pub fn cleanup(&self) {
        self.public.retain_recent();
        self.auth_ip.retain_recent();
        self.auth_email.retain_recent();
        self.api.retain_recent();
        self.uploads.retain_recent();
    }
}

impl Default for RateLimits {
    fn default() -> Self {
        Self::new(20)
    }
}

pub fn ip_key(state: &AppState, req: &Request) -> String {
    client_ip(req, state.config.trusted_proxy_header.as_deref()).map_or_else(|| "unknown".into(), |ip| ip.to_string())
}

/// Per-IP limit for public endpoints.
pub async fn public_limit(State(state): State<AppState>, req: Request, next: Next) -> Response {
    let key = ip_key(&state, &req);
    match state.rate_limits.public.check(&key) {
        Ok(()) => next.run(req).await,
        Err(e) => e.into_response(),
    }
}

/// Per-IP limit for login/registration.
pub async fn auth_limit(State(state): State<AppState>, req: Request, next: Next) -> Response {
    let key = ip_key(&state, &req);
    match state.rate_limits.auth_ip.check(&key) {
        Ok(()) => next.run(req).await,
        Err(e) => e.into_response(),
    }
}

/// Per-credential limit for authenticated endpoints (falls back to IP).
pub async fn api_limit(State(state): State<AppState>, req: Request, next: Next) -> Response {
    let key = req
        .headers()
        .get(axum::http::header::AUTHORIZATION)
        .map(|v| hex::encode(&Sha256::digest(v.as_bytes())[..12]))
        .unwrap_or_else(|| ip_key(&state, &req));
    match state.rate_limits.api.check(&key) {
        Ok(()) => next.run(req).await,
        Err(e) => e.into_response(),
    }
}

pub type SharedRateLimits = Arc<RateLimits>;

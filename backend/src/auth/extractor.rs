//! `AuthUser` extractor: resolves `Authorization: Bearer <session token>` to a user.

use axum::{extract::FromRequestParts, http::request::Parts};
use uuid::Uuid;

use crate::{errors::AppError, services, state::AppState};

#[derive(Debug, Clone, Copy)]
pub struct AuthUser {
    pub user_id: Uuid,
    pub session_id: Uuid,
}

fn bearer(parts: &Parts) -> Option<&str> {
    let value = parts.headers.get(axum::http::header::AUTHORIZATION)?.to_str().ok()?;
    let (scheme, token) = value.split_once(' ')?;
    scheme.eq_ignore_ascii_case("bearer").then(|| token.trim())
}

impl FromRequestParts<AppState> for AuthUser {
    type Rejection = AppError;

    async fn from_request_parts(parts: &mut Parts, state: &AppState) -> Result<Self, Self::Rejection> {
        if let Some(existing) = parts.extensions.get::<AuthUser>() {
            return Ok(*existing);
        }
        let token = bearer(parts).ok_or(AppError::Unauthenticated)?;
        let user = services::auth::authenticate(state, token).await?;
        parts.extensions.insert(user);
        Ok(user)
    }
}

/// Like [`AuthUser`] but yields `None` instead of 401 when no valid session is presented.
#[derive(Debug, Clone, Copy)]
pub struct OptionalAuthUser(pub Option<AuthUser>);

impl FromRequestParts<AppState> for OptionalAuthUser {
    type Rejection = AppError;

    async fn from_request_parts(parts: &mut Parts, state: &AppState) -> Result<Self, Self::Rejection> {
        if bearer(parts).is_none() {
            return Ok(Self(None));
        }
        match AuthUser::from_request_parts(parts, state).await {
            Ok(u) => Ok(Self(Some(u))),
            Err(AppError::Unauthenticated) => Ok(Self(None)),
            Err(e) => Err(e),
        }
    }
}

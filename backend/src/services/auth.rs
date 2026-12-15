use chrono::{Duration as ChronoDuration, Utc};
use uuid::Uuid;

use crate::{
    auth::{AuthUser, password, tokens},
    errors::{AppError, AppResult, Violation},
    models::User,
    repositories::{sessions, users},
    schemas::dto::{LoginRequest, RegisterRequest},
    state::AppState,
    utils::text::{UsernameError, clean_line, normalize_email, normalize_username},
};

pub struct IssuedSession {
    pub token: String,
    pub expires_at: chrono::DateTime<Utc>,
    pub user: User,
}

/// Re-validate idle sessions at most this often (limits write amplification).
const TOUCH_INTERVAL_SECS: i64 = 300;

fn truncate_user_agent(ua: Option<&str>) -> Option<String> {
    ua.map(|s| s.chars().filter(|c| !c.is_control()).take(256).collect())
}

async fn issue_session(state: &AppState, user: User, user_agent: Option<&str>) -> AppResult<IssuedSession> {
    let token = tokens::generate();
    let hash = tokens::hash(&token).ok_or_else(|| AppError::Internal(anyhow::anyhow!("token hash failed")))?;
    let lifetime = ChronoDuration::from_std(state.config.session_absolute_lifetime).map_err(|e| AppError::Internal(e.into()))?;
    let expires_at = Utc::now() + lifetime;
    sessions::insert(&state.db, Uuid::now_v7(), user.id, &hash, truncate_user_agent(user_agent).as_deref(), expires_at).await?;
    Ok(IssuedSession { token, expires_at, user })
}

pub fn validate_username(raw: &str) -> Result<String, Violation> {
    normalize_username(raw).map_err(|e| match e {
        UsernameError::Format => Violation::new(
            "/username",
            "invalid_username",
            "Use 3–32 lowercase letters, numbers or single hyphens (not at the start or end).",
        ),
        UsernameError::Reserved => Violation::new("/username", "username_reserved", "This username is reserved."),
    })
}

pub fn validate_display_name(raw: &str) -> Result<String, Violation> {
    match clean_line(raw) {
        Some(name) if name.chars().count() <= 80 => Ok(name),
        Some(_) => Err(Violation::new("/display_name", "too_long", "Use at most 80 characters.")),
        None => Err(Violation::new("/display_name", "required", "Enter a display name.")),
    }
}

pub async fn register(state: &AppState, req: RegisterRequest, user_agent: Option<&str>) -> AppResult<IssuedSession> {
    let mut violations = Vec::new();
    let email = normalize_email(&req.email);
    if email.is_none() {
        violations.push(Violation::new("/email", "invalid_email", "Enter a valid email address."));
    }
    let username = validate_username(&req.username).map_err(|v| violations.push(v)).ok();
    let display_name = validate_display_name(&req.display_name).map_err(|v| violations.push(v)).ok();
    if let Err(v) = password::check_policy(&req.password, email.as_deref().unwrap_or_default()) {
        violations.push(v);
    }
    let (Some(email), Some(username), Some(display_name), true) = (email, username, display_name, violations.is_empty())
    else {
        return Err(AppError::Validation(violations));
    };
    let hash = password::hash(req.password).await?;
    let user = users::insert(&state.db, Uuid::now_v7(), &email, &hash, &username, &display_name).await?;
    tracing::info!(target: "audit", event = "register", user_id = %user.id);
    issue_session(state, user, user_agent).await
}

pub async fn login(state: &AppState, req: LoginRequest, user_agent: Option<&str>) -> AppResult<IssuedSession> {
    let email = normalize_email(&req.email).unwrap_or_default();
    state.rate_limits.auth_email.check(&email)?;
    if req.password.len() > password::MAX_PASSWORD_LEN * 4 {
        return Err(AppError::InvalidCredentials);
    }
    let creds = if email.is_empty() { None } else { users::find_credentials_by_email(&state.db, &email).await? };
    let ok = password::verify(req.password, creds.as_ref().map(|c| c.password_hash.clone())).await?;
    let Some(creds) = creds.filter(|_| ok) else {
        tracing::info!(target: "audit", event = "login_failed");
        return Err(AppError::InvalidCredentials);
    };
    let user = users::find_by_id(&state.db, creds.id).await?.ok_or(AppError::InvalidCredentials)?;
    tracing::info!(target: "audit", event = "login", user_id = %user.id);
    issue_session(state, user, user_agent).await
}

pub async fn authenticate(state: &AppState, token: &str) -> AppResult<AuthUser> {
    let hash = tokens::hash(token).ok_or(AppError::Unauthenticated)?;
    let idle = ChronoDuration::from_std(state.config.session_idle_timeout).map_err(|e| AppError::Internal(e.into()))?;
    let session = sessions::find_valid(&state.db, &hash, Utc::now() - idle).await?.ok_or(AppError::Unauthenticated)?;
    if (Utc::now() - session.last_seen_at).num_seconds() > TOUCH_INTERVAL_SECS {
        sessions::touch(&state.db, session.id).await?;
    }
    Ok(AuthUser { user_id: session.user_id, session_id: session.id })
}

pub async fn logout(state: &AppState, auth: AuthUser) -> AppResult<()> {
    sessions::delete(&state.db, auth.session_id).await?;
    tracing::info!(target: "audit", event = "logout", user_id = %auth.user_id);
    Ok(())
}

pub async fn change_password(state: &AppState, auth: AuthUser, current: String, new: String) -> AppResult<()> {
    let hash = users::find_password_hash(&state.db, auth.user_id).await?.ok_or(AppError::Unauthenticated)?;
    if !password::verify(current, Some(hash)).await? {
        return Err(AppError::validation("/current_password", "invalid_password", "Your current password is incorrect."));
    }
    let user = users::find_by_id(&state.db, auth.user_id).await?.ok_or(AppError::Unauthenticated)?;
    password::check_policy(&new, &user.email).map_err(|mut v| {
        v.path = "/new_password".into();
        AppError::Validation(vec![v])
    })?;
    let new_hash = password::hash(new).await?;
    let mut tx = state.db.begin().await?;
    users::update_password(&mut *tx, auth.user_id, &new_hash).await?;
    let revoked = sessions::delete_for_user(&mut *tx, auth.user_id, Some(auth.session_id)).await?;
    tx.commit().await?;
    tracing::info!(target: "audit", event = "password_changed", user_id = %auth.user_id, revoked_sessions = revoked);
    Ok(())
}

/// Verifies the password of the signed-in user (for destructive actions).
pub async fn confirm_password(state: &AppState, auth: AuthUser, password: String) -> AppResult<()> {
    let hash = users::find_password_hash(&state.db, auth.user_id).await?.ok_or(AppError::Unauthenticated)?;
    if password::verify(password, Some(hash)).await? {
        Ok(())
    } else {
        Err(AppError::validation("/password", "invalid_password", "The password is incorrect."))
    }
}

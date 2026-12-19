//! Custom HTML documents served from the isolated sandbox origin.
//!
//! Authorization is by URL capability only (no cookies): published version ids for public
//! pages, HMAC-signed short-lived tokens for editor previews.

use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use chrono::{DateTime, Duration, Utc};
use hmac::{Hmac, Mac};
use serde_json::Value;
use sha2::Sha256;
use uuid::Uuid;

use crate::{
    auth::AuthUser,
    errors::{AppError, AppResult},
    repositories::homepages,
    schemas::config::{self, HomepageConfig, types::*},
    services::{custom_html, public},
    state::AppState,
};

const PREVIEW_TTL_MINUTES: i64 = 10;

/// Token = base64url("homepage_id|user_id|exp_unix") + "." + base64url(hmac).
pub fn issue_preview_token(
    secret: &[u8],
    homepage_id: Uuid,
    user_id: Uuid,
    now: DateTime<Utc>,
) -> anyhow::Result<(String, DateTime<Utc>)> {
    let exp = now + Duration::minutes(PREVIEW_TTL_MINUTES);
    let payload = format!("{homepage_id}|{user_id}|{}", exp.timestamp());
    let mut m = Hmac::<Sha256>::new_from_slice(secret)?;
    m.update(payload.as_bytes());
    let sig = m.finalize().into_bytes();
    Ok((format!("{}.{}", URL_SAFE_NO_PAD.encode(&payload), URL_SAFE_NO_PAD.encode(sig)), exp))
}

pub fn verify_preview_token(secret: &[u8], token: &str, now: DateTime<Utc>) -> Option<(Uuid, Uuid)> {
    let (payload_b64, sig_b64) = token.split_once('.')?;
    let payload = String::from_utf8(URL_SAFE_NO_PAD.decode(payload_b64).ok()?).ok()?;
    let sig = URL_SAFE_NO_PAD.decode(sig_b64).ok()?;
    let mut m = Hmac::<Sha256>::new_from_slice(secret).ok()?;
    m.update(payload.as_bytes());
    m.verify_slice(&sig).ok()?;
    let mut parts = payload.split('|');
    let homepage_id = parts.next()?.parse().ok()?;
    let user_id = parts.next()?.parse().ok()?;
    let exp: i64 = parts.next()?.parse().ok()?;
    (parts.next().is_none() && exp > now.timestamp()).then_some((homepage_id, user_id))
}

pub async fn preview_token(state: &AppState, auth: AuthUser, homepage_id: Uuid) -> AppResult<(String, DateTime<Utc>)> {
    state.rate_limits.uploads.check(&format!("preview:{}", auth.user_id))?;
    homepages::find_owned(&state.db, homepage_id, auth.user_id).await?.ok_or(AppError::NotFound)?;
    Ok(issue_preview_token(&state.config.sandbox_token_secret, homepage_id, auth.user_id, Utc::now())?)
}

fn find_custom_html(cfg: &Value, component_id: &str) -> Option<CustomHtmlProps> {
    let upgraded = config::upgrade(cfg.clone()).ok()?;
    let doc: HomepageConfig = serde_json::from_value(upgraded).ok()?;
    doc.sections.into_iter().find_map(|s| match s {
        Section::Content { components, .. } => components.into_iter().find_map(|c| match c {
            Component::CustomHtml { id, properties, .. } if id == component_id => Some(properties),
            _ => None,
        }),
        Section::Widget { component, .. } => match *component {
            Component::CustomHtml { id, properties, .. } if id == component_id => Some(properties),
            _ => None,
        },
        Section::ShortcutGroup { .. } => None,
    })
}

const BASE_CSS: &str = "*,*::before,*::after{box-sizing:border-box}html,body{margin:0;padding:0}\
body{font-family:system-ui,-apple-system,'Segoe UI',sans-serif;line-height:1.5;color:#e8eaf0;background:transparent}\
img{max-width:100%;height:auto}a{color:inherit}";

/// Renders the fixed document template. Content is re-sanitised on every render, so a
/// policy change applies to stored documents immediately.
pub fn render_document(props: &CustomHtmlProps, asset_origin: &str) -> String {
    let html = custom_html::sanitize_html(&props.html, asset_origin).unwrap_or_default();
    let css = custom_html::sanitize_css(&props.css, asset_origin).unwrap_or_default();
    format!(
        "<!doctype html><html lang=\"en\"><head><meta charset=\"utf-8\">\
         <meta name=\"viewport\" content=\"width=device-width,initial-scale=1\">\
         <style>{BASE_CSS}</style><style>{css}</style></head><body>{html}</body></html>"
    )
}

pub fn content_security_policy(asset_origin: &str, app_origin: &str) -> String {
    format!(
        "default-src 'none'; script-src 'none'; style-src 'unsafe-inline'; img-src {asset_origin} data:; \
         font-src {asset_origin}; media-src 'none'; object-src 'none'; connect-src 'none'; frame-src 'none'; \
         child-src 'none'; worker-src 'none'; manifest-src 'none'; form-action 'none'; base-uri 'none'; \
         frame-ancestors {app_origin}; sandbox allow-popups allow-popups-to-escape-sandbox"
    )
}

pub async fn published_document(state: &AppState, version_id: Uuid, component_id: &str) -> AppResult<String> {
    let cfg = public::public_version_configuration(state, version_id).await?;
    let props = find_custom_html(&cfg, component_id).ok_or(AppError::NotFound)?;
    Ok(render_document(&props, &state.config.asset_origin))
}

pub async fn preview_document(state: &AppState, token: &str, component_id: &str) -> AppResult<String> {
    let (homepage_id, user_id) =
        verify_preview_token(&state.config.sandbox_token_secret, token, Utc::now()).ok_or(AppError::NotFound)?;
    let (cfg, _) = homepages::draft_configuration(&state.db, homepage_id, user_id).await?.ok_or(AppError::NotFound)?;
    let props = find_custom_html(&cfg, component_id).ok_or(AppError::NotFound)?;
    Ok(render_document(&props, &state.config.asset_origin))
}

#[cfg(test)]
mod tests {
    use super::*;

    const SECRET: &[u8] = b"test-secret-test-secret-test-secret!";

    #[test]
    fn preview_tokens() {
        let now = Utc::now();
        let (h, u) = (Uuid::now_v7(), Uuid::now_v7());
        let (token, exp) = issue_preview_token(SECRET, h, u, now).unwrap();
        assert!(exp > now);
        assert_eq!(verify_preview_token(SECRET, &token, now), Some((h, u)));
        assert_eq!(verify_preview_token(SECRET, &token, now + Duration::minutes(11)), None, "expired");
        assert_eq!(verify_preview_token(b"another-secret-another-secret-123", &token, now), None, "wrong key");
        let (payload, sig) = token.split_once('.').unwrap();
        let mut tampered = URL_SAFE_NO_PAD.decode(payload).unwrap();
        tampered[0] ^= 1;
        let forged = format!("{}.{sig}", URL_SAFE_NO_PAD.encode(tampered));
        assert_eq!(verify_preview_token(SECRET, &forged, now), None, "tampered");
        assert_eq!(verify_preview_token(SECRET, "garbage", now), None);
    }

    #[test]
    fn document_is_sanitised_and_csp_is_strict() {
        let props = CustomHtmlProps {
            title: "t".into(),
            html: "<p>Hi</p><script>alert(1)</script>".into(),
            css: "p{color:red}".into(),
            height: 100,
        };
        let doc = render_document(&props, "https://assets.example");
        assert!(doc.contains("<p>Hi</p>"));
        assert!(!doc.contains("<script"));
        let csp = content_security_policy("https://assets.example", "https://app.example");
        assert!(csp.contains("script-src 'none'"));
        assert!(csp.contains("frame-ancestors https://app.example"));
        assert!(csp.contains("form-action 'none'"));
        assert!(csp.ends_with("sandbox allow-popups allow-popups-to-escape-sandbox"));
    }
}

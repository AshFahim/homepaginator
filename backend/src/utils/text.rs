//! Username / email / slug normalisation rules shared by services.

use std::sync::LazyLock;

use regex::Regex;

static USERNAME_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^[a-z0-9](?:[a-z0-9-]{1,30}[a-z0-9])$").expect("static regex"));
static EMAIL_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^[^@\s]+@[^@\s]+\.[^@\s]+$").expect("static regex"));
static SLUG_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^[a-z0-9](?:[a-z0-9-]{1,62}[a-z0-9])$").expect("static regex"));

/// Usernames that would collide with routes or be confusing. Checked on signup and rename.
pub const RESERVED_USERNAMES: &[&str] = &[
    "about", "account", "admin", "administrator", "api", "app", "apps", "asset", "assets", "auth", "blog", "dashboard",
    "docs", "edit", "editor", "help", "home", "homepaginator", "login", "logout", "me", "new", "null", "official", "p",
    "preview", "privacy", "public", "register", "root", "sandbox", "security", "settings", "signin", "signup", "static",
    "status", "support", "system", "team", "templates", "terms", "u", "undefined", "user", "users", "www",
];

pub fn normalize_email(raw: &str) -> Option<String> {
    let email = raw.trim().to_lowercase();
    (email.len() <= 254 && EMAIL_RE.is_match(&email)).then_some(email)
}

#[derive(Debug, PartialEq, Eq)]
pub enum UsernameError {
    Format,
    Reserved,
}

pub fn normalize_username(raw: &str) -> Result<String, UsernameError> {
    let username = raw.trim().to_lowercase();
    if !USERNAME_RE.is_match(&username) || username.contains("--") {
        return Err(UsernameError::Format);
    }
    if RESERVED_USERNAMES.contains(&username.as_str()) {
        return Err(UsernameError::Reserved);
    }
    Ok(username)
}

pub fn is_valid_slug(slug: &str) -> bool {
    SLUG_RE.is_match(slug)
}

/// Trims and collapses whitespace; returns `None` when empty.
pub fn clean_line(raw: &str) -> Option<String> {
    let cleaned = raw.split_whitespace().collect::<Vec<_>>().join(" ");
    (!cleaned.is_empty()).then_some(cleaned)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn usernames() {
        assert_eq!(normalize_username(" Alice-Dev ").unwrap(), "alice-dev");
        assert_eq!(normalize_username("abc").unwrap(), "abc");
        assert_eq!(normalize_username("ab"), Err(UsernameError::Format));
        assert_eq!(normalize_username("a"), Err(UsernameError::Format));
        assert_eq!(normalize_username("-abc"), Err(UsernameError::Format));
        assert_eq!(normalize_username("abc-"), Err(UsernameError::Format));
        assert_eq!(normalize_username("a--b"), Err(UsernameError::Format));
        assert_eq!(normalize_username("ab_c"), Err(UsernameError::Format));
        assert_eq!(normalize_username(&"a".repeat(33)), Err(UsernameError::Format));
        assert_eq!(normalize_username("Admin"), Err(UsernameError::Reserved));
        assert_eq!(normalize_username("api"), Err(UsernameError::Reserved));
    }

    #[test]
    fn emails() {
        assert_eq!(normalize_email(" Alice@Example.COM ").as_deref(), Some("alice@example.com"));
        assert!(normalize_email("no-at-sign").is_none());
        assert!(normalize_email("a@b").is_none());
        assert!(normalize_email("a b@c.d").is_none());
    }

    #[test]
    fn slugs() {
        assert!(is_valid_slug("my-page"));
        assert!(!is_valid_slug("My-Page"));
        assert!(!is_valid_slug("x"));
    }
}

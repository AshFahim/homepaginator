//! URL validation for user-supplied links (shortcuts, bookmarks).

use url::Url;

pub const MAX_URL_LEN: usize = 2048;

#[derive(Debug, PartialEq, Eq)]
pub enum UrlError {
    Empty,
    TooLong,
    Invalid,
    Scheme,
    Credentials,
}

impl UrlError {
    pub fn code(&self) -> &'static str {
        match self {
            Self::Empty => "required",
            Self::TooLong => "too_long",
            Self::Invalid => "invalid_url",
            Self::Scheme => "invalid_url_scheme",
            Self::Credentials => "url_credentials_not_allowed",
        }
    }

    pub fn message(&self) -> &'static str {
        match self {
            Self::Empty => "A link is required.",
            Self::TooLong => "Links can be at most 2048 characters.",
            Self::Invalid => "This is not a valid web address.",
            Self::Scheme => "Only http and https links are allowed.",
            Self::Credentials => "Links must not contain a username or password.",
        }
    }
}

/// Validates and normalises an http(s) link. Allowlist-based: only `http:` and `https:`.
pub fn normalize_web_url(raw: &str) -> Result<String, UrlError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(UrlError::Empty);
    }
    if trimmed.len() > MAX_URL_LEN {
        return Err(UrlError::TooLong);
    }
    if trimmed.chars().any(|c| c.is_control()) {
        return Err(UrlError::Invalid);
    }
    let url = Url::parse(trimmed).map_err(|_| UrlError::Invalid)?;
    if !matches!(url.scheme(), "http" | "https") {
        return Err(UrlError::Scheme);
    }
    if url.host_str().is_none_or(str::is_empty) {
        return Err(UrlError::Invalid);
    }
    if !url.username().is_empty() || url.password().is_some() {
        return Err(UrlError::Credentials);
    }
    let out = url.to_string();
    if out.len() > MAX_URL_LEN {
        return Err(UrlError::TooLong);
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_http_and_https() {
        assert_eq!(normalize_web_url(" https://GitHub.com ").unwrap(), "https://github.com/");
        assert_eq!(normalize_web_url("http://example.com/a?b=c#d").unwrap(), "http://example.com/a?b=c#d");
    }

    #[test]
    fn rejects_dangerous_and_invalid() {
        for bad in [
            "javascript:alert(1)",
            "JaVaScRiPt:alert(1)",
            " javascript:alert(1)",
            "data:text/html,<script>",
            "vbscript:msgbox",
            "file:///etc/passwd",
            "blob:https://x/1",
            "ftp://example.com",
            "mailto:a@b.c",
        ] {
            assert_eq!(normalize_web_url(bad), Err(UrlError::Scheme), "{bad}");
        }
        assert_eq!(normalize_web_url("java\tscript:alert(1)"), Err(UrlError::Invalid));
        assert_eq!(normalize_web_url("//example.com"), Err(UrlError::Invalid));
        assert_eq!(normalize_web_url("example.com"), Err(UrlError::Invalid));
        assert_eq!(normalize_web_url(""), Err(UrlError::Empty));
        assert_eq!(normalize_web_url("https://user:pw@example.com"), Err(UrlError::Credentials));
        assert_eq!(normalize_web_url(&format!("https://e.com/{}", "a".repeat(3000))), Err(UrlError::TooLong));
    }
}

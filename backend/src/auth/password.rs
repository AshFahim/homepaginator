//! Argon2id password hashing. CPU-heavy work runs on the blocking pool.

use std::sync::LazyLock;

use argon2::{
    Argon2, PasswordHash, PasswordHasher, PasswordVerifier,
    password_hash::{SaltString, rand_core::OsRng},
};

use crate::errors::{AppError, Violation};

pub const MIN_PASSWORD_LEN: usize = 10;
pub const MAX_PASSWORD_LEN: usize = 128;

/// A small denylist of extremely common passwords (length ≥ 10).
const COMMON_PASSWORDS: &[&str] = &[
    "1234567890", "12345678910", "0123456789", "password123", "password1234", "qwertyuiop", "1q2w3e4r5t",
    "iloveyou123", "abcdefghij", "aaaaaaaaaa", "qwerty1234", "1111111111", "letmein123", "welcome123",
    "administrator", "passw0rd123", "homepaginator",
];

/// Dummy hash used to equalise timing when the email does not exist.
static DUMMY_HASH: LazyLock<String> = LazyLock::new(|| {
    hash_sync("dummy-password-for-timing-parity").unwrap_or_default()
});

pub fn check_policy(password: &str, email: &str) -> Result<(), Violation> {
    let len = password.chars().count();
    if len < MIN_PASSWORD_LEN {
        return Err(Violation::new("/password", "password_too_short", format!("Use at least {MIN_PASSWORD_LEN} characters.")));
    }
    if len > MAX_PASSWORD_LEN {
        return Err(Violation::new("/password", "password_too_long", format!("Use at most {MAX_PASSWORD_LEN} characters.")));
    }
    let lower = password.to_lowercase();
    if COMMON_PASSWORDS.contains(&lower.as_str()) || lower == email.to_lowercase() {
        return Err(Violation::new("/password", "password_too_common", "This password is too easy to guess."));
    }
    Ok(())
}

fn hash_sync(password: &str) -> anyhow::Result<String> {
    let salt = SaltString::generate(&mut OsRng);
    Argon2::default()
        .hash_password(password.as_bytes(), &salt)
        .map(|h| h.to_string())
        .map_err(|e| anyhow::anyhow!("password hashing failed: {e}"))
}

fn verify_sync(password: &str, hash: &str) -> bool {
    PasswordHash::new(hash).is_ok_and(|parsed| Argon2::default().verify_password(password.as_bytes(), &parsed).is_ok())
}

pub async fn hash(password: String) -> Result<String, AppError> {
    tokio::task::spawn_blocking(move || hash_sync(&password))
        .await
        .map_err(|e| AppError::Internal(e.into()))?
        .map_err(AppError::Internal)
}

/// Verifies a password. With `hash = None` (unknown user) it still spends the same time.
pub async fn verify(password: String, hash: Option<String>) -> Result<bool, AppError> {
    tokio::task::spawn_blocking(move || match hash {
        Some(h) => verify_sync(&password, &h),
        None => {
            let _ = verify_sync(&password, &DUMMY_HASH);
            false
        }
    })
    .await
    .map_err(|e| AppError::Internal(e.into()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn policy() {
        assert!(check_policy("short", "a@b.c").is_err());
        assert!(check_policy("1234567890", "a@b.c").is_err());
        assert!(check_policy("a@b.cdefghij", "a@b.cdefghij").is_err());
        assert!(check_policy(&"x".repeat(129), "a@b.c").is_err());
        assert!(check_policy("correct horse battery", "a@b.c").is_ok());
    }

    #[tokio::test]
    async fn hash_and_verify() {
        let h = hash("correct horse battery".into()).await.unwrap();
        assert!(h.starts_with("$argon2id$"));
        assert!(verify("correct horse battery".into(), Some(h.clone())).await.unwrap());
        assert!(!verify("wrong password!!".into(), Some(h)).await.unwrap());
        assert!(!verify("anything at all".into(), None).await.unwrap());
    }
}

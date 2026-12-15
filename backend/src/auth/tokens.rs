//! Opaque session tokens: 32 random bytes, base64url; only SHA-256 hashes are stored.

use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use rand::RngCore;
use sha2::{Digest, Sha256};

pub fn generate() -> String {
    let mut bytes = [0u8; 32];
    rand::rngs::OsRng.fill_bytes(&mut bytes);
    URL_SAFE_NO_PAD.encode(bytes)
}

/// Returns `None` for tokens that cannot have been issued by [`generate`].
pub fn hash(token: &str) -> Option<Vec<u8>> {
    let raw = URL_SAFE_NO_PAD.decode(token.as_bytes()).ok()?;
    (raw.len() == 32).then(|| Sha256::digest(token.as_bytes()).to_vec())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip() {
        let t = generate();
        assert_eq!(t.len(), 43);
        assert_eq!(hash(&t).unwrap().len(), 32);
        assert_ne!(generate(), t);
        assert!(hash("not-a-token").is_none());
        assert!(hash("").is_none());
    }
}

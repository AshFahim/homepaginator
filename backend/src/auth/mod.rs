//! Local email/password authentication with opaque, server-side sessions.
//!
//! Isolated from the homepage modules so an external identity provider can be added later.

pub mod extractor;
pub mod password;
pub mod tokens;

pub use extractor::{AuthUser, OptionalAuthUser};

//! SQL lives here and nowhere else. Functions take an executor so they work inside and
//! outside transactions. Owned queries are always scoped by `user_id`.

pub mod assets;
pub mod homepages;
pub mod preferences;
pub mod sessions;
pub mod templates;
pub mod users;
pub mod versions;

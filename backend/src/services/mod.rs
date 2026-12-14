//! Business rules, authorization decisions and transactions. No HTTP types, no SQL.

pub mod assets;
pub mod auth;
pub mod custom_html;
pub mod favicons;
pub mod homepages;
pub mod maintenance;
pub mod public;
pub mod publishing;
pub mod sandbox;
pub mod templates;
pub mod users;
pub mod weather;

use crate::{schemas::config::ValidationContext, state::AppState};

pub fn validation_context(state: &AppState) -> ValidationContext {
    ValidationContext { asset_origin: state.config.asset_origin.clone() }
}

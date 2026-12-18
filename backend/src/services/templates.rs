use uuid::Uuid;

use crate::{
    auth::AuthUser,
    errors::{AppError, AppResult},
    models::{Homepage, Template},
    repositories::templates,
    services::homepages,
    state::AppState,
    utils::text::clean_line,
};

pub const CATEGORIES: &[&str] = &["minimal", "productivity", "developer", "creative", "personal"];

pub async fn list(state: &AppState, category: Option<&str>) -> AppResult<Vec<Template>> {
    let category = category.filter(|c| !c.is_empty());
    if let Some(c) = category {
        if !CATEGORIES.contains(&c) {
            return Err(AppError::validation("/category", "invalid_category", "Unknown template category."));
        }
    }
    Ok(templates::list_public(&state.db, category).await?)
}

pub async fn get(state: &AppState, id: Uuid) -> AppResult<Template> {
    templates::find_public(&state.db, id).await?.ok_or(AppError::NotFound)
}

pub async fn create_homepage(state: &AppState, auth: AuthUser, id: Uuid, name: Option<&str>) -> AppResult<Homepage> {
    let template = get(state, id).await?;
    let name = name.and_then(clean_line).unwrap_or_else(|| template.name.clone());
    let name: String = name.chars().take(100).collect();
    homepages::create_with_configuration(state, auth, &name, template.description.as_deref(), template.configuration).await
}

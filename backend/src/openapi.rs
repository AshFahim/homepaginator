//! OpenAPI document (utoipa), served at `/api/v1/openapi.json`.
//!
//! The homepage configuration document is described by `shared/schemas` (JSON fixtures,
//! frontend Zod schema, backend serde types); it appears here as a generic object.

use utoipa::{
    Modify, OpenApi,
    openapi::security::{HttpAuthScheme, HttpBuilder, SecurityScheme},
};

use crate::{handlers, schemas::dto::*};

#[derive(OpenApi)]
#[openapi(
    info(title = "Homepaginator API", version = "1.0.0", description = "REST API for Homepaginator. Errors use the envelope {\"error\": {\"code\", \"message\", \"details\", \"request_id\"}}."),
    paths(
        handlers::auth::register,
        handlers::auth::login,
        handlers::auth::logout,
        handlers::auth::me,
        handlers::auth::change_password,
        handlers::users::me,
        handlers::users::update_me,
        handlers::users::delete_me,
        handlers::users::preferences,
        handlers::users::put_preference,
        handlers::homepages::list,
        handlers::homepages::create,
        handlers::homepages::create_from_template,
        handlers::homepages::get,
        handlers::homepages::update,
        handlers::homepages::delete,
        handlers::homepages::duplicate,
        handlers::homepages::get_configuration,
        handlers::homepages::put_configuration,
        handlers::homepages::preview_token,
        handlers::homepages::publish,
        handlers::homepages::unpublish,
        handlers::homepages::versions,
        handlers::homepages::version,
        handlers::homepages::restore,
        handlers::templates::list,
        handlers::templates::get,
        handlers::assets::upload,
        handlers::assets::list,
        handlers::assets::delete,
        handlers::assets::favicon,
        handlers::public::by_username,
        handlers::public::by_slug,
        handlers::public::weather
    ),
    components(schemas(RegisterRequest, LoginRequest, SessionResponse, UserResponse, UpdateProfileRequest, ChangePasswordRequest, DeleteAccountRequest, PutPreferenceRequest, HomepageResponse, HomepageCounts, HomepageListResponse, CreateHomepageRequest, CreateFromTemplateRequest, UpdateHomepageRequest, DuplicateRequest, ConfigurationResponse, PublishRequest, VersionResponse, PreviewTokenResponse, TemplateResponse, AssetResponse, FaviconRequest, PublicOwner, PublicHomepageResponse)),
    modifiers(&SessionAuth),
    tags(
        (name = "auth", description = "Email/password accounts and sessions"),
        (name = "users", description = "Profile, preferences and account deletion"),
        (name = "homepages", description = "Homepage management"),
        (name = "configuration", description = "Draft configuration (optimistic concurrency)"),
        (name = "publishing", description = "Publish, unpublish, versions, restore"),
        (name = "templates", description = "Template gallery"),
        (name = "assets", description = "Image uploads and favicons"),
        (name = "public", description = "Published homepages and widget data (no auth)")
    )
)]
pub struct ApiDoc;

struct SessionAuth;

impl Modify for SessionAuth {
    fn modify(&self, openapi: &mut utoipa::openapi::OpenApi) {
        let components = openapi.components.get_or_insert_with(Default::default);
        components.add_security_scheme(
            "session",
            SecurityScheme::Http(
                HttpBuilder::new()
                    .scheme(HttpAuthScheme::Bearer)
                    .description(Some("Opaque session token from /auth/login or /auth/register"))
                    .build(),
            ),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn document_covers_the_api() {
        let doc = ApiDoc::openapi();
        let json = serde_json::to_value(&doc).unwrap();
        let paths = json["paths"].as_object().unwrap();
        for p in [
            "/api/v1/auth/login",
            "/api/v1/homepages",
            "/api/v1/homepages/{id}/configuration",
            "/api/v1/homepages/{id}/publish",
            "/api/v1/homepages/{id}/versions/{version_id}/restore",
            "/api/v1/public/users/{username}",
            "/api/v1/assets/upload",
        ] {
            assert!(paths.contains_key(p), "missing {p}");
        }
        assert!(paths.len() >= 25);
        assert!(json["components"]["securitySchemes"]["session"].is_object());
    }
}

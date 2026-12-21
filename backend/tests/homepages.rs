mod common;

use axum::http::{Method, StatusCode};
use common::{TestApp, fixture};
use serde_json::json;
use sqlx::PgPool;

#[sqlx::test(migrator = "homepaginator_api::MIGRATOR")]
async fn crud_and_listing(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let user = app.register("alice").await;
    let a = app.create_homepage(&user, "Work").await;
    let b = app.create_homepage(&user, "Personal").await;
    let list = app.get("/api/v1/homepages?limit=1", Some(&user.token)).await;
    assert_eq!(list.status, StatusCode::OK);
    assert_eq!(list.body["items"].as_array().unwrap().len(), 1);
    assert_eq!(list.body["counts"]["total"], 2);
    let cursor = list.body["next_cursor"].as_str().unwrap();
    let page2 = app.get(&format!("/api/v1/homepages?limit=1&cursor={cursor}"), Some(&user.token)).await;
    assert_eq!(page2.body["items"].as_array().unwrap().len(), 1);
    assert!(page2.body["next_cursor"].is_null());

    let first = app.get(&format!("/api/v1/homepages/{a}"), Some(&user.token)).await;
    assert_eq!(first.body["is_default"], true, "first homepage becomes the default");
    let rename = app
        .req(Method::PATCH, &format!("/api/v1/homepages/{b}"), Some(&user.token), Some(json!({ "name": "Home", "is_default": true })))
        .await;
    assert_eq!(rename.status, StatusCode::OK, "{}", rename.text);
    assert_eq!(rename.body["name"], "Home");
    assert_eq!(rename.body["is_default"], true);
    assert_eq!(app.get(&format!("/api/v1/homepages/{a}"), Some(&user.token)).await.body["is_default"], false);

    let dup = app.post(&format!("/api/v1/homepages/{b}/duplicate"), Some(&user.token), json!({})).await;
    assert_eq!(dup.status, StatusCode::CREATED);
    assert_eq!(dup.body["name"], "Home (copy)");

    let del = app.req(Method::DELETE, &format!("/api/v1/homepages/{b}"), Some(&user.token), None).await;
    assert_eq!(del.status, StatusCode::NO_CONTENT);
    assert_eq!(app.get(&format!("/api/v1/homepages/{b}"), Some(&user.token)).await.status, StatusCode::NOT_FOUND);
    let list = app.get("/api/v1/homepages", Some(&user.token)).await;
    let defaults: Vec<_> = list.body["items"].as_array().unwrap().iter().filter(|h| h["is_default"] == true).collect();
    assert_eq!(defaults.len(), 1, "a new default is promoted after deleting the default");
}

#[sqlx::test(migrator = "homepaginator_api::MIGRATOR")]
async fn other_users_resources_are_not_found(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let alice = app.register("alice").await;
    let mallory = app.register("mallory").await;
    let id = app.create_homepage(&alice, "Private stuff").await;
    let (cfg, rev) = app.config(&alice, &id).await;
    let t = Some(mallory.token.as_str());
    assert_eq!(app.get(&format!("/api/v1/homepages/{id}"), t).await.status, StatusCode::NOT_FOUND);
    assert_eq!(app.get(&format!("/api/v1/homepages/{id}/configuration"), t).await.status, StatusCode::NOT_FOUND);
    assert_eq!(app.save(&mallory, &id, &cfg, rev).await.status, StatusCode::NOT_FOUND);
    assert_eq!(app.req(Method::PATCH, &format!("/api/v1/homepages/{id}"), t, Some(json!({ "name": "x" }))).await.status, StatusCode::NOT_FOUND);
    assert_eq!(app.req(Method::DELETE, &format!("/api/v1/homepages/{id}"), t, None).await.status, StatusCode::NOT_FOUND);
    assert_eq!(app.publish(&mallory, &id).await.status, StatusCode::NOT_FOUND);
    assert_eq!(app.post(&format!("/api/v1/homepages/{id}/duplicate"), t, json!({})).await.status, StatusCode::NOT_FOUND);
    assert_eq!(app.get(&format!("/api/v1/homepages/{id}/versions"), t).await.status, StatusCode::NOT_FOUND);
    assert_eq!(app.req(Method::POST, &format!("/api/v1/homepages/{id}/preview"), t, None).await.status, StatusCode::NOT_FOUND);
    // Alice's page is untouched.
    assert_eq!(app.get(&format!("/api/v1/homepages/{id}"), Some(&alice.token)).await.body["name"], "Private stuff");
}

#[sqlx::test(migrator = "homepaginator_api::MIGRATOR")]
async fn draft_save_uses_optimistic_concurrency(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let user = app.register("alice").await;
    let id = app.create_homepage(&user, "Home").await;
    let (mut cfg, rev) = app.config(&user, &id).await;
    cfg["metadata"]["name"] = json!("Renamed in editor");
    let saved = app.save(&user, &id, &cfg, rev).await;
    assert_eq!(saved.status, StatusCode::OK, "{}", saved.text);
    assert_eq!(saved.body["draft_revision"], rev + 1);
    assert_eq!(saved.headers.get("etag").unwrap(), &format!("\"{}\"", rev + 1));
    // Stale revision → 409 with the current revision.
    let stale = app.save(&user, &id, &cfg, rev).await;
    assert_eq!(stale.status, StatusCode::CONFLICT);
    assert_eq!(stale.code(), "revision_mismatch");
    assert_eq!(stale.body["error"]["details"]["current_revision"], rev + 1);
    // Missing If-Match → 428.
    let res = app.req(Method::PUT, &format!("/api/v1/homepages/{id}/configuration"), Some(&user.token), Some(cfg.clone())).await;
    assert_eq!(res.status, StatusCode::PRECONDITION_REQUIRED);
}

#[sqlx::test(migrator = "homepaginator_api::MIGRATOR")]
async fn draft_save_validates_server_side(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let user = app.register("alice").await;
    let id = app.create_homepage(&user, "Home").await;
    let (_, rev) = app.config(&user, &id).await;
    let bad = fixture("invalid/javascript-url.json");
    let res = app.save(&user, &id, &bad, rev).await;
    assert_eq!(res.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(res.body["error"]["details"][0]["code"], "invalid_url_scheme");
    assert_eq!(res.body["error"]["details"][0]["path"], "/sections/0/components/0/properties/url");
    // Asset that belongs to nobody.
    let mut cfg = fixture("valid/minimal.json");
    cfg["theme"]["background"] = json!({ "type": "image", "asset_id": "0194f000-0000-7000-8000-000000000000", "position": "center", "size": "cover", "blur": 0 });
    let res = app.save(&user, &id, &cfg, rev).await;
    assert_eq!(res.body["error"]["details"][0]["code"], "unknown_asset");
    // Oversized body.
    let mut big = fixture("valid/minimal.json");
    big["metadata"]["description"] = json!("x".repeat(400 * 1024));
    let res = app.save(&user, &id, &big, rev).await;
    assert_eq!(res.status, StatusCode::PAYLOAD_TOO_LARGE, "{}", res.text);
    // Full component set round-trips.
    let all = fixture("valid/all-components.json");
    let res = app.save(&user, &id, &all, rev).await;
    assert_eq!(res.status, StatusCode::OK, "{}", res.text);
}

#[sqlx::test(migrator = "homepaginator_api::MIGRATOR")]
async fn templates_create_homepages(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let user = app.register("alice").await;
    let list = app.get("/api/v1/templates", None).await;
    assert_eq!(list.status, StatusCode::OK);
    let templates = list.body["items"].as_array().unwrap();
    assert!(templates.len() >= 3, "seeded templates");
    for t in templates {
        let id = t["id"].as_str().unwrap();
        let res = app.post(&format!("/api/v1/homepages/from-template/{id}"), Some(&user.token), json!({})).await;
        assert_eq!(res.status, StatusCode::CREATED, "template {}: {}", t["slug"], res.text);
    }
    let filtered = app.get("/api/v1/templates?category=developer", None).await;
    assert!(filtered.body["items"].as_array().unwrap().iter().all(|t| t["category"] == "developer"));
    assert_eq!(app.get("/api/v1/templates?category=nope", None).await.status, StatusCode::UNPROCESSABLE_ENTITY);
}

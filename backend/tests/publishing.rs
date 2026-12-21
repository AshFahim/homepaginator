mod common;

use axum::http::{Method, StatusCode};
use common::TestApp;
use serde_json::json;
use sqlx::PgPool;

#[sqlx::test(migrator = "homepaginator_api::MIGRATOR")]
async fn publish_draft_isolation_versions_and_restore(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let user = app.register("alice").await;
    let id = app.create_homepage(&user, "Home").await;

    // Unpublished → public 404.
    assert_eq!(app.get("/api/v1/public/users/alice", None).await.status, StatusCode::NOT_FOUND);
    // Private pages are never public, even when published.
    let published = app.publish(&user, &id).await;
    assert_eq!(published.status, StatusCode::OK, "{}", published.text);
    assert_eq!(published.body["status"], "published");
    assert_eq!(app.get("/api/v1/public/users/alice", None).await.status, StatusCode::NOT_FOUND, "private");

    let res = app.req(Method::PATCH, &format!("/api/v1/homepages/{id}"), Some(&user.token), Some(json!({ "visibility": "public" }))).await;
    assert_eq!(res.status, StatusCode::OK);
    let public = app.get("/api/v1/public/users/alice", None).await;
    assert_eq!(public.status, StatusCode::OK, "{}", public.text);
    assert_eq!(public.body["configuration"]["metadata"]["name"], "Home");
    assert_eq!(public.body["indexable"], true);
    assert!(public.headers.get("x-robots-tag").is_none());
    assert!(!public.text.contains("@example.test"), "no email in public payload");
    assert!(public.body.get("draft_configuration").is_none());
    let etag = public.headers.get("etag").unwrap().to_str().unwrap().to_owned();
    let cached = app.req_with(Method::GET, "/api/v1/public/users/alice", None, None, &[("if-none-match", &etag)]).await;
    assert_eq!(cached.status, StatusCode::NOT_MODIFIED);

    // Edit draft → public unchanged.
    let (mut cfg, rev) = app.config(&user, &id).await;
    cfg["metadata"]["name"] = json!("Draft name");
    assert_eq!(app.save(&user, &id, &cfg, rev).await.status, StatusCode::OK);
    let public = app.get("/api/v1/public/users/alice", None).await;
    assert_eq!(public.body["configuration"]["metadata"]["name"], "Home");
    let detail = app.get(&format!("/api/v1/homepages/{id}"), Some(&user.token)).await;
    assert_eq!(detail.body["has_unpublished_changes"], true);

    // Publishing with a stale reviewed revision is rejected.
    let stale = app.post(&format!("/api/v1/homepages/{id}/publish"), Some(&user.token), json!({ "expected_revision": rev })).await;
    assert_eq!(stale.status, StatusCode::CONFLICT);
    // Republish → visitor sees the new version (cache invalidated).
    let res = app.post(&format!("/api/v1/homepages/{id}/publish"), Some(&user.token), json!({ "expected_revision": rev + 1 })).await;
    assert_eq!(res.status, StatusCode::OK, "{}", res.text);
    let public = app.get("/api/v1/public/users/alice", None).await;
    assert_eq!(public.body["configuration"]["metadata"]["name"], "Draft name");
    assert_ne!(public.headers.get("etag").unwrap().to_str().unwrap(), etag);

    // Versions + restore.
    let versions = app.get(&format!("/api/v1/homepages/{id}/versions"), Some(&user.token)).await;
    let items = versions.body["items"].as_array().unwrap();
    assert_eq!(items.len(), 2);
    assert_eq!(items[0]["version_number"], 2);
    assert_eq!(items[0]["is_current"], true);
    let v1 = items[1]["id"].as_str().unwrap();
    let restored = app.req(Method::POST, &format!("/api/v1/homepages/{id}/versions/{v1}/restore"), Some(&user.token), None).await;
    assert_eq!(restored.status, StatusCode::OK, "{}", restored.text);
    assert_eq!(restored.body["configuration"]["metadata"]["name"], "Home");
    // Restore does not publish.
    assert_eq!(app.get("/api/v1/public/users/alice", None).await.body["configuration"]["metadata"]["name"], "Draft name");

    // Unpublish → 404.
    let res = app.req(Method::POST, &format!("/api/v1/homepages/{id}/unpublish"), Some(&user.token), None).await;
    assert_eq!(res.body["status"], "draft");
    assert_eq!(app.get("/api/v1/public/users/alice", None).await.status, StatusCode::NOT_FOUND);
}

#[sqlx::test(migrator = "homepaginator_api::MIGRATOR")]
async fn unlisted_slug_and_archive(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let user = app.register("bob").await;
    let id = app.create_homepage(&user, "Bob").await;
    let res = app
        .req(Method::PATCH, &format!("/api/v1/homepages/{id}"), Some(&user.token), Some(json!({ "visibility": "unlisted", "slug": "Bobs-Start" })))
        .await;
    assert_eq!(res.status, StatusCode::OK, "{}", res.text);
    assert_eq!(res.body["slug"], "bobs-start");
    app.publish(&user, &id).await;
    let public = app.get("/api/v1/public/homepages/bobs-start", None).await;
    assert_eq!(public.status, StatusCode::OK);
    assert_eq!(public.headers.get("x-robots-tag").unwrap(), "noindex, nofollow");
    assert_eq!(public.body["indexable"], false);
    // Slug uniqueness across users.
    let eve = app.register("eve").await;
    let other = app.create_homepage(&eve, "Eve").await;
    let res = app.req(Method::PATCH, &format!("/api/v1/homepages/{other}"), Some(&eve.token), Some(json!({ "slug": "bobs-start" }))).await;
    assert_eq!(res.code(), "slug_taken");
    // Archive hides it and blocks publishing.
    let res = app.req(Method::PATCH, &format!("/api/v1/homepages/{id}"), Some(&user.token), Some(json!({ "archived": true }))).await;
    assert_eq!(res.body["status"], "archived");
    assert_eq!(app.get("/api/v1/public/homepages/bobs-start", None).await.status, StatusCode::NOT_FOUND);
    assert_eq!(app.publish(&user, &id).await.code(), "homepage_archived");
}

#[sqlx::test(migrator = "homepaginator_api::MIGRATOR")]
async fn username_change_invalidates_public_cache(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let user = app.register("carol").await;
    let id = app.create_homepage(&user, "C").await;
    app.req(Method::PATCH, &format!("/api/v1/homepages/{id}"), Some(&user.token), Some(json!({ "visibility": "public" }))).await;
    app.publish(&user, &id).await;
    assert_eq!(app.get("/api/v1/public/users/carol", None).await.status, StatusCode::OK);
    app.req(Method::PATCH, "/api/v1/users/me", Some(&user.token), Some(json!({ "username": "carol-new" }))).await;
    assert_eq!(app.get("/api/v1/public/users/carol", None).await.status, StatusCode::NOT_FOUND);
    assert_eq!(app.get("/api/v1/public/users/carol-new", None).await.status, StatusCode::OK);
}

#[sqlx::test(migrator = "homepaginator_api::MIGRATOR")]
async fn custom_html_sandbox(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let user = app.register("dana").await;
    let id = app.create_homepage(&user, "D").await;
    let (_, rev) = app.config(&user, &id).await;
    let mut cfg = common::fixture("valid/minimal.json");
    cfg["sections"] = json!([{ "id": "w", "type": "widget", "component": { "id": "html-1", "type": "custom_html",
        "properties": { "title": "Note", "height": 100,
            "html": "<p class=\"x\">Hello</p><script>alert(1)</script><img src=x onerror=alert(1)>",
            "css": ".x { color: red }" } } }]);
    let saved = app.save(&user, &id, &cfg, rev).await;
    assert_eq!(saved.status, StatusCode::OK, "{}", saved.text);
    let stored = saved.body["configuration"]["sections"][0]["component"]["properties"]["html"].as_str().unwrap();
    assert!(!stored.contains("script") && !stored.contains("onerror"), "{stored}");

    // Preview via signed token on the sandbox host.
    let token = app.req(Method::POST, &format!("/api/v1/homepages/{id}/preview"), Some(&user.token), None).await;
    let token = token.body["token"].as_str().unwrap().to_owned();
    let doc = app.get(&format!("/sandbox/preview/{token}/html-1"), None).await;
    assert_eq!(doc.status, StatusCode::OK);
    assert!(doc.text.contains("<p class=\"x\">Hello</p>"));
    assert!(!doc.text.contains("<script"));
    let csp = doc.headers.get("content-security-policy").unwrap().to_str().unwrap();
    assert!(csp.contains("script-src 'none'") && csp.contains("sandbox allow-popups allow-popups-to-escape-sandbox"));
    assert!(csp.contains("frame-ancestors http://localhost:5173"));
    assert_eq!(doc.headers.get("cache-control").unwrap(), "no-store");
    assert!(doc.headers.get("set-cookie").is_none());
    // Tampered token / wrong host → 404.
    assert_eq!(app.get(&format!("/sandbox/preview/{token}x/html-1"), None).await.status, StatusCode::NOT_FOUND);
    let wrong_host = app.req_with(Method::GET, &format!("/sandbox/preview/{token}/html-1"), None, None, &[("host", "localhost:5173")]).await;
    assert_eq!(wrong_host.status, StatusCode::NOT_FOUND);

    // Published document: only while the page is public/unlisted and published.
    app.publish(&user, &id).await;
    let detail = app.get(&format!("/api/v1/homepages/{id}"), Some(&user.token)).await;
    let version = detail.body["published_version_id"].as_str().unwrap().to_owned();
    assert_eq!(app.get(&format!("/sandbox/v/{version}/html-1"), None).await.status, StatusCode::NOT_FOUND, "private");
    app.req(Method::PATCH, &format!("/api/v1/homepages/{id}"), Some(&user.token), Some(json!({ "visibility": "public" }))).await;
    let doc = app.get(&format!("/sandbox/v/{version}/html-1"), None).await;
    assert_eq!(doc.status, StatusCode::OK);
    assert!(doc.headers.get("cache-control").unwrap().to_str().unwrap().contains("immutable"));
    // Public payload never contains the custom HTML source.
    let public = app.get("/api/v1/public/users/dana", None).await;
    assert_eq!(public.body["configuration"]["sections"][0]["component"]["properties"]["html"], "");
}

#[sqlx::test(migrator = "homepaginator_api::MIGRATOR")]
async fn asset_upload_serve_and_ownership(pool: PgPool) {
    use axum::body::Body;
    use axum::http::{Request, header};
    let app = TestApp::new(pool).await;
    let alice = app.register("alice").await;
    let bob = app.register("bob").await;
    let mut png = std::io::Cursor::new(Vec::new());
    image::DynamicImage::new_rgb8(800, 400).write_to(&mut png, image::ImageFormat::Png).unwrap();
    let png = png.into_inner();
    let boundary = "XBOUNDARYX";
    let mut body = format!("--{boundary}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"bg.png\"\r\nContent-Type: image/png\r\n\r\n").into_bytes();
    body.extend_from_slice(&png);
    body.extend_from_slice(format!("\r\n--{boundary}--\r\n").as_bytes());
    let req = Request::builder()
        .method(Method::POST)
        .uri("/api/v1/assets/upload")
        .header(header::HOST, "127.0.0.1:8080")
        .header(header::AUTHORIZATION, format!("Bearer {}", alice.token))
        .header(header::CONTENT_TYPE, format!("multipart/form-data; boundary={boundary}"))
        .body(Body::from(body))
        .unwrap();
    let res = app.send(req).await;
    assert_eq!(res.status, StatusCode::CREATED, "{}", res.text);
    let asset_id = res.body["id"].as_str().unwrap().to_owned();
    assert_eq!(res.body["width"], 800);

    let file = app.get(&format!("/assets/{asset_id}"), None).await;
    assert_eq!(file.status, StatusCode::OK);
    assert_eq!(file.headers.get("content-type").unwrap(), "image/png");
    assert_eq!(file.headers.get("x-content-type-options").unwrap(), "nosniff");
    assert_eq!(app.get(&format!("/assets/{asset_id}/w/640"), None).await.status, StatusCode::OK);

    // Bob cannot reference or delete Alice's asset.
    let bob_page = app.create_homepage(&bob, "B").await;
    let (_, rev) = app.config(&bob, &bob_page).await;
    let mut cfg = common::fixture("valid/minimal.json");
    cfg["theme"]["background"] = json!({ "type": "image", "asset_id": asset_id, "position": "center", "size": "cover", "blur": 0 });
    assert_eq!(app.save(&bob, &bob_page, &cfg, rev).await.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(app.req(Method::DELETE, &format!("/api/v1/assets/{asset_id}"), Some(&bob.token), None).await.status, StatusCode::NOT_FOUND);
    // Alice can use it.
    let alice_page = app.create_homepage(&alice, "A").await;
    let (_, rev) = app.config(&alice, &alice_page).await;
    assert_eq!(app.save(&alice, &alice_page, &cfg, rev).await.status, StatusCode::OK);
    assert_eq!(app.req(Method::DELETE, &format!("/api/v1/assets/{asset_id}"), Some(&alice.token), None).await.status, StatusCode::NO_CONTENT);
    homepaginator_api::services::maintenance::tick(&app.state).await.unwrap();
    assert_eq!(app.get(&format!("/assets/{asset_id}"), None).await.status, StatusCode::NOT_FOUND);
}

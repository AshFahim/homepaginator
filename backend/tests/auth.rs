mod common;

use axum::http::{Method, StatusCode};
use common::TestApp;
use serde_json::json;
use sqlx::PgPool;

#[sqlx::test(migrator = "homepaginator_api::MIGRATOR")]
async fn register_login_me_logout(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let user = app.register("alice").await;
    let me = app.get("/api/v1/auth/me", Some(&user.token)).await;
    assert_eq!(me.status, StatusCode::OK);
    assert_eq!(me.body["username"], "alice");
    assert!(me.body.get("password_hash").is_none());

    let login = app.post("/api/v1/auth/login", None, json!({ "email": "ALICE@example.test", "password": user.password })).await;
    assert_eq!(login.status, StatusCode::OK, "{}", login.text);
    let token2 = login.body["token"].as_str().unwrap().to_owned();
    assert_ne!(token2, user.token);

    let out = app.req(Method::POST, "/api/v1/auth/logout", Some(&token2), None).await;
    assert_eq!(out.status, StatusCode::NO_CONTENT);
    assert_eq!(app.get("/api/v1/auth/me", Some(&token2)).await.status, StatusCode::UNAUTHORIZED);
    // Other session unaffected.
    assert_eq!(app.get("/api/v1/auth/me", Some(&user.token)).await.status, StatusCode::OK);
}

#[sqlx::test(migrator = "homepaginator_api::MIGRATOR")]
async fn wrong_password_and_unknown_email_look_identical(pool: PgPool) {
    let app = TestApp::new(pool).await;
    app.register("bob").await;
    let wrong = app.post("/api/v1/auth/login", None, json!({ "email": "bob@example.test", "password": "nope nope nope" })).await;
    let unknown = app.post("/api/v1/auth/login", None, json!({ "email": "ghost@example.test", "password": "nope nope nope" })).await;
    assert_eq!(wrong.status, StatusCode::UNAUTHORIZED);
    assert_eq!(unknown.status, StatusCode::UNAUTHORIZED);
    assert_eq!(wrong.code(), "invalid_credentials");
    assert_eq!(wrong.body["error"]["message"], unknown.body["error"]["message"]);
}

#[sqlx::test(migrator = "homepaginator_api::MIGRATOR")]
async fn registration_validation_and_uniqueness(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let bad = app
        .post("/api/v1/auth/register", None, json!({ "email": "nope", "password": "short", "username": "Admin", "display_name": "" }))
        .await;
    assert_eq!(bad.status, StatusCode::UNPROCESSABLE_ENTITY);
    let paths: Vec<&str> = bad.body["error"]["details"].as_array().unwrap().iter().map(|d| d["path"].as_str().unwrap()).collect();
    for p in ["/email", "/username", "/display_name", "/password"] {
        assert!(paths.contains(&p), "{paths:?}");
    }
    app.register("carol").await;
    let dup_user = app
        .post("/api/v1/auth/register", None, json!({ "email": "other@example.test", "password": "correct horse battery", "username": "CAROL", "display_name": "C" }))
        .await;
    assert_eq!(dup_user.status, StatusCode::CONFLICT);
    assert_eq!(dup_user.code(), "username_taken");
    let dup_email = app
        .post("/api/v1/auth/register", None, json!({ "email": "Carol@Example.test", "password": "correct horse battery", "username": "carol2", "display_name": "C" }))
        .await;
    assert_eq!(dup_email.code(), "email_taken");
}

#[sqlx::test(migrator = "homepaginator_api::MIGRATOR")]
async fn bearer_validation(pool: PgPool) {
    let app = TestApp::new(pool.clone()).await;
    assert_eq!(app.get("/api/v1/auth/me", None).await.code(), "unauthenticated");
    assert_eq!(app.get("/api/v1/auth/me", Some("garbage")).await.status, StatusCode::UNAUTHORIZED);
    assert_eq!(app.get("/api/v1/auth/me", Some(&"A".repeat(43))).await.status, StatusCode::UNAUTHORIZED);
    let user = app.register("dave").await;
    // Idle-expired session.
    sqlx::query("UPDATE sessions SET last_seen_at = now() - interval '25 hours'").execute(&pool).await.unwrap();
    assert_eq!(app.get("/api/v1/auth/me", Some(&user.token)).await.status, StatusCode::UNAUTHORIZED);
    // Absolute-expired session.
    let user2 = app.register("erin").await;
    sqlx::query("UPDATE sessions SET expires_at = now() - interval '1 second'").execute(&pool).await.unwrap();
    assert_eq!(app.get("/api/v1/auth/me", Some(&user2.token)).await.status, StatusCode::UNAUTHORIZED);
}

#[sqlx::test(migrator = "homepaginator_api::MIGRATOR")]
async fn password_change_revokes_other_sessions(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let user = app.register("frank").await;
    let other = app.post("/api/v1/auth/login", None, json!({ "email": user.email, "password": user.password })).await;
    let other_token = other.body["token"].as_str().unwrap().to_owned();
    let wrong = app
        .post("/api/v1/auth/password", Some(&user.token), json!({ "current_password": "bad", "new_password": "a brand new password" }))
        .await;
    assert_eq!(wrong.status, StatusCode::UNPROCESSABLE_ENTITY);
    let ok = app
        .post("/api/v1/auth/password", Some(&user.token), json!({ "current_password": user.password, "new_password": "a brand new password" }))
        .await;
    assert_eq!(ok.status, StatusCode::NO_CONTENT, "{}", ok.text);
    assert_eq!(app.get("/api/v1/auth/me", Some(&other_token)).await.status, StatusCode::UNAUTHORIZED);
    assert_eq!(app.get("/api/v1/auth/me", Some(&user.token)).await.status, StatusCode::OK);
    let relogin = app.post("/api/v1/auth/login", None, json!({ "email": user.email, "password": "a brand new password" })).await;
    assert_eq!(relogin.status, StatusCode::OK);
}

#[sqlx::test(migrator = "homepaginator_api::MIGRATOR")]
async fn account_deletion(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let user = app.register("gina").await;
    let id = app.create_homepage(&user, "Home").await;
    assert_eq!(app.publish(&user, &id).await.status, StatusCode::OK);
    let res = app.req(Method::DELETE, "/api/v1/users/me", Some(&user.token), Some(json!({ "password": user.password }))).await;
    assert_eq!(res.status, StatusCode::NO_CONTENT, "{}", res.text);
    assert_eq!(app.get("/api/v1/auth/me", Some(&user.token)).await.status, StatusCode::UNAUTHORIZED);
    assert_eq!(app.get("/api/v1/public/users/gina", None).await.status, StatusCode::NOT_FOUND);
    // Username can be registered again.
    app.register("gina").await;
}

#[sqlx::test(migrator = "homepaginator_api::MIGRATOR")]
async fn profile_update_and_reserved_usernames(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let user = app.register("hank").await;
    let res = app.req(Method::PATCH, "/api/v1/users/me", Some(&user.token), Some(json!({ "username": "api" }))).await;
    assert_eq!(res.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(res.body["error"]["details"][0]["code"], "username_reserved");
    let res = app
        .req(Method::PATCH, "/api/v1/users/me", Some(&user.token), Some(json!({ "username": "Hank-2", "display_name": "  Hank   H " })))
        .await;
    assert_eq!(res.status, StatusCode::OK, "{}", res.text);
    assert_eq!(res.body["username"], "hank-2");
    assert_eq!(res.body["display_name"], "Hank H");
}

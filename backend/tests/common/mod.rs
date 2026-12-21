//! Integration-test harness: real router, real Postgres (one migrated database per test via
//! `#[sqlx::test(migrator = "homepaginator_api::MIGRATOR")]`), real auth flow.
#![allow(dead_code)]

use axum::{
    Router,
    body::{Body, to_bytes},
    http::{HeaderMap, Method, Request, StatusCode, header},
};
use homepaginator_api::{app::build_router, config::Config, state::AppState};
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt;

pub struct TestApp {
    pub router: Router,
    pub state: AppState,
    _dir: tempfile::TempDir,
}

pub struct Res {
    pub status: StatusCode,
    pub headers: HeaderMap,
    pub body: Value,
    pub text: String,
}

impl Res {
    pub fn code(&self) -> &str {
        self.body["error"]["code"].as_str().unwrap_or_default()
    }
}

pub struct TestUser {
    pub token: String,
    pub id: String,
    pub username: String,
    pub email: String,
    pub password: String,
}

impl TestApp {
    pub async fn new(pool: PgPool) -> Self {
        let dir = tempfile::tempdir().expect("tempdir");
        let config = Config::for_tests(String::new(), dir.path().to_string_lossy().into_owned());
        let state = AppState::with_pool(config, pool).expect("state");
        Self { router: build_router(state.clone()), state, _dir: dir }
    }

    pub async fn send(&self, req: Request<Body>) -> Res {
        let res = self.router.clone().oneshot(req).await.expect("response");
        let status = res.status();
        let headers = res.headers().clone();
        let bytes = to_bytes(res.into_body(), 64 * 1024 * 1024).await.expect("body");
        let text = String::from_utf8_lossy(&bytes).into_owned();
        let body = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
        Res { status, headers, body, text }
    }

    pub async fn req(&self, method: Method, path: &str, token: Option<&str>, body: Option<Value>) -> Res {
        self.req_with(method, path, token, body, &[]).await
    }

    pub async fn req_with(
        &self,
        method: Method,
        path: &str,
        token: Option<&str>,
        body: Option<Value>,
        extra: &[(&str, &str)],
    ) -> Res {
        let mut b = Request::builder().method(method).uri(path);
        if !extra.iter().any(|(k, _)| k.eq_ignore_ascii_case("host")) {
            b = b.header(header::HOST, "127.0.0.1:8080");
        }
        if let Some(t) = token {
            b = b.header(header::AUTHORIZATION, format!("Bearer {t}"));
        }
        for (k, v) in extra {
            b = b.header(*k, *v);
        }
        let req = match body {
            Some(v) => b.header(header::CONTENT_TYPE, "application/json").body(Body::from(v.to_string())),
            None => b.body(Body::empty()),
        }
        .expect("request");
        self.send(req).await
    }

    pub async fn get(&self, path: &str, token: Option<&str>) -> Res {
        self.req(Method::GET, path, token, None).await
    }

    pub async fn post(&self, path: &str, token: Option<&str>, body: Value) -> Res {
        self.req(Method::POST, path, token, Some(body)).await
    }

    pub async fn register(&self, username: &str) -> TestUser {
        let email = format!("{username}@example.test");
        let password = format!("correct horse {username}");
        let res = self
            .post(
                "/api/v1/auth/register",
                None,
                json!({ "email": email, "password": password, "username": username, "display_name": username }),
            )
            .await;
        assert_eq!(res.status, StatusCode::CREATED, "register: {}", res.text);
        TestUser {
            token: res.body["token"].as_str().expect("token").to_owned(),
            id: res.body["user"]["id"].as_str().expect("id").to_owned(),
            username: username.to_owned(),
            email,
            password,
        }
    }

    /// Creates a homepage (starter layout) and returns its id.
    pub async fn create_homepage(&self, user: &TestUser, name: &str) -> String {
        let res = self.post("/api/v1/homepages", Some(&user.token), json!({ "name": name })).await;
        assert_eq!(res.status, StatusCode::CREATED, "create: {}", res.text);
        res.body["id"].as_str().expect("id").to_owned()
    }

    pub async fn config(&self, user: &TestUser, id: &str) -> (Value, i64) {
        let res = self.get(&format!("/api/v1/homepages/{id}/configuration"), Some(&user.token)).await;
        assert_eq!(res.status, StatusCode::OK, "{}", res.text);
        (res.body["configuration"].clone(), res.body["draft_revision"].as_i64().expect("rev"))
    }

    pub async fn save(&self, user: &TestUser, id: &str, cfg: &Value, revision: i64) -> Res {
        let etag = format!("\"{revision}\"");
        self.req_with(
            Method::PUT,
            &format!("/api/v1/homepages/{id}/configuration"),
            Some(&user.token),
            Some(cfg.clone()),
            &[("if-match", &etag)],
        )
        .await
    }

    pub async fn publish(&self, user: &TestUser, id: &str) -> Res {
        self.req(Method::POST, &format!("/api/v1/homepages/{id}/publish"), Some(&user.token), None).await
    }
}

pub fn fixture(path: &str) -> Value {
    let full = format!("{}/../shared/schemas/fixtures/{path}", env!("CARGO_MANIFEST_DIR"));
    serde_json::from_str(&std::fs::read_to_string(&full).unwrap_or_else(|_| panic!("read {full}"))).expect("json")
}

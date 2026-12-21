//! Migration round trip, reversibility, constraints and grants.

use homepaginator_api::MIGRATOR;
use sqlx::{PgPool, Row};

async fn app_objects(pool: &PgPool) -> i64 {
    sqlx::query_scalar(
        "SELECT (SELECT count(*) FROM pg_tables WHERE schemaname = 'public' AND tablename <> '_sqlx_migrations')
              + (SELECT count(*) FROM pg_proc p JOIN pg_namespace n ON n.oid = p.pronamespace WHERE n.nspname = 'public')
              + (SELECT count(*) FROM pg_trigger WHERE NOT tgisinternal)",
    )
    .fetch_one(pool)
    .await
    .unwrap()
}

#[sqlx::test(migrations = false)]
async fn full_round_trip(pool: PgPool) {
    MIGRATOR.run(&pool).await.unwrap();
    assert!(app_objects(&pool).await > 0);
    MIGRATOR.undo(&pool, 0).await.unwrap();
    assert_eq!(app_objects(&pool).await, 0, "down files must remove everything");
    MIGRATOR.run(&pool).await.unwrap();
    let applied: i64 = sqlx::query_scalar("SELECT count(*) FROM _sqlx_migrations WHERE success").fetch_one(&pool).await.unwrap();
    assert_eq!(applied as usize, MIGRATOR.iter().filter(|m| m.migration_type.is_up_migration()).count());
}

#[test]
fn every_up_has_a_down() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("migrations");
    let mut ups = 0;
    for entry in std::fs::read_dir(&dir).unwrap() {
        let name = entry.unwrap().file_name().to_string_lossy().into_owned();
        if let Some(stem) = name.strip_suffix(".up.sql") {
            ups += 1;
            let down = dir.join(format!("{stem}.down.sql"));
            let content = std::fs::read_to_string(&down).unwrap_or_else(|_| panic!("missing {stem}.down.sql"));
            assert!(content.lines().any(|l| !l.trim().is_empty() && !l.trim().starts_with("--")), "{stem}.down.sql is empty");
        }
    }
    assert!(ups >= 6);
}

#[sqlx::test(migrator = "homepaginator_api::MIGRATOR")]
async fn constraints_are_enforced(pool: PgPool) {
    let insert_user = |u: &'static str, e: &'static str| {
        let pool = pool.clone();
        async move {
            sqlx::query("INSERT INTO users (email, password_hash, username, display_name) VALUES ($1, '$argon2id$x', $2, 'X')")
                .bind(e)
                .bind(u)
                .execute(&pool)
                .await
        }
    };
    insert_user("alice", "a@example.test").await.unwrap();
    let constraint = |r: Result<sqlx::postgres::PgQueryResult, sqlx::Error>| match r {
        Err(sqlx::Error::Database(d)) => d.constraint().map(str::to_owned),
        other => panic!("expected constraint violation, got {other:?}"),
    };
    assert_eq!(constraint(insert_user("alice", "b@example.test").await).as_deref(), Some("uq_users_username"));
    assert_eq!(constraint(insert_user("Bob", "c@example.test").await).as_deref(), Some("ck_users_username_format"), "uppercase usernames are rejected");
    assert_eq!(constraint(insert_user("bob", "A@example.test").await).as_deref(), Some("ck_users_email_lowercase"));
    assert_eq!(constraint(insert_user("bob", "a@example.test").await).as_deref(), Some("uq_users_email"));

    let uid: uuid::Uuid = sqlx::query("SELECT id FROM users WHERE username = 'alice'").fetch_one(&pool).await.unwrap().get(0);
    let cfg = serde_json::json!({ "schema_version": 1 });
    let insert_home = |default: bool, sv: i32| {
        let (pool, cfg) = (pool.clone(), cfg.clone());
        async move {
            sqlx::query("INSERT INTO homepages (user_id, name, draft_configuration, schema_version, is_default) VALUES ($1, 'H', $2, $3, $4)")
                .bind(uid)
                .bind(cfg)
                .bind(sv)
                .bind(default)
                .execute(&pool)
                .await
        }
    };
    insert_home(true, 1).await.unwrap();
    assert_eq!(constraint(insert_home(true, 1).await).as_deref(), Some("uq_homepages_user_default"));
    assert_eq!(constraint(insert_home(false, 2).await).as_deref(), Some("ck_homepages_schema_version_matches"));
    let r = sqlx::query("UPDATE homepages SET status = 'published' WHERE user_id = $1").bind(uid).execute(&pool).await;
    assert_eq!(constraint(r).as_deref(), Some("ck_homepages_published_requires_snapshot"));
}

#[sqlx::test(migrator = "homepaginator_api::MIGRATOR")]
async fn app_role_cannot_update_versions_or_change_schema(pool: PgPool) {
    let mut conn = pool.acquire().await.unwrap();
    sqlx::query("SET ROLE homepaginator_app").execute(&mut *conn).await.unwrap();
    let update = sqlx::query("UPDATE homepage_versions SET version_number = 2").execute(&mut *conn).await;
    assert!(update.is_err(), "UPDATE on homepage_versions must be denied");
    let ddl = sqlx::query("CREATE TABLE evil (id int)").execute(&mut *conn).await;
    assert!(ddl.is_err(), "app role must not have DDL privileges");
    let select = sqlx::query("SELECT count(*) FROM homepages").execute(&mut *conn).await;
    assert!(select.is_ok());
    let ready = sqlx::query("SELECT count(*) FROM _sqlx_migrations").execute(&mut *conn).await;
    assert!(ready.is_ok(), "readiness check needs SELECT on _sqlx_migrations");
}

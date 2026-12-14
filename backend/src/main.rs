use std::process::ExitCode;

use homepaginator_api::{MIGRATOR, app, config::Config, state::AppState};
use sqlx::postgres::PgPoolOptions;
use tracing_subscriber::{EnvFilter, layer::SubscriberExt, util::SubscriberInitExt};

#[tokio::main]
async fn main() -> ExitCode {
    load_dev_env();
    init_tracing();
    let command = std::env::args().nth(1).unwrap_or_else(|| "serve".to_owned());
    let result = match command.as_str() {
        "serve" => serve().await,
        "migrate" => migrate().await,
        "healthcheck" => healthcheck().await,
        other => Err(anyhow::anyhow!("unknown command `{other}` (expected `serve`, `migrate` or `healthcheck`)")),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            tracing::error!(error = ?err, "fatal");
            ExitCode::FAILURE
        }
    }
}

/// In debug builds, load the repository-root `.env` for local development.
fn load_dev_env() {
    if cfg!(debug_assertions) {
        let root_env = concat!(env!("CARGO_MANIFEST_DIR"), "/../.env");
        let _ = dotenvy::from_path(root_env);
    }
}

fn init_tracing() {
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));
    let json = std::env::var("LOG_FORMAT").is_ok_and(|v| v == "json");
    let registry = tracing_subscriber::registry().with(filter);
    if json {
        registry.with(tracing_subscriber::fmt::layer().json()).init();
    } else {
        registry.with(tracing_subscriber::fmt::layer()).init();
    }
}

/// Applies pending migrations with the owner role, then exits. Run as a separate deploy step.
async fn migrate() -> anyhow::Result<()> {
    let url = std::env::var("DATABASE_URL").map_err(|_| anyhow::anyhow!("DATABASE_URL is required"))?;
    let pool = PgPoolOptions::new().max_connections(1).connect(&url).await?;
    MIGRATOR.run(&pool).await?;
    tracing::info!(migrations = MIGRATOR.iter().filter(|m| m.migration_type.is_up_migration()).count(), "migrations applied");
    Ok(())
}

/// Container health probe (the runtime image has no curl): GET /health/ready on the local port.
async fn healthcheck() -> anyhow::Result<()> {
    let addr = std::env::var("BIND_ADDRESS").unwrap_or_else(|_| "127.0.0.1:8080".into());
    let port = addr.rsplit(':').next().unwrap_or("8080");
    let res = reqwest::Client::new()
        .get(format!("http://127.0.0.1:{port}/health/ready"))
        .timeout(std::time::Duration::from_secs(3))
        .send()
        .await?;
    if res.status().is_success() { Ok(()) } else { Err(anyhow::anyhow!("not ready: {}", res.status())) }
}

async fn serve() -> anyhow::Result<()> {
    let config = Config::from_env()?;
    let state = AppState::build(config).await?;
    let addr = state.config.bind_address;
    let listener = tokio::net::TcpListener::bind(addr).await?;
    tracing::info!(%addr, "homepaginator-api listening");
    let router = app::build_router(state.clone());
    let sweeper = tokio::spawn(homepaginator_api::services::maintenance::run(state));
    axum::serve(listener, router.into_make_service_with_connect_info::<std::net::SocketAddr>())
        .with_graceful_shutdown(shutdown_signal())
        .await?;
    sweeper.abort();
    Ok(())
}

async fn shutdown_signal() {
    let ctrl_c = async {
        let _ = tokio::signal::ctrl_c().await;
    };
    #[cfg(unix)]
    let terminate = async {
        match tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()) {
            Ok(mut sig) => {
                sig.recv().await;
            }
            Err(_) => std::future::pending::<()>().await,
        }
    };
    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();
    tokio::select! { _ = ctrl_c => {}, _ = terminate => {} }
    tracing::info!("shutdown signal received");
}

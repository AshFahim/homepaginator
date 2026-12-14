//! Typed configuration, read from the environment once at startup.

use std::{net::SocketAddr, time::Duration};

use anyhow::{Context, bail};
use url::Url;

#[derive(Debug, Clone)]
pub enum StorageConfig {
    Local { path: String },
    S3 { endpoint: Option<String>, bucket: String, region: String, access_key_id: String, secret_access_key: String },
}

#[derive(Debug, Clone)]
pub struct Config {
    pub bind_address: SocketAddr,
    pub database_url: String,
    pub db_max_connections: u32,
    /// Origin of the SvelteKit app (used for sandbox `frame-ancestors`).
    pub app_origin: String,
    /// Isolated origin serving custom HTML documents (separate site).
    pub sandbox_origin: String,
    /// Origin serving uploaded assets.
    pub asset_origin: String,
    pub sandbox_token_secret: Vec<u8>,
    pub storage: StorageConfig,
    pub weather_api_base_url: String,
    pub public_cache_ttl: Duration,
    /// Header holding the client IP when behind a trusted proxy (e.g. `x-forwarded-for`).
    pub trusted_proxy_header: Option<String>,
    pub session_idle_timeout: Duration,
    pub session_absolute_lifetime: Duration,
    /// Login/registration attempts per minute per IP (burst = half).
    pub auth_rate_per_minute: u32,
}

fn var(key: &str) -> anyhow::Result<String> {
    std::env::var(key).with_context(|| format!("environment variable {key} is required"))
}

fn opt(key: &str) -> Option<String> {
    std::env::var(key).ok().filter(|v| !v.trim().is_empty())
}

fn origin(key: &str) -> anyhow::Result<String> {
    let raw = var(key)?;
    let url = Url::parse(&raw).with_context(|| format!("{key} must be a URL"))?;
    if !matches!(url.scheme(), "http" | "https") || url.host_str().is_none() {
        bail!("{key} must be an http(s) origin");
    }
    Ok(url.origin().ascii_serialization())
}

impl Config {
    pub fn from_env() -> anyhow::Result<Self> {
        let storage = match opt("STORAGE_BACKEND").as_deref().unwrap_or("local") {
            "local" => StorageConfig::Local { path: opt("STORAGE_LOCAL_PATH").unwrap_or_else(|| "./data/assets".into()) },
            "s3" => StorageConfig::S3 {
                endpoint: opt("S3_ENDPOINT"),
                bucket: var("S3_BUCKET")?,
                region: opt("S3_REGION").unwrap_or_else(|| "auto".into()),
                access_key_id: var("S3_ACCESS_KEY_ID")?,
                secret_access_key: var("S3_SECRET_ACCESS_KEY")?,
            },
            other => bail!("STORAGE_BACKEND must be `local` or `s3`, got `{other}`"),
        };
        let secret = var("SANDBOX_TOKEN_SECRET")?;
        if secret.len() < 32 {
            bail!("SANDBOX_TOKEN_SECRET must be at least 32 bytes");
        }
        let app_origin = origin("APP_ORIGIN")?;
        let sandbox_origin = origin("SANDBOX_ORIGIN")?;
        if sandbox_origin == app_origin {
            bail!("SANDBOX_ORIGIN must differ from APP_ORIGIN");
        }
        let config = Self {
            bind_address: opt("BIND_ADDRESS").unwrap_or_else(|| "127.0.0.1:8080".into()).parse().context("BIND_ADDRESS")?,
            database_url: var("DATABASE_URL")?,
            db_max_connections: opt("DB_MAX_CONNECTIONS").map(|v| v.parse()).transpose().context("DB_MAX_CONNECTIONS")?.unwrap_or(10),
            app_origin,
            sandbox_origin,
            asset_origin: origin("ASSET_ORIGIN")?,
            sandbox_token_secret: secret.into_bytes(),
            storage,
            weather_api_base_url: opt("WEATHER_API_BASE_URL").unwrap_or_else(|| "https://api.open-meteo.com".into()),
            public_cache_ttl: Duration::from_secs(
                opt("PUBLIC_CACHE_TTL_SECS").map(|v| v.parse()).transpose().context("PUBLIC_CACHE_TTL_SECS")?.unwrap_or(30),
            ),
            trusted_proxy_header: opt("TRUSTED_PROXY_HEADER").map(|h| h.to_ascii_lowercase()),
            session_idle_timeout: Duration::from_secs(24 * 3600),
            session_absolute_lifetime: Duration::from_secs(30 * 24 * 3600),
            auth_rate_per_minute: opt("AUTH_RATE_LIMIT_PER_MINUTE")
                .map(|v| v.parse())
                .transpose()
                .context("AUTH_RATE_LIMIT_PER_MINUTE")?
                .unwrap_or(20),
        };
        if !(1..=10_000).contains(&config.auth_rate_per_minute) {
            bail!("AUTH_RATE_LIMIT_PER_MINUTE must be between 1 and 10000");
        }
        if !(1..=200).contains(&config.db_max_connections) {
            bail!("DB_MAX_CONNECTIONS must be between 1 and 200");
        }
        Ok(config)
    }

    /// Minimal configuration for tests.
    pub fn for_tests(database_url: String, storage_path: String) -> Self {
        Self {
            bind_address: "127.0.0.1:0".parse().unwrap_or_else(|_| SocketAddr::from(([127, 0, 0, 1], 0))),
            database_url,
            db_max_connections: 5,
            app_origin: "http://localhost:5173".into(),
            sandbox_origin: "http://127.0.0.1:8080".into(),
            asset_origin: "http://127.0.0.1:8080".into(),
            sandbox_token_secret: b"test-sandbox-secret-that-is-at-least-32-bytes".to_vec(),
            storage: StorageConfig::Local { path: storage_path },
            weather_api_base_url: "http://127.0.0.1:9".into(),
            public_cache_ttl: Duration::from_secs(30),
            trusted_proxy_header: None,
            session_idle_timeout: Duration::from_secs(24 * 3600),
            session_absolute_lifetime: Duration::from_secs(30 * 24 * 3600),
            auth_rate_per_minute: 20,
        }
    }
}

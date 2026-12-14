use std::{str::FromStr, sync::Arc, time::Duration};

use object_store::{ObjectStore, aws::AmazonS3Builder, local::LocalFileSystem};
use sqlx::{PgPool, postgres::{PgConnectOptions, PgPoolOptions}};

use crate::{
    config::{Config, StorageConfig},
    middleware::rate_limit::RateLimits,
    services::{public::PublicHomepageCache, weather::WeatherCache},
};

#[derive(Clone)]
pub struct AppState {
    pub db: PgPool,
    pub config: Arc<Config>,
    pub public_cache: Arc<PublicHomepageCache>,
    pub weather_cache: Arc<WeatherCache>,
    pub storage: Arc<dyn ObjectStore>,
    /// Client for allowlisted provider APIs (weather).
    pub http: reqwest::Client,
    /// SSRF-safe client for user-influenced URLs (favicons).
    pub safe_http: reqwest::Client,
    pub rate_limits: Arc<RateLimits>,
}

impl AppState {
    pub async fn build(config: Config) -> anyhow::Result<Self> {
        // Session settings are sent as startup parameters on every new connection.
        let options = PgConnectOptions::from_str(&config.database_url)?
            .options([("statement_timeout", "5s"), ("idle_in_transaction_session_timeout", "15s")]);
        let db = PgPoolOptions::new()
            .max_connections(config.db_max_connections)
            .acquire_timeout(Duration::from_secs(5))
            .connect_lazy_with(options);
        Self::with_pool(config, db)
    }

    pub fn with_pool(config: Config, db: PgPool) -> anyhow::Result<Self> {
        let storage: Arc<dyn ObjectStore> = match &config.storage {
            StorageConfig::Local { path } => {
                std::fs::create_dir_all(path)?;
                Arc::new(LocalFileSystem::new_with_prefix(path)?)
            }
            StorageConfig::S3 { endpoint, bucket, region, access_key_id, secret_access_key } => {
                let mut builder = AmazonS3Builder::new()
                    .with_bucket_name(bucket)
                    .with_region(region)
                    .with_access_key_id(access_key_id)
                    .with_secret_access_key(secret_access_key);
                if let Some(endpoint) = endpoint {
                    builder = builder.with_endpoint(endpoint);
                }
                Arc::new(builder.build()?)
            }
        };
        Ok(Self {
            public_cache: Arc::new(PublicHomepageCache::new(config.public_cache_ttl)),
            weather_cache: Arc::new(WeatherCache::new()),
            http: reqwest::Client::builder()
                .connect_timeout(Duration::from_secs(2))
                .timeout(Duration::from_secs(4))
                .user_agent("Homepaginator/1.0")
                .build()?,
            safe_http: crate::utils::safe_fetch::client()?,
            rate_limits: Arc::new(RateLimits::new(config.auth_rate_per_minute)),
            storage,
            db,
            config: Arc::new(config),
        })
    }
}

//! Weather via Open-Meteo (no API key). Server-side proxy with a 15-minute cache per
//! rounded location; failures surface as 502 so widgets can fall back gracefully.

use std::{sync::Arc, time::Duration};

use moka::future::Cache;
use serde::{Deserialize, Serialize};

use crate::{
    errors::{AppError, AppResult},
    state::AppState,
};

#[derive(Debug, Clone, Serialize)]
pub struct DailyForecast {
    pub date: String,
    pub weather_code: i32,
    pub temperature_max: f64,
    pub temperature_min: f64,
}

#[derive(Debug, Clone, Serialize)]
pub struct Weather {
    pub temperature: f64,
    pub weather_code: i32,
    pub is_day: bool,
    pub units: &'static str,
    pub daily: Vec<DailyForecast>,
    pub fetched_at: chrono::DateTime<chrono::Utc>,
}

pub struct WeatherCache {
    cache: Cache<String, Arc<Weather>>,
}

impl WeatherCache {
    pub fn new() -> Self {
        Self { cache: Cache::builder().max_capacity(20_000).time_to_live(Duration::from_secs(15 * 60)).build() }
    }
}

impl Default for WeatherCache {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Deserialize)]
struct OmCurrent {
    temperature_2m: f64,
    weather_code: i32,
    is_day: i32,
}

#[derive(Deserialize)]
struct OmDaily {
    time: Vec<String>,
    weather_code: Vec<i32>,
    temperature_2m_max: Vec<f64>,
    temperature_2m_min: Vec<f64>,
}

#[derive(Deserialize)]
struct OmResponse {
    current: OmCurrent,
    daily: OmDaily,
}

pub async fn current(state: &AppState, latitude: f64, longitude: f64, units: Option<&str>) -> AppResult<Arc<Weather>> {
    if !(-90.0..=90.0).contains(&latitude) || !(-180.0..=180.0).contains(&longitude) {
        return Err(AppError::validation("/latitude", "out_of_range", "Invalid coordinates."));
    }
    let imperial = matches!(units, Some("imperial"));
    // Round to ~1 km so nearby visitors share cache entries (and exact locations aren't sent).
    let (lat, lon) = ((latitude * 100.0).round() / 100.0, (longitude * 100.0).round() / 100.0);
    let key = format!("{lat:.2},{lon:.2},{imperial}");
    let http = state.http.clone();
    let base = state.config.weather_api_base_url.clone();
    state
        .weather_cache
        .cache
        .try_get_with(key, async move {
            let mut url = url::Url::parse(&format!("{base}/v1/forecast")).map_err(|e| anyhow::anyhow!(e))?;
            url.query_pairs_mut()
                .append_pair("latitude", &lat.to_string())
                .append_pair("longitude", &lon.to_string())
                .append_pair("current", "temperature_2m,weather_code,is_day")
                .append_pair("daily", "weather_code,temperature_2m_max,temperature_2m_min")
                .append_pair("forecast_days", "4")
                .append_pair("timezone", "auto")
                .append_pair("temperature_unit", if imperial { "fahrenheit" } else { "celsius" });
            let resp: OmResponse = http.get(url).send().await?.error_for_status()?.json().await?;
            let d = resp.daily;
            let daily = (0..d.time.len().min(4))
                .filter_map(|i| {
                    Some(DailyForecast {
                        date: d.time.get(i)?.clone(),
                        weather_code: *d.weather_code.get(i)?,
                        temperature_max: *d.temperature_2m_max.get(i)?,
                        temperature_min: *d.temperature_2m_min.get(i)?,
                    })
                })
                .collect();
            Ok::<_, anyhow::Error>(Arc::new(Weather {
                temperature: resp.current.temperature_2m,
                weather_code: resp.current.weather_code,
                is_day: resp.current.is_day == 1,
                units: if imperial { "imperial" } else { "metric" },
                daily,
                fetched_at: chrono::Utc::now(),
            }))
        })
        .await
        .map_err(|e| {
            tracing::warn!(error = %e, "weather provider failed");
            AppError::UpstreamUnavailable
        })
}

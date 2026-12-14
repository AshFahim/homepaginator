//! Homepaginator API — modular monolith.
//!
//! Layering: `routes → handlers → services → repositories`.

pub mod app;
pub mod auth;
pub mod config;
pub mod errors;
pub mod handlers;
pub mod middleware;
pub mod models;
pub mod openapi;
pub mod repositories;
pub mod routes;
pub mod schemas;
pub mod services;
pub mod state;
pub mod utils;

/// The single migration set (`backend/migrations`). Applied only by the `migrate`
/// subcommand and by tests, never at server startup.
pub static MIGRATOR: sqlx::migrate::Migrator = sqlx::migrate!("./migrations");

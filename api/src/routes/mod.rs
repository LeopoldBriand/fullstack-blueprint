mod auth;
use axum::Json;
use rovo::{
    aide::{openapi::OpenApi, redoc::Redoc}, axum::{ApiRouter, IntoApiResponse}, routing::get, rovo,
};
use sqlx::{PgPool, Pool, Postgres};

use crate::config::Config;

#[derive(Clone)]
pub struct AppState {
    pub pool: PgPool,
    pub config: Config,
}

pub fn init_routes(pool: Pool<Postgres>, config: Config) -> axum::Router {
    let mut api = OpenApi::default();
    api.info.title = "API".to_string();
    api.info.title = "Blueprint rust API".to_string();
    let app_state = AppState {
        pool,
        config
    };
    return ApiRouter::new()
        .route("/health", get(health_check))
        .nest("/auth", auth::router(app_state.clone()))
        .route("/redoc", Redoc::new("/api.json").axum_route())
        .finish_api(&mut api)
        .route("/api.json", axum::routing::get(move || async move {Json(api)}));
}

/// Health check endpoint
///
/// # Metadata
/// @tag health
/// 
/// # Responses
/// 200: String - Service is healthy
#[rovo]
async fn health_check() -> impl IntoApiResponse {
    "OK"
}
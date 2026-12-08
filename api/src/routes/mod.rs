mod auth;
use axum::{
    routing::get,
    Router,
};
use sqlx::{PgPool, Pool, Postgres};

use crate::config::Config;

#[derive(Clone)]
pub struct AppState {
    pub pool: PgPool,
    pub config: Config,
}

pub fn init_routes(pool: Pool<Postgres>, config: Config) -> Router {
    let app_state = AppState {
        pool,
        config
    };
    return Router::new()
        .route("/health", get(health_check))
        .nest("/auth", auth::router(app_state.clone()));
}


async fn health_check() -> &'static str {
    "OK"
}
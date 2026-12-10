mod config;
mod db;
mod err;
mod routes;
mod middlewares;
mod models;
mod services;

use std::{net::SocketAddr};

use crate::{err::{ApiError, ApiResult}, routes::init_routes};

#[tokio::main]
async fn main() -> ApiResult<()> {
    dotenvy::dotenv().ok();
    let config = config::Config::from_env()?;

    let pool = db::create_pool(&config.database_url).await?;

    println!("Connected to PostgreSQL");
    let routes = init_routes(pool, config.clone());

    let address = SocketAddr::from((
        config
            .host
            .parse::<std::net::IpAddr>()
            .map_err(|_| ApiError::Internal("Invalid host address".to_string()))?,
        config.port,
    ));

    let listener = tokio::net::TcpListener::bind(address).await?;

    println!("Server listening on {}", address);

    axum::serve(listener, routes).await?;

    Ok(())
}

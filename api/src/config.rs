use std::env;

use crate::err::{ApiError, ApiResult};

#[derive(Clone)]
pub struct Config {
    pub database_url: String,
    pub host: String,
    pub port: u16,
    pub secure: bool,
}

impl Config {
    pub fn from_env() -> ApiResult<Self> {
        let secure = env::var("APP_ENV")
            .map(|env| env == "production")
            .unwrap_or(false);
        let database_url = env::var("DATABASE_URL")?;
        let host = env::var("HOST")
            .unwrap_or_else(|_| "127.0.0.1".to_string());
        let port = env::var("PORT")
            .unwrap_or_else(|_| "3000".to_string())
            .parse()
            .map_err(|e| ApiError::Internal(format!("Invalid PORT: {e}")))?;
        Ok(Self {
            secure,
            database_url,
            host,
            port,
        })
    }
}
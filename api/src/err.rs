use std::env::VarError;

use thiserror::Error;

#[derive(Error, Debug)]
pub enum ApiError {
    // 500 Internal Server Error
    #[error("database error")]
    Database(#[from] sqlx::Error),

    #[error("internal server error")]
    Internal(String),

    #[error("internal server io error")]
    IO(#[from] std::io::Error),
    
    #[error("invalid .env file")]
    Env(#[from] VarError)
}

pub type ApiResult<T> = Result<T, ApiError>;


use data_model_check::CheckSchema;
use rovo::schemars::JsonSchema;
use serde::Serialize;
use sqlx::{prelude::FromRow, types::{Uuid, chrono::{DateTime, Utc}}};

#[derive(Debug, FromRow, Serialize, CheckSchema)]
#[table("users")]
pub struct User {
    pub id: Uuid,
    pub username: String,
    pub email: String,
    pub password_hash: String,
    pub created_at: DateTime<Utc>,
}

// Returned user (without password)
#[derive(Debug, FromRow, Serialize, JsonSchema)]
pub struct PublicUser {
    pub id: Uuid,
    pub username: String,
    pub email: String,
    #[schemars(with = "String")]
    pub created_at: DateTime<Utc>,
} 
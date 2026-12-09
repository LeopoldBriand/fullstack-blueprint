use data_model_check::CheckSchema;
use serde::Serialize;
use sqlx::{prelude::FromRow, types::{Uuid, chrono::{DateTime, Utc}}};

#[derive(Debug, FromRow, Serialize, CheckSchema)]
#[table("sessions")]
pub struct Session {
    pub id: Uuid,
    pub user_id: Uuid,
    pub token_hash: String,
    pub created_at: DateTime<Utc>,
    pub expires_at: DateTime<Utc>,
    pub revoked_at: Option<DateTime<Utc>>,
}

// Simplified version used in middleware
#[derive(Debug, FromRow, Serialize)]
pub struct AuthSession {
    pub id: Uuid,
    pub user_id: Uuid,
}
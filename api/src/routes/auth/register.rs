use rovo::{extract::{Json, State}, http::StatusCode, rovo, schemars::JsonSchema};
use serde::Deserialize;
use argon2::{
    Algorithm, Argon2, Params, Version, password_hash::{PasswordHasher},
};

use crate::{data_models::user::PublicUser, middlewares::auth::PEPPER, routes::AppState};

#[derive(Deserialize, JsonSchema)]
pub struct RegisterRequest {
    username: String,
    email: String,
    password: String,
}

impl RegisterRequest {
    pub fn validate(&self) -> Result<(), StatusCode> {
        let username = self.username.trim();
        let email = self.email.trim();

        // 3–20 chars, alphanumeric or underscore
        let valid_username = (3..=20).contains(&username.len())
            && username.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');

        // Basic format check, TODO: use regex for better check
        let valid_email = !email.contains(' ')
            && email
                .split_once('@')
                .is_some_and(|(local, domain)| !local.is_empty() && domain.contains('.'));

        // At least 8 characters
        let valid_password = self.password.len() >= 8 && self.password.len() <= 128;

        if valid_username && valid_email && valid_password {
            Ok(())
        } else {
            Err(StatusCode::BAD_REQUEST)
        }
    }
}


/// Register
/// 
/// Register a new user in db
/// 
/// # Responses
/// 200: Json<PublicUser> - Register successful
/// 400: () - Invalid inputs
/// 409: () - Invalid credentials, already exist
/// 500: () - Internal error
///
/// # Metadata
/// @tag auth
#[rovo]
pub async fn handler(
    State(app_state): State<AppState>,
    Json(payload): Json<RegisterRequest>,
) -> Result<(
    StatusCode,
    Json<PublicUser>
), StatusCode> {
    // Validate input
    payload.validate()?;
    let username = payload.username.trim();
    let email = payload.email.trim().to_lowercase();

    // Hash password
    let password_hash = hash_password(payload.password).await?;

    // Insert user
    let user = sqlx::query_as!(
        PublicUser,
        r#"
        INSERT INTO users(username, email, password_hash)
        VALUES ($1, $2, $3)
        RETURNING id, username, email, created_at
        "#,
        username, email, password_hash
    )
    .fetch_one(&app_state.pool)
    .await
    .map_err(|err| {
        if let Some(db_err) = err.as_database_error() {
            if db_err.is_unique_violation() {
                return StatusCode::CONFLICT;
            }
        }
        StatusCode::INTERNAL_SERVER_ERROR
    })?;

    Ok((StatusCode::OK, Json(user)))
}

pub async fn hash_password(password: String) -> Result<String, StatusCode> {
    let pepper = PEPPER.get_or_init(|| {
        std::env::var("PASSWORD_PEPPER")
            .ok()
            .filter(|s| !s.is_empty())
            .map(|s| s.into_bytes())
    });

    let argon_instance = match pepper {
        Some(secret) => Argon2::new_with_secret(
            secret.as_slice(),
            Algorithm::Argon2id,
            Version::V0x13,
            Params::default(),
        )
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR),
        None => Ok(Argon2::default()), // Falls back cleanly if PASSWORD_PEPPER isn't set
    }?;

    tokio::task::spawn_blocking(move || {
        argon_instance
            .hash_password(password.as_bytes())
            .map(|hash| hash.to_string())
            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)
    })
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
}
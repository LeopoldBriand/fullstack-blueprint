use argon2::{Algorithm, Argon2, Params, Version, password_hash::PasswordHasher};
use axum::http::StatusCode;

use crate::{middlewares::auth::PEPPER, models::user::PublicUser, routes::AppState};

pub async fn register(
    app_state: &AppState,
    username: String,
    email: String,
    password: String,
) -> Result<PublicUser, StatusCode> {
    let username = username.trim();
    let email = email.trim().to_lowercase();

    // Hash password
    let password_hash = hash_password(password).await?;

    // Insert user
    let user = sqlx::query_as!(
        PublicUser,
        r#"
        INSERT INTO users(username, email, password_hash)
        VALUES ($1, $2, $3)
        RETURNING id, username, email, created_at
        "#,
        username,
        email,
        password_hash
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

    Ok(user)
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

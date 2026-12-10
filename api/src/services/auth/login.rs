use argon2::{Algorithm, Argon2, Params, PasswordHash, PasswordVerifier, Version};
use axum::http::StatusCode;

use crate::{
    middlewares::auth::{PEPPER, generate_token, hash_token},
    models::user::User,
    routes::AppState,
};

pub async fn login(
    app_state: &AppState,
    email: &str,
    password: &str,
) -> Result<String, StatusCode> {
    // Find user
    let user = sqlx::query_as!(
        User,
        r#"SELECT *
        FROM users
        WHERE email = $1"#,
        email
    )
    .fetch_optional(&app_state.pool)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
    .ok_or(StatusCode::UNAUTHORIZED)?;

    verify_password(password.to_string(), user.password_hash).await?;

    // Generate token
    let token = generate_token();
    let token_hash = hash_token(&token);

    // Save session
    sqlx::query!(
        r#"
        INSERT INTO sessions(user_id, token_hash, expires_at, revoked_at)
        VALUES ($1, $2, NOW() + INTERVAL '1 days', NULL)
        "#,
        user.id,
        token_hash
    )
    .execute(&app_state.pool)
    .await
    .map_err(|_| StatusCode::UNAUTHORIZED)?;

    Ok(token)
}

pub async fn verify_password(password: String, password_hash: String) -> Result<bool, StatusCode> {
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
        let parsed_hash =
            PasswordHash::new(&password_hash).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

        Ok(argon_instance
            .verify_password(password.as_bytes(), &parsed_hash)
            .is_ok())
    })
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
}

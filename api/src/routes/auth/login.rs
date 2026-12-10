use argon2::{Algorithm, Argon2, Params, PasswordHash, PasswordVerifier, Version};
use axum::http::{HeaderMap, StatusCode};
use rovo::{axum::IntoApiResponse, extract::{Json, State}, rovo, schemars::JsonSchema};
use serde::Deserialize;

use crate::{data_models::user::User, middlewares::auth::{PEPPER, generate_token, hash_token}, routes::AppState};

#[derive(Deserialize, JsonSchema)]
pub struct LoginRequest {
    email: String,
    password: String,
}

impl LoginRequest {
    pub fn validate(&self) -> Result<(), StatusCode> {
        let email = self.email.trim();

        // Basic format check, TODO: use regex for better check
        let valid_email = !email.contains(' ')
            && email
                .split_once('@')
                .is_some_and(|(local, domain)| !local.is_empty() && domain.contains('.'));

        // At least 8 characters
        let valid_password = self.password.len() >= 8 && self.password.len() <= 128;

        if valid_email && valid_password {
            Ok(())
        } else {
            Err(StatusCode::BAD_REQUEST)
        }
    }
}



/// Log in
/// 
/// Exchanges an email and password against a session cookie
/// 
/// # Responses
/// 204: () - Login successful
/// 401: () - Invalid credentials
/// 500: () - Internal error
///
/// # Metadata
/// @tag auth
#[rovo]
pub async fn handler(
    State(app_state): State<AppState>,
    Json(payload): Json<LoginRequest>,
) -> Result<impl IntoApiResponse, StatusCode> {

    payload.validate()?;

    let user = sqlx::query_as!(
        User,
        r#"SELECT *
        FROM users
        WHERE email = $1"#,
        payload.email
    )
    .fetch_optional(&app_state.pool)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
    .ok_or(StatusCode::UNAUTHORIZED)?;

    match verify_password(payload.password, user.password_hash).await? {
        true => {
            let mut headers = HeaderMap::new();
            let token = generate_token();
            let token_hash = hash_token(&token);
            sqlx::query!(
                r#"
                INSERT INTO sessions(user_id, token_hash, expires_at, revoked_at)
                VALUES ($1, $2, NOW() + INTERVAL '1 days', NULL)
                "#,
                user.id, token_hash
            )
            .execute(&app_state.pool)
            .await
            .map_err(|_| StatusCode::UNAUTHORIZED)?;

            let cookie = format!(
                "session={}; HttpOnly; {}SameSite=Lax; Path=/; Max-Age=86400",
                token,
                if app_state.config.secure { "Secure; " } else { "" },
            );

            headers.insert(
                axum::http::header::SET_COOKIE,
                cookie.parse().map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?,
            );

            Ok((headers, StatusCode::NO_CONTENT))
        },
        false => {
            return Err(StatusCode::UNAUTHORIZED);
        }
    }
    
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
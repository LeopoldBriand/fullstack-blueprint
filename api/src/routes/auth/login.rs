use axum::http::{HeaderMap, StatusCode};
use rovo::{
    axum::IntoApiResponse,
    extract::{Json, State},
    rovo,
    schemars::JsonSchema,
};
use serde::Deserialize;

use crate::{routes::AppState, services};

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

    let token = services::auth::login(&app_state, &payload.email, &payload.password).await?;

    let mut headers = HeaderMap::new();

    let cookie = format!(
        "session={}; HttpOnly; {}SameSite=Lax; Path=/; Max-Age=86400",
        token,
        if app_state.config.secure {
            "Secure; "
        } else {
            ""
        },
    );

    headers.insert(
        axum::http::header::SET_COOKIE,
        cookie
            .parse()
            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?,
    );

    Ok((headers, StatusCode::NO_CONTENT))
}

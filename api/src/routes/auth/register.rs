use rovo::{
    extract::{Json, State},
    http::StatusCode,
    rovo,
    schemars::JsonSchema,
};
use serde::Deserialize;

use crate::{models::user::PublicUser, routes::AppState, services};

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
            && username
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '_');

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
) -> Result<(StatusCode, Json<PublicUser>), StatusCode> {
    // Validate input
    payload.validate()?;

    let user = services::auth::register(
        &app_state,
        payload.username,
        payload.email,
        payload.password,
    )
    .await?;

    Ok((StatusCode::OK, Json(user)))
}

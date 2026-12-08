use std::sync::OnceLock;

use axum::{extract::{Request, State}, http::{HeaderMap, StatusCode, header}, middleware::Next, response::Response};
use sqlx::{types::Uuid};
use base64::{
    engine::general_purpose::URL_SAFE_NO_PAD,
    Engine,
};

use rand::RngExt;
use sha2::{Digest, Sha256};

use crate::{data_models::session::AuthSession, routes::AppState};

pub static PEPPER: OnceLock<Option<Vec<u8>>> = OnceLock::new();


#[derive(Clone)]
pub struct AuthenticatedUser {
    pub id: Uuid,
    pub session_id: Uuid,
}


pub fn generate_token() -> String {
    let mut bytes = [0u8; 32];

    rand::rng().fill(&mut bytes);

    URL_SAFE_NO_PAD.encode(bytes)
}

pub fn hash_token(token: &str) -> String {
    let digest = Sha256::digest(token.as_bytes());

    hex::encode(digest)
}

fn get_session_token(headers: &HeaderMap) -> Option<String> {
    let cookies = headers.get(header::COOKIE)?.to_str().ok()?;

    cookies.split(';').find_map(|cookie| {
        let (name, value) = cookie.trim().split_once('=')?;

        if name == "session" && !value.is_empty() {
            Some(value.to_string())
        } else {
            None
        }
    })
}

pub async fn require_auth(
    State(app_state): State<AppState>,
    mut request: Request,
    next: Next,
) -> Result<Response, StatusCode> {
    let token = get_session_token(request.headers())
        .ok_or(StatusCode::UNAUTHORIZED)?;

    let token_hash = hash_token(&token);

    let session = sqlx::query_as::<_, AuthSession>(
        r#"
        SELECT id, user_id
        FROM sessions
        WHERE token_hash = $1
          AND expires_at > NOW()
          AND revoked_at IS NULL
        "#
    )
    .bind(token_hash)
    .fetch_optional(&app_state.pool)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
    .ok_or(StatusCode::UNAUTHORIZED)?;

    request.extensions_mut().insert(AuthenticatedUser {
        id: session.user_id,
        session_id: session.id,
    });

    Ok(next.run(request).await)
}
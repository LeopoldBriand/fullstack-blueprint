use axum::http::StatusCode;
use uuid::Uuid;

use crate::{models::user::PublicUser, routes::AppState};

pub async fn get_user_by_id(app_state: &AppState, id: Uuid) -> Result<PublicUser, StatusCode> {
    let user = sqlx::query_as!(
        PublicUser,
        r#"
        SELECT id, username, email, created_at
        FROM users
        WHERE id = $1
        "#,
        id
    )
    .fetch_optional(&app_state.pool)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
    .ok_or(StatusCode::UNAUTHORIZED)?;

    Ok(user)
}

use axum::{Extension, Json, extract::State, http::StatusCode};

use crate::{data_models::user::PublicUser, middlewares::auth::AuthenticatedUser, routes::AppState};

#[axum::debug_handler]
pub async fn handler(
    State(app_state): State<AppState>,
    Extension(auth): Extension<AuthenticatedUser>,
) -> Result<Json<PublicUser>, StatusCode> {
    let user = sqlx::query_as!(
        PublicUser,
        r#"
        SELECT id, username, email, created_at
        FROM users
        WHERE id = $1
        "#,
        auth.id
    )
    .fetch_optional(&app_state.pool)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
    .ok_or(StatusCode::UNAUTHORIZED)?;

    Ok(Json(user))
}
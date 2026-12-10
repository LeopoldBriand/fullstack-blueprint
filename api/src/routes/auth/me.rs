use rovo::{extract::{Extension, Json, State}, http::StatusCode, rovo};

use crate::{data_models::user::PublicUser, middlewares::auth::AuthenticatedUser, routes::AppState};


/// Get current user
/// 
/// Return the current user
/// 
/// # Responses
/// 200: Json<PublicUser> - Get user
/// 401: () - Not logged in
/// 500: () - Internal error
///
/// # Metadata
/// @tag auth
#[rovo]
pub async fn handler(
    State(app_state): State<AppState>,
    Extension(auth): Extension<AuthenticatedUser>,
) -> Result<(StatusCode,Json<PublicUser>), StatusCode> {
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

    Ok((StatusCode::OK, Json(user)))
}
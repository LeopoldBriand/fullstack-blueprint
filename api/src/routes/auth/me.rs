use rovo::{
    extract::{Extension, Json, State},
    http::StatusCode,
    rovo,
};

use crate::{
    middlewares::auth::AuthenticatedUser, models::user::PublicUser, routes::AppState, services,
};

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
) -> Result<(StatusCode, Json<PublicUser>), StatusCode> {
    let user = services::auth::get_user_by_id(&app_state, auth.id).await?;

    Ok((StatusCode::OK, Json(user)))
}

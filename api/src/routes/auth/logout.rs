use rovo::{
    extract::{Extension, State},
    http::{HeaderMap, StatusCode},
    rovo,
};

use crate::{middlewares::auth::AuthenticatedUser, routes::AppState, services};

/// Log out
///
/// Remove the session for an authenticated user and drop cokkie
///
/// # Responses
/// 204: () - Logout successful
/// 500: () - Internal error
///
/// # Metadata
/// @tag auth
#[rovo]
pub async fn handler(
    State(app_state): State<AppState>,
    Extension(auth): Extension<AuthenticatedUser>,
) -> Result<(HeaderMap, StatusCode), StatusCode> {
    services::auth::logout(&app_state, &auth).await?;

    //Remove cookies
    let mut headers = HeaderMap::new();
    let cookie = format!(
        "session=; HttpOnly; {}SameSite=Lax; Path=/; Max-Age=86400",
        if app_state.config.secure {
            "Secure; "
        } else {
            ""
        },
    );
    headers.insert(axum::http::header::SET_COOKIE, cookie.parse().unwrap());

    Ok((headers, StatusCode::NO_CONTENT))
}

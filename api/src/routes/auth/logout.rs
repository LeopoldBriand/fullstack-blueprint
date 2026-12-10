use rovo::{extract::{Extension, State}, http::{HeaderMap, StatusCode}, rovo};

use crate::{middlewares::auth::AuthenticatedUser, routes::AppState};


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
    // Remove session
    sqlx::query!(
        r#"UPDATE sessions
        SET revoked_at = NOW()
        WHERE id = $1
        AND user_id = $2
        AND revoked_at IS NULL;"#,
        auth.session_id,
        auth.id,
    )
    .execute(&app_state.pool)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    
    //Remove cookies
    let mut headers = HeaderMap::new();
    let cookie = format!(
        "session=; HttpOnly; {}SameSite=Lax; Path=/; Max-Age=86400",
        if app_state.config.secure { "Secure; " } else { "" },
    );
    headers.insert(
        axum::http::header::SET_COOKIE,
        cookie
            .parse()
            .unwrap(),
    );

    Ok((headers, StatusCode::NO_CONTENT))

}
use axum::http::StatusCode;

use crate::{middlewares::auth::AuthenticatedUser, routes::AppState};

pub async fn logout(app_state: &AppState, auth: &AuthenticatedUser) -> Result<(), StatusCode> {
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
    Ok(())
}

mod register;
mod login;
mod logout;
mod me;

use axum::{
    middleware::from_fn_with_state,
    routing::{get, post},
    Router,
};

use crate::{middlewares::auth::require_auth, routes::AppState};


pub fn router(app_state: AppState) -> Router {
    let protected = Router::new()
        .route("/logout", post(logout::handler))
        .route("/me", get(me::handler))
        .route_layer(
            from_fn_with_state(
                app_state.clone(),
                require_auth,
            ),
        );

    Router::new()
        .route("/register", post(register::handler))
        .route("/login", post(login::handler))
        .merge(protected)
        .with_state(app_state)
}

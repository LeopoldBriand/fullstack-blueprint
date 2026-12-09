mod register;
mod login;
mod logout;
mod me;

use axum::middleware::from_fn_with_state;
use rovo::{
    Router, axum::ApiRouter, routing::{get, post},
};

use crate::{middlewares::auth::require_auth, routes::AppState};


pub fn router(app_state: AppState) -> ApiRouter {
    let protected = Router::new()
        .route("/logout", post(logout::handler))
        .route("/me", get(me::handler))
        .into_inner()
        .route_layer(
            from_fn_with_state(
                app_state.clone(),
                require_auth,
            ),
        );

    Router::new()
        .route("/register", post(register::handler))
        .route("/login", post(login::handler))
        .into_inner()
        .merge(protected)
        .with_state(app_state)
}

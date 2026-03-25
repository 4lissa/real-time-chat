use axum::{middleware, routing::{get, post}, Router};
use std::sync::Arc;

use crate::AppState;
use crate::handlers::auth::{signup, login, logout, refresh};
use crate::middleware::auth::require_auth;

async fn health() -> &'static str {
    "OK"
}

pub fn create_router(state: Arc<AppState>) -> Router {

    let public_routes = Router::new()
        .route("/health", get(health))
        .route("/auth/signup", post(signup))
        .route("/auth/login", post(login))
        .route("/auth/logout", post(logout))
        .route("/auth/refresh", post(refresh));

    let protected_routes = Router::new()
        .route("/health/protected", get(health))
        .route_layer(middleware::from_fn_with_state(
            state.clone(),
            require_auth,
        ));

    Router::new()
        .merge(public_routes)
        .merge(protected_routes)
        .with_state(state)
}
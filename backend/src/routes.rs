use axum::{routing::{get, post}, Router};
use std::sync::Arc;

use crate::AppState;
use crate::handlers::auth::{signup, login, logout, refresh};

async fn health() -> &'static str {
    "OK"
}

pub fn create_router(state: Arc<AppState>) -> Router {
    Router::new()
        .route("/health", get(health))
        .route("/auth/signup", post(signup))
        .route("/auth/login", post(login))
        .route("/auth/logout", post(logout))
        .route("/auth/refresh", post(refresh))
        .with_state(state)
}
use axum::{routing::{get, post}, Router};
use sqlx::PgPool;

use crate::handlers::auth::signup;

async fn health() -> &'static str {
    "OK"
}

pub fn create_router(pool: PgPool) -> Router {
    Router::new()
        .route("/health", get(health))
        .route("/auth/signup", post(signup))
        .with_state(pool)
}
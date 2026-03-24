use axum::{extract::State, http::StatusCode, Json};
use sqlx::PgPool;

use crate::dto::auth::{AuthResponse, SignupRequest};
use crate::errors::AppError;
use crate::services::auth as auth_service;

pub async fn signup(
    State(pool): State<PgPool>,
    Json(req):   Json<SignupRequest>,
) -> Result<(StatusCode, Json<AuthResponse>), AppError> {
    let response = auth_service::signup(&pool, req).await?;
    Ok((StatusCode::CREATED, Json(response)))
}
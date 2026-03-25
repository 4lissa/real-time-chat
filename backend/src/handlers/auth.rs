use axum::{extract::{Extension, State}, http::StatusCode, Json};
use std::sync::Arc;

use crate::AppState;
use crate::dto::auth::{SignupRequest, AuthResponse, LoginRequest, LoginResponse, TokenRequest, RefreshResponse, UserResponse};
use crate::errors::AppError;
use crate::middleware::auth::AuthUser;
use crate::services::auth as auth_service;

pub async fn signup(
    State(state): State<Arc<AppState>>,
    Json(req): Json<SignupRequest>,
) -> Result<(StatusCode, Json<AuthResponse>), AppError> {
    let response = auth_service::signup(&state.pool, req).await?;
    Ok((StatusCode::CREATED, Json(response)))
}

pub async fn login(
    State(state): State<Arc<AppState>>,
    Json(req): Json<LoginRequest>,
) -> Result<(StatusCode, Json<LoginResponse>), AppError> {
    let response = auth_service::login(&state.pool, &state.jwt_secret, req).await?;
    Ok((StatusCode::OK, Json(response)))
}

pub async fn logout(
    State(state): State<Arc<AppState>>,
    Json(req): Json<TokenRequest>,
) -> Result<(StatusCode, Json<AuthResponse>), AppError> {
    let response = auth_service::logout(&state.pool, &req.refresh_token).await?;
    Ok((StatusCode::OK, Json(response)))
}

pub async fn refresh(
    State(state): State<Arc<AppState>>,
    Json(req): Json<TokenRequest>,
) -> Result<(StatusCode, Json<RefreshResponse>), AppError> {
    let response = auth_service::refresh(&state.pool, &state.jwt_secret, &req.refresh_token).await?;
    Ok((StatusCode::OK, Json(response)))
}

pub async fn me(
    State(state):        State<Arc<AppState>>,
    Extension(auth_user): Extension<AuthUser>,
) -> Result<(StatusCode, Json<UserResponse>), AppError> {
    let response = auth_service::me(&state.pool, auth_user.user_id).await?;
    Ok((StatusCode::OK, Json(response)))
}
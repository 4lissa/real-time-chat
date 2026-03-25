use axum::{extract::State, http::StatusCode, Json};
use std::sync::Arc;

use crate::AppState;
use crate::dto::auth::{SignupRequest, AuthResponse, LoginRequest, LoginResponse, TokenRequest, RefreshResponse};
use crate::errors::AppError;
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
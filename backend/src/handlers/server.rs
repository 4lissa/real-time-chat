use axum::{extract::{Extension, State}, http::StatusCode, Json};
use std::sync::Arc;
use validator::Validate;

use crate::AppState;
use crate::dto::server::{CreateServerRequest, ServerResponse};
use crate::errors::AppError;
use crate::middleware::auth::AuthUser;
use crate::services::server as server_service;

pub async fn create_server(
    State(state): State<Arc<AppState>>,
    Extension(auth_user): Extension<AuthUser>,
    Json(dto): Json<CreateServerRequest>,
) -> Result<(StatusCode, Json<ServerResponse>), AppError> {
    dto.validate().map_err(|e| AppError::ValidationError(e.to_string()))?;
    let response = server_service::create_server(&state.pool, dto, auth_user.user_id).await?;
    Ok((StatusCode::CREATED, Json(response)))
}

pub async fn list_servers(
    State(state): State<Arc<AppState>>,
    Extension(auth_user): Extension<AuthUser>,
) -> Result<Json<Vec<ServerResponse>>, AppError> {
    let servers = server_service::list_user_servers(&state.pool, auth_user.user_id).await?;
    Ok(Json(servers))
}
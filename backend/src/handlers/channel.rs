use axum::{extract::{Extension, State, Path}, http::StatusCode, Json};
use std::sync::Arc;
use uuid::Uuid;
use validator::Validate;

use crate::AppState;
use crate::dto::channel::{CreateChannelRequest, UpdateChannelRequest, ChannelResponse};
use crate::errors::AppError;
use crate::middleware::auth::AuthUser;
use crate::services::channel as channel_service;
use crate::ws::WsEvent;

pub async fn create_channel(
    State(state): State<Arc<AppState>>,
    Extension(auth_user): Extension<AuthUser>,
    Path(server_id): Path<Uuid>,
    Json(dto): Json<CreateChannelRequest>,
) -> Result<(StatusCode, Json<ChannelResponse>), AppError> {
    dto.validate().map_err(|e| AppError::ValidationError(e.to_string()))?;
    let response = channel_service::create_channel(&state.pool, server_id, auth_user.user_id, dto).await?;
    state.ws.emit(server_id, WsEvent::ChannelCreated { server_id, channel_id: response.id, name: response.name.clone()});
    Ok((StatusCode::CREATED, Json(response)))
}

pub async fn list_channels(
    State(state): State<Arc<AppState>>,
    Extension(auth_user): Extension<AuthUser>,
    Path(server_id): Path<Uuid>,
) -> Result<Json<Vec<ChannelResponse>>, AppError> {
    let response = channel_service::list_channels(&state.pool, server_id, auth_user.user_id).await?;
    Ok(Json(response))
}

pub async fn get_channel(
    State(state): State<Arc<AppState>>,
    Extension(auth_user): Extension<AuthUser>,
    Path(channel_id): Path<Uuid>,
) -> Result<Json<ChannelResponse>, AppError> {
    let response = channel_service::get_channel(&state.pool, channel_id, auth_user.user_id).await?;
    Ok(Json(response))
}

pub async fn update_channel(
    State(state): State<Arc<AppState>>,
    Extension(auth_user): Extension<AuthUser>,
    Path(channel_id): Path<Uuid>,
    Json(dto): Json<UpdateChannelRequest>,
) -> Result<Json<ChannelResponse>, AppError> {
    dto.validate().map_err(|e| AppError::ValidationError(e.to_string()))?;
    let response = channel_service::update_channel(&state.pool, channel_id, auth_user.user_id, dto).await?;
    state.ws.emit(response.server_id, WsEvent::ChannelUpdated { server_id: response.server_id, channel_id: response.id, name: response.name.clone() });
    Ok(Json(response))
}

pub async fn delete_channel(
    State(state): State<Arc<AppState>>,
    Extension(auth_user): Extension<AuthUser>,
    Path(channel_id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    let (server_id) = channel_service::delete_channel(&state.pool, channel_id, auth_user.user_id).await?;
    state.ws.emit(server_id, WsEvent::ChannelDeleted { server_id, channel_id });
    Ok(StatusCode::NO_CONTENT)
}
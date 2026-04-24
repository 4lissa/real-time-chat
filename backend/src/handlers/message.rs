use axum::{extract::{Extension, State, Path}, http::StatusCode, Json};
use std::sync::Arc;
use uuid::Uuid;
use validator::Validate;

use crate::AppState;
use crate::dto::message::{SendMessageRequest, UpdateMessageRequest, MessageResponse};
use crate::errors::AppError;
use crate::middleware::auth::AuthUser;
use crate::services::message as message_service;
use crate::ws::WsEvent;

pub async fn send_message(
    State(state): State<Arc<AppState>>,
    Extension(auth_user): Extension<AuthUser>,
    Path(channel_id): Path<Uuid>,
    Json(dto): Json<SendMessageRequest>,
) -> Result<(StatusCode, Json<MessageResponse>), AppError> {
    dto.validate().map_err(|e| AppError::ValidationError(e.to_string()))?;
    let (response, server_id) = message_service::send_message(&state.pool, channel_id, auth_user.user_id, dto).await?;
    state.ws.emit(server_id, WsEvent::MessageSent { server_id, channel_id: response.channel_id, message_id: response.id, user_id: response.user_id, username: response.username.clone(), content: response.content.clone(), created_at: response.created_at});
    Ok((StatusCode::CREATED, Json(response)))
}

pub async fn list_messages(
    State(state): State<Arc<AppState>>,
    Extension(auth_user): Extension<AuthUser>,
    Path(channel_id): Path<Uuid>,
) -> Result<Json<Vec<MessageResponse>>, AppError> {
    let response = message_service::list_messages(&state.pool, channel_id, auth_user.user_id).await?;
    Ok(Json(response))
}

pub async fn update_message(
    State(state): State<Arc<AppState>>,
    Extension(auth_user): Extension<AuthUser>,
    Path(message_id): Path<Uuid>,
    Json(dto): Json<UpdateMessageRequest>,
) -> Result<Json<MessageResponse>, AppError> {
    dto.validate().map_err(|e| AppError::ValidationError(e.to_string()))?;
    let (response, server_id) = message_service::update_message(&state.pool, message_id, auth_user.user_id, dto).await?;
    state.ws.emit(server_id, WsEvent::MessageUpdated { server_id, channel_id: response.channel_id, message_id: response.id, content: response.content.clone() });
    Ok(Json(response))
}

pub async fn delete_message(
    State(state): State<Arc<AppState>>,
    Extension(auth_user): Extension<AuthUser>,
    Path(message_id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    let (channel_id, server_id) = message_service::delete_message(&state.pool, message_id, auth_user.user_id).await?;
    state.ws.emit(server_id, WsEvent::MessageDeleted { server_id, channel_id, message_id });
    Ok(StatusCode::NO_CONTENT)
}
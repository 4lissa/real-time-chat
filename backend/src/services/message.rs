use sqlx::PgPool;
use uuid::Uuid;

use crate::dto::message::{SendMessageRequest, MessageResponse};
use crate::errors::AppError;
use crate::repositories::message as message_repo;
use crate::repositories::channel as channel_repo;
use crate::repositories::server as server_repo;

pub async fn send_message(
    pool: &PgPool,
    channel_id: Uuid,
    user_id: Uuid,
    dto: SendMessageRequest,
) -> Result<(MessageResponse, Uuid), AppError> {
    let channel = channel_repo::find_by_id(pool, channel_id)
        .await?
        .ok_or_else(|| AppError::NotFound("Channel not found".to_string()))?;

    server_repo::get_member(pool, channel.server_id, user_id)
        .await?
        .ok_or_else(|| AppError::Forbidden("You are not a member of this server".to_string()))?;

    let message = message_repo::create(pool, channel_id, user_id, &dto.content).await?;

    Ok((MessageResponse {
        id: message.id,
        channel_id: message.channel_id,
        user_id: message.user_id,
        username: message.username,
        content: message.content,
        created_at: message.created_at,
        updated_at: message.updated_at,
    }, channel.server_id))
}

pub async fn list_messages(
    pool: &PgPool,
    channel_id: Uuid,
    user_id: Uuid,
) -> Result<Vec<MessageResponse>, AppError> {
    let channel = channel_repo::find_by_id(pool, channel_id)
        .await?
        .ok_or_else(|| AppError::NotFound("Channel not found".to_string()))?;

    server_repo::get_member(pool, channel.server_id, user_id)
        .await?
        .ok_or_else(|| AppError::Forbidden("You are not a member of this server".to_string()))?;

    let messages = message_repo::find_by_channel(pool, channel_id).await?;

    Ok(messages
        .into_iter()
        .map(|m| MessageResponse {
            id: m.id,
            channel_id: m.channel_id,
            user_id: m.user_id,
            username: m.username,
            content: m.content,
            created_at: m.created_at,
            updated_at: m.updated_at,
        })
        .collect())
}
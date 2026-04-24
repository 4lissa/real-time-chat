use sqlx::PgPool;
use uuid::Uuid;

use crate::dto::message::{SendMessageRequest, UpdateMessageRequest, MessageResponse};
use crate::errors::AppError;
use crate::repositories::message as message_repo;
use crate::repositories::channel as channel_repo;
use crate::repositories::server as server_repo;
use crate::permissions;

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

pub async fn update_message(
    pool: &PgPool,
    message_id: Uuid,
    user_id: Uuid,
    dto: UpdateMessageRequest,
) -> Result<(MessageResponse, Uuid), AppError> {
    let message = message_repo::find_by_id(pool, message_id)
        .await?
        .ok_or_else(|| AppError::NotFound("Message not found".to_string()))?;

    if message.user_id != user_id {
        return Err(AppError::Forbidden("You can only edit your own messages".to_string()));
    }

    let channel = channel_repo::find_by_id(pool, message.channel_id)
        .await?
        .ok_or_else(|| AppError::NotFound("Channel not found".to_string()))?;

    let updated = message_repo::update(pool, message_id, &dto.content).await?;

    Ok((MessageResponse {
        id: updated.id,
        channel_id: updated.channel_id,
        user_id: updated.user_id,
        username: updated.username,
        content: updated.content,
        created_at: updated.created_at,
        updated_at: updated.updated_at,
    }, channel.server_id))
}

pub async fn delete_message(
    pool: &PgPool,
    message_id: Uuid,
    user_id: Uuid,
) -> Result<(Uuid, Uuid), AppError> {
    let message = message_repo::find_by_id(pool, message_id)
        .await?
        .ok_or_else(|| AppError::NotFound("Message not found".to_string()))?;

    let channel = channel_repo::find_by_id(pool, message.channel_id)
        .await?
        .ok_or_else(|| AppError::NotFound("Channel not found".to_string()))?;

    let member = server_repo::get_member(pool, channel.server_id, user_id)
        .await?
        .ok_or_else(|| AppError::Forbidden("You are not a member of this server".to_string()))?;

    if message.user_id != user_id && !permissions::can_delete_message(&member.role) {
        return Err(AppError::Forbidden("You can only delete your own messages".to_string()));
    }

    message_repo::delete(pool, message_id).await?;

    Ok((message.channel_id, channel.server_id))
}
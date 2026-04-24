use sqlx::PgPool;
use uuid::Uuid;

use crate::dto::channel::{CreateChannelRequest, UpdateChannelRequest, ChannelResponse};
use crate::errors::AppError;
use crate::repositories::channel as channel_repo;
use crate::repositories::server as server_repo;
use crate::permissions;

pub async fn create_channel(
    pool: &PgPool,
    server_id: Uuid,
    user_id: Uuid,
    dto: CreateChannelRequest,
) -> Result<ChannelResponse, AppError> {
    server_repo::find_by_id(pool, server_id)
        .await?
        .ok_or_else(|| AppError::NotFound("Server not found".to_string()))?;

    let member = server_repo::get_member(pool, server_id, user_id)
        .await?
        .ok_or_else(|| AppError::Forbidden("You are not a member of this server".to_string()))?;

    if !permissions::can_manage_channels(&member.role) {
        return Err(AppError::Forbidden("Only admins and owners can create channels".to_string()));
    }

    let channel = channel_repo::create(pool, server_id, &dto.name).await?;

    Ok(ChannelResponse {
        id: channel.id,
        server_id: channel.server_id,
        name: channel.name,
        created_at: channel.created_at,
    })
}

pub async fn list_channels(
    pool: &PgPool,
    server_id: Uuid,
    user_id: Uuid,
) -> Result<Vec<ChannelResponse>, AppError> {
    server_repo::find_by_id(pool, server_id)
        .await?
        .ok_or_else(|| AppError::NotFound("Server not found".to_string()))?;

    server_repo::get_member(pool, server_id, user_id)
        .await?
        .ok_or_else(|| AppError::Forbidden("You are not a member of this server".to_string()))?;

    let channels = channel_repo::find_by_server(pool, server_id).await?;

    Ok(channels
        .into_iter()
        .map(|c| ChannelResponse {
            id: c.id,
            server_id: c.server_id,
            name: c.name,
            created_at: c.created_at,
        })
        .collect())
}

pub async fn get_channel(
    pool: &PgPool,
    channel_id: Uuid,
    user_id: Uuid,
) -> Result<ChannelResponse, AppError> {
    let channel = channel_repo::find_by_id(pool, channel_id)
        .await?
        .ok_or_else(|| AppError::NotFound("Channel not found".to_string()))?;

    server_repo::get_member(pool, channel.server_id, user_id)
        .await?
        .ok_or_else(|| AppError::Forbidden("You are not a member of this server".to_string()))?;

    Ok(ChannelResponse {
        id: channel.id,
        server_id: channel.server_id,
        name: channel.name,
        created_at: channel.created_at,
    })
}

pub async fn update_channel(
    pool: &PgPool,
    channel_id: Uuid,
    user_id: Uuid,
    dto: UpdateChannelRequest,
) -> Result<ChannelResponse, AppError> {
    let channel = channel_repo::find_by_id(pool, channel_id)
        .await?
        .ok_or_else(|| AppError::NotFound("Channel not found".to_string()))?;

    let member = server_repo::get_member(pool, channel.server_id, user_id)
        .await?
        .ok_or_else(|| AppError::Forbidden("You are not a member of this server".to_string()))?;

    if !permissions::can_manage_channels(&member.role) {
        return Err(AppError::Forbidden("Only admins and owners can update channels".to_string()));
    }

    let updated = channel_repo::update(pool, channel_id, &dto.name).await?;

    Ok(ChannelResponse {
        id: updated.id,
        server_id: updated.server_id,
        name: updated.name,
        created_at: updated.created_at,
    })
}

pub async fn delete_channel(
    pool: &PgPool,
    channel_id: Uuid,
    user_id: Uuid,
) -> Result<Uuid, AppError> {
    let channel = channel_repo::find_by_id(pool, channel_id)
        .await?
        .ok_or_else(|| AppError::NotFound("Channel not found".to_string()))?;

    let member = server_repo::get_member(pool, channel.server_id, user_id)
        .await?
        .ok_or_else(|| AppError::Forbidden("You are not a member of this server".to_string()))?;

    if !permissions::can_manage_channels(&member.role) {
        return Err(AppError::Forbidden("Only admins and owners can delete channels".to_string()));
    }

    channel_repo::delete(pool, channel_id).await?;

    Ok(channel.server_id)
}
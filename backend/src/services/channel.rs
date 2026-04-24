use sqlx::PgPool;
use uuid::Uuid;

use crate::dto::channel::{CreateChannelRequest, UpdateChannelRequest, ChannelResponse};
use crate::errors::AppError;
use crate::repositories::channel as channel_repo;
use crate::repositories::server as server_repo;
use crate::permissions;

// Create channel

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

// List channels of a server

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

// Get channel details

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

// Update channel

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

// Delete channel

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

// Tests unitaires 

#[cfg(test)]
mod tests {
    use super::*;
    use sqlx::PgPool;
    use crate::dto::server::CreateServerRequest;
    use crate::services::server as server_service;

    async fn create_user(pool: &PgPool, email: &str) -> Uuid {
        let password_hash = bcrypt::hash("secret123", bcrypt::DEFAULT_COST).unwrap();
        sqlx::query!(
            "INSERT INTO users (id, username, email, password_hash) VALUES ($1, $2, $3, $4)",
            Uuid::new_v4(),
            email.split('@').next().unwrap(),
            email,
            password_hash,
        )
        .execute(pool)
        .await
        .unwrap();

        sqlx::query!("SELECT id FROM users WHERE email = $1", email)
            .fetch_one(pool)
            .await
            .unwrap()
            .id
    }

    async fn create_test_server(pool: &PgPool, owner_id: Uuid) -> crate::dto::server::ServerResponse {
        server_service::create_server(pool, CreateServerRequest {
            name: "Test Server".to_string(),
            description: None,
        }, owner_id).await.unwrap()
    }

    // Create channel tests

    #[sqlx::test(migrations = "./migrations")]
    async fn test_create_channel_success(pool: PgPool) {
        let owner_id = create_user(&pool, "owner@test.com").await;
        let server = create_test_server(&pool, owner_id).await;

        let result = create_channel(&pool, server.id, owner_id, CreateChannelRequest {
            name: "general".to_string(),
        }).await;

        assert!(result.is_ok());
        let channel = result.unwrap();
        assert_eq!(channel.name, "general");
        assert_eq!(channel.server_id, server.id);
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn test_create_channel_member_forbidden(pool: PgPool) {
        let owner_id = create_user(&pool, "owner@test.com").await;
        let member_id = create_user(&pool, "member@test.com").await;
        let server = create_test_server(&pool, owner_id).await;

        let invitation = server_service::create_invitation(&pool, server.id, owner_id).await.unwrap();
        server_service::join_server(&pool, member_id, &invitation.code).await.unwrap();

        let result = create_channel(&pool, server.id, member_id, CreateChannelRequest {
            name: "general".to_string(),
        }).await;

        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), AppError::Forbidden(_)));
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn test_create_channel_not_member(pool: PgPool) {
        let owner_id = create_user(&pool, "owner@test.com").await;
        let other_id = create_user(&pool, "other@test.com").await;
        let server = create_test_server(&pool, owner_id).await;

        let result = create_channel(&pool, server.id, other_id, CreateChannelRequest {
            name: "general".to_string(),
        }).await;

        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), AppError::Forbidden(_)));
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn test_create_channel_server_not_found(pool: PgPool) {
        let owner_id = create_user(&pool, "owner@test.com").await;
        let fake_id = Uuid::new_v4();

        let result = create_channel(&pool, fake_id, owner_id, CreateChannelRequest {
            name: "general".to_string(),
        }).await;

        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), AppError::NotFound(_)));
    }

    // List channels tests

    #[sqlx::test(migrations = "./migrations")]
    async fn test_list_channels_success(pool: PgPool) {
        let owner_id = create_user(&pool, "owner@test.com").await;
        let server = create_test_server(&pool, owner_id).await;

        create_channel(&pool, server.id, owner_id, CreateChannelRequest {
            name: "general".to_string(),
        }).await.unwrap();

        create_channel(&pool, server.id, owner_id, CreateChannelRequest {
            name: "random".to_string(),
        }).await.unwrap();

        let result = list_channels(&pool, server.id, owner_id).await;
        assert!(result.is_ok());
        assert_eq!(result.unwrap().len(), 2);
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn test_list_channels_empty(pool: PgPool) {
        let owner_id = create_user(&pool, "owner@test.com").await;
        let server = create_test_server(&pool, owner_id).await;

        let result = list_channels(&pool, server.id, owner_id).await;
        assert!(result.is_ok());
        assert_eq!(result.unwrap().len(), 0);
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn test_list_channels_not_member(pool: PgPool) {
        let owner_id = create_user(&pool, "owner@test.com").await;
        let other_id = create_user(&pool, "other@test.com").await;
        let server = create_test_server(&pool, owner_id).await;

        let result = list_channels(&pool, server.id, other_id).await;
        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), AppError::Forbidden(_)));
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn test_list_channels_server_not_found(pool: PgPool) {
        let owner_id = create_user(&pool, "owner@test.com").await;
        let fake_id = Uuid::new_v4();

        let result = list_channels(&pool, fake_id, owner_id).await;
        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), AppError::NotFound(_)));
    }

    // Channel details tests

    #[sqlx::test(migrations = "./migrations")]
    async fn test_get_channel_success(pool: PgPool) {
        let owner_id = create_user(&pool, "owner@test.com").await;
        let server = create_test_server(&pool, owner_id).await;

        let channel = create_channel(&pool, server.id, owner_id, CreateChannelRequest {
            name: "general".to_string(),
        }).await.unwrap();

        let result = get_channel(&pool, channel.id, owner_id).await;
        assert!(result.is_ok());
        let detail = result.unwrap();
        assert_eq!(detail.name, "general");
        assert_eq!(detail.server_id, server.id);
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn test_get_channel_not_found(pool: PgPool) {
        let owner_id = create_user(&pool, "owner@test.com").await;
        let fake_id = Uuid::new_v4();

        let result = get_channel(&pool, fake_id, owner_id).await;
        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), AppError::NotFound(_)));
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn test_get_channel_not_member(pool: PgPool) {
        let owner_id = create_user(&pool, "owner@test.com").await;
        let other_id = create_user(&pool, "other@test.com").await;
        let server = create_test_server(&pool, owner_id).await;

        let channel = create_channel(&pool, server.id, owner_id, CreateChannelRequest {
            name: "general".to_string(),
        }).await.unwrap();

        let result = get_channel(&pool, channel.id, other_id).await;
        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), AppError::Forbidden(_)));
    }

    // Update channel tests

    #[sqlx::test(migrations = "./migrations")]
    async fn test_update_channel_success(pool: PgPool) {
        let owner_id = create_user(&pool, "owner@test.com").await;
        let server = create_test_server(&pool, owner_id).await;

        let channel = create_channel(&pool, server.id, owner_id, CreateChannelRequest {
            name: "general".to_string(),
        }).await.unwrap();

        let result = update_channel(&pool, channel.id, owner_id, UpdateChannelRequest {
            name: "updated".to_string(),
        }).await;

        assert!(result.is_ok());
        assert_eq!(result.unwrap().name, "updated");
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn test_update_channel_member_forbidden(pool: PgPool) {
        let owner_id = create_user(&pool, "owner@test.com").await;
        let member_id = create_user(&pool, "member@test.com").await;
        let server = create_test_server(&pool, owner_id).await;

        let invitation = server_service::create_invitation(&pool, server.id, owner_id).await.unwrap();
        server_service::join_server(&pool, member_id, &invitation.code).await.unwrap();

        let channel = create_channel(&pool, server.id, owner_id, CreateChannelRequest {
            name: "general".to_string(),
        }).await.unwrap();

        let result = update_channel(&pool, channel.id, member_id, UpdateChannelRequest {
            name: "updated".to_string(),
        }).await;

        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), AppError::Forbidden(_)));
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn test_update_channel_not_found(pool: PgPool) {
        let owner_id = create_user(&pool, "owner@test.com").await;
        let fake_id = Uuid::new_v4();

        let result = update_channel(&pool, fake_id, owner_id, UpdateChannelRequest {
            name: "updated".to_string(),
        }).await;

        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), AppError::NotFound(_)));
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn test_update_channel_not_member(pool: PgPool) {
        let owner_id = create_user(&pool, "owner@test.com").await;
        let other_id = create_user(&pool, "other@test.com").await;
        let server = create_test_server(&pool, owner_id).await;

        let channel = create_channel(&pool, server.id, owner_id, CreateChannelRequest {
            name: "general".to_string(),
        }).await.unwrap();

        let result = update_channel(&pool, channel.id, other_id, UpdateChannelRequest {
            name: "updated".to_string(),
        }).await;

        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), AppError::Forbidden(_)));
    }

    // Delete channel tests

    #[sqlx::test(migrations = "./migrations")]
    async fn test_delete_channel_success(pool: PgPool) {
        let owner_id = create_user(&pool, "owner@test.com").await;
        let server = create_test_server(&pool, owner_id).await;

        let channel = create_channel(&pool, server.id, owner_id, CreateChannelRequest {
            name: "general".to_string(),
        }).await.unwrap();

        let result = delete_channel(&pool, channel.id, owner_id).await;
        assert!(result.is_ok());

        let channels = list_channels(&pool, server.id, owner_id).await.unwrap();
        assert_eq!(channels.len(), 0);
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn test_delete_channel_member_forbidden(pool: PgPool) {
        let owner_id = create_user(&pool, "owner@test.com").await;
        let member_id = create_user(&pool, "member@test.com").await;
        let server = create_test_server(&pool, owner_id).await;

        let invitation = server_service::create_invitation(&pool, server.id, owner_id).await.unwrap();
        server_service::join_server(&pool, member_id, &invitation.code).await.unwrap();

        let channel = create_channel(&pool, server.id, owner_id, CreateChannelRequest {
            name: "general".to_string(),
        }).await.unwrap();

        let result = delete_channel(&pool, channel.id, member_id).await;
        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), AppError::Forbidden(_)));
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn test_delete_channel_not_found(pool: PgPool) {
        let owner_id = create_user(&pool, "owner@test.com").await;
        let fake_id = Uuid::new_v4();

        let result = delete_channel(&pool, fake_id, owner_id).await;
        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), AppError::NotFound(_)));
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn test_delete_channel_not_member(pool: PgPool) {
        let owner_id = create_user(&pool, "owner@test.com").await;
        let other_id = create_user(&pool, "other@test.com").await;
        let server = create_test_server(&pool, owner_id).await;

        let channel = create_channel(&pool, server.id, owner_id, CreateChannelRequest {
            name: "general".to_string(),
        }).await.unwrap();

        let result = delete_channel(&pool, channel.id, other_id).await;
        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), AppError::Forbidden(_)));
    }
}
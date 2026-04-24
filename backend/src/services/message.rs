use sqlx::PgPool;
use uuid::Uuid;

use crate::dto::message::{SendMessageRequest, UpdateMessageRequest, MessageResponse};
use crate::errors::AppError;
use crate::repositories::message as message_repo;
use crate::repositories::channel as channel_repo;
use crate::repositories::server as server_repo;
use crate::permissions;

// Send message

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

// List messages in a channel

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

// Update message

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

// Delete message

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

// Tests unitaires

#[cfg(test)]
mod tests {
    use super::*;
    use sqlx::PgPool;
    use crate::dto::server::CreateServerRequest;
    use crate::dto::channel::CreateChannelRequest;
    use crate::services::server as server_service;
    use crate::services::channel as channel_service;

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

    async fn create_test_channel(pool: &PgPool, server_id: Uuid, owner_id: Uuid) -> crate::dto::channel::ChannelResponse {
        channel_service::create_channel(pool, server_id, owner_id, CreateChannelRequest {
            name: "test-channel".to_string(),
        }).await.unwrap()
    }

    // Send message tests

    #[sqlx::test(migrations = "./migrations")]
    async fn test_send_message_success(pool: PgPool) {
        let owner_id = create_user(&pool, "owner@test.com").await;
        let server = create_test_server(&pool, owner_id).await;
        let channel = create_test_channel(&pool, server.id, owner_id).await;

        let result = send_message(&pool, channel.id, owner_id, SendMessageRequest {
            content: "Hello world".to_string(),
        }).await;

        assert!(result.is_ok());
        let (message, _) = result.unwrap();
        assert_eq!(message.content, "Hello world");
        assert_eq!(message.user_id, owner_id);
        assert_eq!(message.channel_id, channel.id);
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn test_send_message_not_member(pool: PgPool) {
        let owner_id = create_user(&pool, "owner@test.com").await;
        let other_id = create_user(&pool, "other@test.com").await;
        let server = create_test_server(&pool, owner_id).await;
        let channel = create_test_channel(&pool, server.id, owner_id).await;

        let result = send_message(&pool, channel.id, other_id, SendMessageRequest {
            content: "Hello world".to_string(),
        }).await;

        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), AppError::Forbidden(_)));
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn test_send_message_channel_not_found(pool: PgPool) {
        let owner_id = create_user(&pool, "owner@test.com").await;
        let fake_id = Uuid::new_v4();

        let result = send_message(&pool, fake_id, owner_id, SendMessageRequest {
            content: "Hello world".to_string(),
        }).await;

        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), AppError::NotFound(_)));
    }

    // List messages tests

    #[sqlx::test(migrations = "./migrations")]
    async fn test_list_messages_success(pool: PgPool) {
        let owner_id = create_user(&pool, "owner@test.com").await;
        let server = create_test_server(&pool, owner_id).await;
        let channel = create_test_channel(&pool, server.id, owner_id).await;

        send_message(&pool, channel.id, owner_id, SendMessageRequest {
            content: "Message 1".to_string(),
        }).await.unwrap();

        send_message(&pool, channel.id, owner_id, SendMessageRequest {
            content: "Message 2".to_string(),
        }).await.unwrap();

        let result = list_messages(&pool, channel.id, owner_id).await;
        assert!(result.is_ok());
        assert_eq!(result.unwrap().len(), 2);
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn test_list_messages_empty(pool: PgPool) {
        let owner_id = create_user(&pool, "owner@test.com").await;
        let server = create_test_server(&pool, owner_id).await;
        let channel = create_test_channel(&pool, server.id, owner_id).await;

        let result = list_messages(&pool, channel.id, owner_id).await;
        assert!(result.is_ok());
        assert_eq!(result.unwrap().len(), 0);
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn test_list_messages_not_member(pool: PgPool) {
        let owner_id = create_user(&pool, "owner@test.com").await;
        let other_id = create_user(&pool, "other@test.com").await;
        let server = create_test_server(&pool, owner_id).await;
        let channel = create_test_channel(&pool, server.id, owner_id).await;

        let result = list_messages(&pool, channel.id, other_id).await;
        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), AppError::Forbidden(_)));
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn test_list_messages_channel_not_found(pool: PgPool) {
        let owner_id = create_user(&pool, "owner@test.com").await;
        let fake_id = Uuid::new_v4();

        let result = list_messages(&pool, fake_id, owner_id).await;
        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), AppError::NotFound(_)));
    }

    // Update message tests

    #[sqlx::test(migrations = "./migrations")]
    async fn test_update_message_success(pool: PgPool) {
        let owner_id = create_user(&pool, "owner@test.com").await;
        let server = create_test_server(&pool, owner_id).await;
        let channel = create_test_channel(&pool, server.id, owner_id).await;

        let (message, _) = send_message(&pool, channel.id, owner_id, SendMessageRequest {
            content: "Original".to_string(),
        }).await.unwrap();

        let result = update_message(&pool, message.id, owner_id, UpdateMessageRequest {
            content: "Updated".to_string(),
        }).await;

        assert!(result.is_ok());
        let (updated, _) = result.unwrap();
        assert_eq!(updated.content, "Updated");
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn test_update_message_not_author(pool: PgPool) {
        let owner_id = create_user(&pool, "owner@test.com").await;
        let member_id = create_user(&pool, "member@test.com").await;
        let server = create_test_server(&pool, owner_id).await;
        let channel = create_test_channel(&pool, server.id, owner_id).await;

        let invitation = server_service::create_invitation(&pool, server.id, owner_id).await.unwrap();
        server_service::join_server(&pool, member_id, &invitation.code).await.unwrap();

        let (message, _) = send_message(&pool, channel.id, owner_id, SendMessageRequest {
            content: "Original".to_string(),
        }).await.unwrap();

        let result = update_message(&pool, message.id, member_id, UpdateMessageRequest {
            content: "Updated".to_string(),
        }).await;

        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), AppError::Forbidden(_)));
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn test_update_message_not_found(pool: PgPool) {
        let owner_id = create_user(&pool, "owner@test.com").await;
        let fake_id = Uuid::new_v4();

        let result = update_message(&pool, fake_id, owner_id, UpdateMessageRequest {
            content: "Updated".to_string(),
        }).await;

        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), AppError::NotFound(_)));
    }

    // Delete message tests

    #[sqlx::test(migrations = "./migrations")]
    async fn test_delete_message_success_author(pool: PgPool) {
        let owner_id = create_user(&pool, "owner@test.com").await;
        let server = create_test_server(&pool, owner_id).await;
        let channel = create_test_channel(&pool, server.id, owner_id).await;

        let (message, _) = send_message(&pool, channel.id, owner_id, SendMessageRequest {
            content: "Hello".to_string(),
        }).await.unwrap();

        let result = delete_message(&pool, message.id, owner_id).await;
        assert!(result.is_ok());

        let messages = list_messages(&pool, channel.id, owner_id).await.unwrap();
        assert_eq!(messages.len(), 0);
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn test_delete_message_success_admin(pool: PgPool) {
        let owner_id = create_user(&pool, "owner@test.com").await;
        let member_id = create_user(&pool, "member@test.com").await;
        let admin_id = create_user(&pool, "admin@test.com").await;
        let server = create_test_server(&pool, owner_id).await;
        let channel = create_test_channel(&pool, server.id, owner_id).await;

        let invitation = server_service::create_invitation(&pool, server.id, owner_id).await.unwrap();
        server_service::join_server(&pool, member_id, &invitation.code).await.unwrap();

        let invitation2 = server_service::create_invitation(&pool, server.id, owner_id).await.unwrap();
        server_service::join_server(&pool, admin_id, &invitation2.code).await.unwrap();
        server_service::update_member(&pool, server.id, owner_id, admin_id, "admin").await.unwrap();

        let (message, _) = send_message(&pool, channel.id, member_id, SendMessageRequest {
            content: "Hello".to_string(),
        }).await.unwrap();

        let result = delete_message(&pool, message.id, admin_id).await;
        assert!(result.is_ok());
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn test_delete_message_forbidden_not_author(pool: PgPool) {
        let owner_id = create_user(&pool, "owner@test.com").await;
        let member_id = create_user(&pool, "member@test.com").await;
        let other_id = create_user(&pool, "other@test.com").await;
        let server = create_test_server(&pool, owner_id).await;
        let channel = create_test_channel(&pool, server.id, owner_id).await;

        let invitation = server_service::create_invitation(&pool, server.id, owner_id).await.unwrap();
        server_service::join_server(&pool, member_id, &invitation.code).await.unwrap();

        let invitation2 = server_service::create_invitation(&pool, server.id, owner_id).await.unwrap();
        server_service::join_server(&pool, other_id, &invitation2.code).await.unwrap();

        let (message, _) = send_message(&pool, channel.id, owner_id, SendMessageRequest {
            content: "Hello".to_string(),
        }).await.unwrap();

        let result = delete_message(&pool, message.id, member_id).await;
        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), AppError::Forbidden(_)));
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn test_delete_message_not_found(pool: PgPool) {
        let owner_id = create_user(&pool, "owner@test.com").await;
        let fake_id = Uuid::new_v4();

        let result = delete_message(&pool, fake_id, owner_id).await;
        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), AppError::NotFound(_)));
    }
}
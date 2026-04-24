use sqlx::PgPool;
use uuid::Uuid;

use crate::errors::AppError;
use crate::models::message::Message;

pub async fn create(
    pool: &PgPool,
    channel_id: Uuid,
    user_id: Uuid,
    content: &str,
) -> Result<Message, AppError> {
    let id = Uuid::new_v4();

    sqlx::query!(
        r#"
        INSERT INTO messages (id, channel_id, user_id, content)
        VALUES ($1, $2, $3, $4)
        "#,
        id,
        channel_id,
        user_id,
        content,
    )
    .execute(pool)
    .await
    .map_err(|e| AppError::InternalError(e.to_string()))?;

    find_by_id(pool, id).await?
        .ok_or_else(|| AppError::InternalError("Message not found after insert".to_string()))
}

pub async fn find_by_id(
    pool: &PgPool,
    message_id: Uuid,
) -> Result<Option<Message>, AppError> {
    sqlx::query_as!(
        Message,
        r#"
        SELECT m.id, m.channel_id, m.user_id, u.username, m.content, m.created_at, m.updated_at
        FROM messages m
        JOIN users u ON u.id = m.user_id
        WHERE m.id = $1
        "#,
        message_id,
    )
    .fetch_optional(pool)
    .await
    .map_err(|e| AppError::InternalError(e.to_string()))
}

pub async fn find_by_channel(
    pool: &PgPool,
    channel_id: Uuid,
) -> Result<Vec<Message>, AppError> {
    sqlx::query_as!(
        Message,
        r#"
        SELECT m.id, m.channel_id, m.user_id, u.username, m.content, m.created_at, m.updated_at
        FROM messages m
        JOIN users u ON u.id = m.user_id
        WHERE m.channel_id = $1
        ORDER BY m.created_at ASC
        "#,
        channel_id,
    )
    .fetch_all(pool)
    .await
    .map_err(|e| AppError::InternalError(e.to_string()))
}

pub async fn update(
    pool: &PgPool,
    message_id: Uuid,
    content: &str,
) -> Result<Message, AppError> {
    sqlx::query!(
        r#"
        UPDATE messages
        SET content = $1, updated_at = NOW()
        WHERE id = $2
        "#,
        content,
        message_id,
    )
    .execute(pool)
    .await
    .map_err(|e| AppError::InternalError(e.to_string()))?;

    find_by_id(pool, message_id).await?
        .ok_or_else(|| AppError::InternalError("Message not found after update".to_string()))
}

pub async fn delete(
    pool: &PgPool,
    message_id: Uuid,
) -> Result<(), AppError> {
    sqlx::query!(
        r#"
        DELETE FROM messages
        WHERE id = $1
        "#,
        message_id,
    )
    .execute(pool)
    .await
    .map_err(|e| AppError::InternalError(e.to_string()))?;
    Ok(())
}
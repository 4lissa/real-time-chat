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
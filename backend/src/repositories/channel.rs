use sqlx::PgPool;
use uuid::Uuid;

use crate::errors::AppError;
use crate::models::channel::Channel;

pub async fn create(
    pool: &PgPool,
    server_id: Uuid,
    name: &str,
) -> Result<Channel, AppError> {
    sqlx::query_as!(
        Channel,
        r#"
        INSERT INTO channels (id, server_id, name)
        VALUES ($1, $2, $3)
        RETURNING id, server_id, name, created_at
        "#,
        Uuid::new_v4(),
        server_id,
        name,
    )
    .fetch_one(pool)
    .await
    .map_err(|e| AppError::InternalError(e.to_string()))
}

pub async fn find_by_server(
    pool: &PgPool,
    server_id: Uuid,
) -> Result<Vec<Channel>, AppError> {
    sqlx::query_as!(
        Channel,
        r#"
        SELECT id, server_id, name, created_at
        FROM channels
        WHERE server_id = $1
        ORDER BY created_at ASC
        "#,
        server_id,
    )
    .fetch_all(pool)
    .await
    .map_err(|e| AppError::InternalError(e.to_string()))
}

pub async fn find_by_id(
    pool: &PgPool,
    channel_id: Uuid,
) -> Result<Option<Channel>, AppError> {
    sqlx::query_as!(
        Channel,
        r#"
        SELECT id, server_id, name, created_at
        FROM channels
        WHERE id = $1
        "#,
        channel_id,
    )
    .fetch_optional(pool)
    .await
    .map_err(|e| AppError::InternalError(e.to_string()))
}

pub async fn update(
    pool: &PgPool,
    channel_id: Uuid,
    name: &str,
) -> Result<Channel, AppError> {
    sqlx::query_as!(
        Channel,
        r#"
        UPDATE channels
        SET name = $1
        WHERE id = $2
        RETURNING id, server_id, name, created_at
        "#,
        name,
        channel_id,
    )
    .fetch_one(pool)
    .await
    .map_err(|e| AppError::InternalError(e.to_string()))
}

pub async fn delete(
    pool: &PgPool,
    channel_id: Uuid,
) -> Result<(), AppError> {
    sqlx::query!(
        r#"
        DELETE FROM channels
        WHERE id = $1
        "#,
        channel_id,
    )
    .execute(pool)
    .await
    .map_err(|e| AppError::InternalError(e.to_string()))?;
    Ok(())
}
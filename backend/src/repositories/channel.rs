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
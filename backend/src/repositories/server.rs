use sqlx::PgPool;
use uuid::Uuid;

use crate::errors::AppError;
use crate::models::server::{Server, ServerRole};

pub async fn create(pool: &PgPool, name: &str) -> Result<Server, AppError> {
    sqlx::query_as!(
        Server,
        r#"
        INSERT INTO servers (id, name)
        VALUES ($1, $2)
        RETURNING id, name, created_at
        "#,
        Uuid::new_v4(),
        name,
    )
    .fetch_one(pool)
    .await
    .map_err(|e| AppError::InternalError(e.to_string()))
}

pub async fn add_member(
    pool: &PgPool,
    server_id: Uuid,
    user_id: Uuid,
    role: &ServerRole,
) -> Result<(), AppError> {
    sqlx::query!(
        r#"
        INSERT INTO server_members (server_id, user_id, role)
        VALUES ($1, $2, $3)
        ON CONFLICT DO NOTHING
        "#,
        server_id,
        user_id,
        role as &ServerRole,
    )
    .execute(pool)
    .await
    .map_err(|e| AppError::InternalError(e.to_string()))?;
    Ok(())
}
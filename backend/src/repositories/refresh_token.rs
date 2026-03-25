use sqlx::PgPool;
use uuid::Uuid;
use time::OffsetDateTime;

use crate::errors::AppError;

pub async fn create(
    pool:       &PgPool,
    user_id:    Uuid,
    token:      &str,
    expires_at: OffsetDateTime,
) -> Result<(), AppError> {
    sqlx::query!(
        "INSERT INTO refresh_tokens (id, user_id, token, expires_at)
         VALUES (gen_random_uuid(), $1, $2, $3)",
        user_id,
        token,
        expires_at,
    )
    .execute(pool)
    .await
    .map_err(|e| AppError::InternalError(e.to_string()))?;

    Ok(())
}

pub async fn delete(pool: &PgPool, token: &str) -> Result<(), AppError> {
    sqlx::query!(
        "DELETE FROM refresh_tokens WHERE token = $1",
        token
    )
    .execute(pool)
    .await
    .map_err(|e| AppError::InternalError(e.to_string()))?;

    Ok(())
}
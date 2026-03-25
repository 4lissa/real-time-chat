use sqlx::PgPool;
use uuid::Uuid;

use crate::errors::AppError;
use crate::models::user::User;

pub async fn find_by_email(pool: &PgPool, email: &str) -> Result<Option<User>, AppError> {
    let user = sqlx::query_as!(
        User,
        r#"SELECT id, username, email, password_hash, created_at, updated_at
           FROM users WHERE email = $1"#,
        email
    )
    .fetch_optional(pool)
    .await
    .map_err(|e| AppError::InternalError(e.to_string()))?;

    Ok(user)
}

pub async fn create(
    pool:          &PgPool,
    username:      &str,
    email:         &str,
    password_hash: &str,
) -> Result<User, AppError> {
    let user = sqlx::query_as!(
        User,
        r#"INSERT INTO users (id, username, email, password_hash)
           VALUES (gen_random_uuid(), $1, $2, $3)
           RETURNING id, username, email, password_hash, created_at, updated_at"#,
        username,
        email,
        password_hash
    )
    .fetch_one(pool)
    .await
    .map_err(|e| AppError::InternalError(e.to_string()))?;

    Ok(user)
}

pub async fn find_by_id(pool: &PgPool, id: Uuid) -> Result<Option<User>, AppError> {
    let user = sqlx::query_as!(
        User,
        r#"SELECT id, username, email, password_hash, created_at, updated_at
           FROM users WHERE id = $1"#,
        id
    )
    .fetch_optional(pool)
    .await
    .map_err(|e| AppError::InternalError(e.to_string()))?;

    Ok(user)
}
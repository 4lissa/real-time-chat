use sqlx::PgPool;
use validator::Validate;

use crate::dto::auth::{AuthResponse, SignupRequest};
use crate::errors::AppError;
use crate::repositories::user as user_repo;

pub async fn signup(pool: &PgPool, req: SignupRequest) -> Result<AuthResponse, AppError> {
    req.validate()
        .map_err(|e| AppError::ValidationError(e.to_string()))?;

    let existing = user_repo::find_by_email(pool, &req.email).await?;
    if existing.is_some() {
        return Err(AppError::Conflict("Email already in use".to_string()));
    }

    let password_hash = bcrypt::hash(&req.password, bcrypt::DEFAULT_COST)
        .map_err(|e| AppError::InternalError(e.to_string()))?;

    user_repo::create(pool, &req.username, &req.email, &password_hash).await?;

    Ok(AuthResponse {
        message: "Account created successfully".to_string(),
    })
}
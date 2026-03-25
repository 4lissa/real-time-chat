use sqlx::PgPool;
use validator::Validate;
use uuid::Uuid;
use time::OffsetDateTime;
use jsonwebtoken::{encode, EncodingKey, Header};
use serde::{Deserialize, Serialize};

use crate::dto::auth::{SignupRequest, AuthResponse, LoginRequest, LoginResponse, RefreshResponse, UserResponse};
use crate::errors::AppError;
use crate::repositories::user as user_repo;
use crate::repositories::refresh_token as refresh_token_repo;

#[derive(Serialize, Deserialize)]
pub struct Claims {
    pub sub: String,
    pub exp: i64,
}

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

pub async fn login(
    pool:       &PgPool,
    jwt_secret: &str,
    req:        LoginRequest,
) -> Result<LoginResponse, AppError> {
    req.validate()
        .map_err(|e| AppError::ValidationError(e.to_string()))?;

    let user = user_repo::find_by_email(pool, &req.email)
        .await?
        .ok_or_else(|| AppError::NotFound("User not found".to_string()))?;

    let valid = bcrypt::verify(&req.password, &user.password_hash)
        .map_err(|e| AppError::InternalError(e.to_string()))?;
    if !valid {
        return Err(AppError::Unauthorized("Invalid credentials".to_string()));
    }

    let exp = (OffsetDateTime::now_utc() + time::Duration::minutes(15))
        .unix_timestamp();

    let claims = Claims {
        sub: user.id.to_string(),
        exp,
    };

    let access_token = encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(jwt_secret.as_bytes()),
    )
    .map_err(|e| AppError::InternalError(e.to_string()))?;

    let refresh_token   = Uuid::new_v4().to_string();
    let refresh_expires = OffsetDateTime::now_utc() + time::Duration::days(7);

    refresh_token_repo::create(pool, user.id, &refresh_token, refresh_expires).await?;

    Ok(LoginResponse {
        access_token,
        refresh_token,
    })
}

pub async fn logout(pool: &PgPool, refresh_token: &str) -> Result<AuthResponse, AppError> {
    refresh_token_repo::delete(pool, refresh_token).await?;

    Ok(AuthResponse {
        message: "Logged out successfully".to_string(),
    })
}

pub async fn refresh(
    pool:          &PgPool,
    jwt_secret:    &str,
    refresh_token: &str,
) -> Result<RefreshResponse, AppError> {

    let token_data = refresh_token_repo::find_by_token(pool, refresh_token)
        .await?
        .ok_or_else(|| AppError::Unauthorized("Invalid refresh token".to_string()))?;
    if token_data.expires_at < OffsetDateTime::now_utc() {
        refresh_token_repo::delete(pool, refresh_token).await?;
        return Err(AppError::Unauthorized("Refresh token expired".to_string()));
    }

    let exp = (OffsetDateTime::now_utc() + time::Duration::minutes(15))
        .unix_timestamp();

    let claims = Claims {
        sub: token_data.user_id.to_string(),
        exp,
    };

    let access_token = encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(jwt_secret.as_bytes()),
    )
    .map_err(|e| AppError::InternalError(e.to_string()))?;

    Ok(RefreshResponse { access_token })
}

pub async fn me(pool: &PgPool, user_id: Uuid) -> Result<UserResponse, AppError> {
    let user = user_repo::find_by_id(pool, user_id)
        .await?
        .ok_or_else(|| AppError::NotFound("User not found".to_string()))?;

    Ok(UserResponse {
        id:         user.id,
        username:   user.username,
        email:      user.email,
        created_at: user.created_at,
    })
}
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
    pub username: String,
    pub exp: i64,
}

// User signup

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

// User login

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
        username: user.username,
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

// User logout

pub async fn logout(pool: &PgPool, refresh_token: &str) -> Result<AuthResponse, AppError> {
    refresh_token_repo::delete(pool, refresh_token).await?;

    Ok(AuthResponse {
        message: "Logged out successfully".to_string(),
    })
}

// Refresh token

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

    let user = user_repo::find_by_id(pool, token_data.user_id)
        .await?
        .ok_or_else(|| AppError::Unauthorized("User not found".to_string()))?;


    let exp = (OffsetDateTime::now_utc() + time::Duration::minutes(15))
        .unix_timestamp();

    let claims = Claims {
        sub: token_data.user_id.to_string(),
        username: user.username,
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

// Current user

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

// Tests unitaires

#[cfg(test)]
mod tests {
    use super::*;
    use sqlx::PgPool;

    // Signup tests

    #[sqlx::test(migrations = "./migrations")]
    async fn test_signup_success(pool: PgPool) {
        let req = SignupRequest {
            username: "alissa".to_string(),
            email:    "alissa@gmail.com".to_string(),
            password: "secret123".to_string(),
        };

        let result = signup(&pool, req).await;
        assert!(result.is_ok());
        assert_eq!(result.unwrap().message, "Account created successfully");
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn test_signup_email_already_taken(pool: PgPool) {
        let req1 = SignupRequest {
            username: "alissa".to_string(),
            email:    "alissa@gmail.com".to_string(),
            password: "secret123".to_string(),
        };
        let req2 = SignupRequest {
            username: "alissa2".to_string(),
            email:    "alissa@gmail.com".to_string(),
            password: "secret123".to_string(),
        };

        signup(&pool, req1).await.unwrap();
        let result = signup(&pool, req2).await;

        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), AppError::Conflict(_)));
    }    

    #[sqlx::test(migrations = "./migrations")]
    async fn test_signup_invalid_email(pool: PgPool) {
        let req = SignupRequest {
            username: "alissa".to_string(),
            email:    "pasunmail".to_string(),
            password: "secret123".to_string(),
        };

        let result = signup(&pool, req).await;
        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), AppError::ValidationError(_)));
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn test_signup_password_too_short(pool: PgPool) {
        let req = SignupRequest {
            username: "alissa".to_string(),
            email:    "alissa@gmail.com".to_string(),
            password: "123".to_string(),
        };

        let result = signup(&pool, req).await;
        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), AppError::ValidationError(_)));
    }

    // Login tests

    #[sqlx::test(migrations = "./migrations")]
    async fn test_login_success(pool: PgPool) {
        signup(&pool, SignupRequest {
            username: "alissa".to_string(),
            email:    "alissa@gmail.com".to_string(),
            password: "secret123".to_string(),
        }).await.unwrap();

        let req = LoginRequest {
            email:    "alissa@gmail.com".to_string(),
            password: "secret123".to_string(),
        };

        let result = login(&pool, "jwt_secret_test", req).await;
        assert!(result.is_ok());

        let response = result.unwrap();
        assert!(!response.access_token.is_empty());
        assert!(!response.refresh_token.is_empty());
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn test_login_wrong_password(pool: PgPool) {
        signup(&pool, SignupRequest {
            username: "alissa".to_string(),
            email:    "alissa@gmail.com".to_string(),
            password: "secret123".to_string(),
        }).await.unwrap();

        let req = LoginRequest {
            email:    "alissa@gmail.com".to_string(),
            password: "mauvaispwd".to_string(),
        };

        let result = login(&pool, "jwt_secret_test", req).await;
        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), AppError::Unauthorized(_)));
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn test_login_user_not_found(pool: PgPool) {
        let req = LoginRequest {
            email:    "inconnu@gmail.com".to_string(),
            password: "secret123".to_string(),
        };

        let result = login(&pool, "jwt_secret_test", req).await;
        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), AppError::NotFound(_)));
    }

    // Logout tests

    #[sqlx::test(migrations = "./migrations")]
    async fn test_logout_success(pool: PgPool) {
        signup(&pool, SignupRequest {
            username: "alissa".to_string(),
            email:    "alissa@gmail.com".to_string(),
            password: "secret123".to_string(),
        }).await.unwrap();

        let login_response = login(&pool, "jwt_secret_test", LoginRequest {
            email:    "alissa@gmail.com".to_string(),
            password: "secret123".to_string(),
        }).await.unwrap();

        let result = logout(&pool, &login_response.refresh_token).await;
        assert!(result.is_ok());
        assert_eq!(result.unwrap().message, "Logged out successfully");
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn test_logout_invalid_token(pool: PgPool) {
        let result = logout(&pool, "nimportequoi").await;
        assert!(result.is_ok());
    }

    // Refresh tests

    #[sqlx::test(migrations = "./migrations")]
    async fn test_refresh_success(pool: PgPool) {
        signup(&pool, SignupRequest {
            username: "alissa".to_string(),
            email:    "alissa@gmail.com".to_string(),
            password: "secret123".to_string(),
        }).await.unwrap();

        let login_response = login(&pool, "jwt_secret_test", LoginRequest {
            email:    "alissa@gmail.com".to_string(),
            password: "secret123".to_string(),
        }).await.unwrap();

        let result = refresh(&pool, "jwt_secret_test", &login_response.refresh_token).await;
        assert!(result.is_ok());
        assert!(!result.unwrap().access_token.is_empty());
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn test_refresh_invalid_token(pool: PgPool) {
        let result = refresh(&pool, "jwt_secret_test", "nimportequoi").await;
        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), AppError::Unauthorized(_)));
    }

    // Me tests

    #[sqlx::test(migrations = "./migrations")]
    async fn test_me_success(pool: PgPool) {
        signup(&pool, SignupRequest {
            username: "alissa".to_string(),
            email:    "alissa@gmail.com".to_string(),
            password: "secret123".to_string(),
        }).await.unwrap();

        let login_response = login(&pool, "jwt_secret_test", LoginRequest {
            email:    "alissa@gmail.com".to_string(),
            password: "secret123".to_string(),
        }).await.unwrap();

        let token_data = jsonwebtoken::decode::<Claims>(
            &login_response.access_token,
            &jsonwebtoken::DecodingKey::from_secret("jwt_secret_test".as_bytes()),
            &jsonwebtoken::Validation::default(),
        ).unwrap();

        let user_id = uuid::Uuid::parse_str(&token_data.claims.sub).unwrap();
        let result = me(&pool, user_id).await;

        assert!(result.is_ok());
        let user = result.unwrap();
        assert_eq!(user.username, "alissa");
        assert_eq!(user.email, "alissa@gmail.com");
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn test_me_user_not_found(pool: PgPool) {
        let fake_id = uuid::Uuid::new_v4();
        let result = me(&pool, fake_id).await;
        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), AppError::NotFound(_)));
    }

}
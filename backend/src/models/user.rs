use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use time::OffsetDateTime;
use uuid::Uuid;

#[derive(Debug, Serialize, Deserialize, FromRow, Clone)]
pub struct User {
    pub id:            Uuid,
    pub username:      String,
    pub email:         String,
    pub password_hash: String,
    pub created_at:    OffsetDateTime,
    pub updated_at:    OffsetDateTime,
}
use time::OffsetDateTime;
use uuid::Uuid;

#[derive(Debug, Clone, sqlx::Type, serde::Serialize, serde::Deserialize, PartialEq)]
#[sqlx(type_name = "server_role", rename_all = "lowercase")]
pub enum ServerRole {
    Owner,
    Admin,
    Member,
}

#[derive(Debug, sqlx::FromRow)]
pub struct Server {
    pub id: Uuid,
    pub name: String,
    pub description: Option<String>,
    pub created_at: OffsetDateTime,
}

#[derive(Debug, sqlx::FromRow)]
pub struct ServerMember {
    pub server_id: Uuid,
    pub user_id: Uuid,
    pub role: ServerRole,
    pub joined_at: OffsetDateTime,
}
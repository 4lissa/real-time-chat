use sqlx::PgPool;
use uuid::Uuid;

use crate::dto::server::{CreateServerRequest, ServerResponse};
use crate::errors::AppError;
use crate::models::server::ServerRole;
use crate::repositories::server as server_repo;

pub async fn create_server(
    pool: &PgPool,
    dto: CreateServerRequest,
    owner_id: Uuid,
) -> Result<ServerResponse, AppError> {
    let server = server_repo::create(pool, &dto.name).await?;

    server_repo::add_member(pool, server.id, owner_id, &ServerRole::Owner).await?;

    Ok(ServerResponse {
        id: server.id,
        name: server.name,
        created_at: server.created_at,
    })
}
use sqlx::PgPool;
use uuid::Uuid;
use time::OffsetDateTime;

use crate::errors::AppError;
use crate::models::server::{ServerRole, Server, ServerMember, Invitation, Ban};

pub async fn create(
    pool: &PgPool,
    name: &str,
    description: Option<&str>,
) -> Result<Server, AppError> {
    sqlx::query_as!(
        Server,
        r#"
        INSERT INTO servers (id, name, description)
        VALUES ($1, $2, $3)
        RETURNING id, name, description, created_at
        "#,
        Uuid::new_v4(),
        name,
        description,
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

pub async fn find_by_user(pool: &PgPool, user_id: Uuid) -> Result<Vec<Server>, AppError> {
    sqlx::query_as!(
        Server,
        r#"
        SELECT s.id, s.name, s.description, s.created_at
        FROM servers s
        INNER JOIN server_members sm ON sm.server_id = s.id
        WHERE sm.user_id = $1
        ORDER BY s.created_at ASC
        "#,
        user_id
    )
    .fetch_all(pool)
    .await
    .map_err(|e| AppError::InternalError(e.to_string()))
}

pub async fn find_by_id(pool: &PgPool, server_id: Uuid) -> Result<Option<Server>, AppError> {
    sqlx::query_as!(
        Server,
        r#"
        SELECT id, name, description, created_at
        FROM servers
        WHERE id = $1
        "#,
        server_id
    )
    .fetch_optional(pool)
    .await
    .map_err(|e| AppError::InternalError(e.to_string()))
}

pub async fn get_member(
    pool: &PgPool,
    server_id: Uuid,
    user_id: Uuid,
) -> Result<Option<ServerMember>, AppError> {
    sqlx::query_as!(
        ServerMember,
        r#"
        SELECT server_id, user_id, role as "role: ServerRole", joined_at
        FROM server_members
        WHERE server_id = $1 AND user_id = $2
        "#,
        server_id,
        user_id
    )
    .fetch_optional(pool)
    .await
    .map_err(|e| AppError::InternalError(e.to_string()))
}

pub async fn count_members(pool: &PgPool, server_id: Uuid) -> Result<i64, AppError> {
    let row = sqlx::query!(
        r#"
        SELECT COUNT(*) as count
        FROM server_members
        WHERE server_id = $1
        "#,
        server_id
    )
    .fetch_one(pool)
    .await
    .map_err(|e| AppError::InternalError(e.to_string()))?;

    Ok(row.count.unwrap_or(0))
}

pub async fn update(
    pool: &PgPool,
    server_id: Uuid,
    name: &str,
    description: Option<&str>,
) -> Result<Server, AppError> {
    sqlx::query_as!(
        Server,
        r#"
        UPDATE servers
        SET name = $1, description = $2
        WHERE id = $3
        RETURNING id, name, description, created_at
        "#,
        name,
        description,
        server_id,
    )
    .fetch_one(pool)
    .await
    .map_err(|e| AppError::InternalError(e.to_string()))
}

pub async fn delete(pool: &PgPool, server_id: Uuid) -> Result<(), AppError> {
    sqlx::query!(
        r#"
        DELETE FROM servers
        WHERE id = $1
        "#,
        server_id,
    )
    .execute(pool)
    .await
    .map_err(|e| AppError::InternalError(e.to_string()))?;
    Ok(())
}

pub async fn create_invitation(
    pool: &PgPool,
    server_id: Uuid,
    created_by: Uuid,
) -> Result<Invitation, AppError> {
    let expires_at = OffsetDateTime::now_utc() + time::Duration::days(7);
    let raw = Uuid::new_v4().to_string().replace("-", "");
    let code = raw[..8].to_uppercase();

    sqlx::query_as!(
        Invitation,
        r#"
        INSERT INTO invitations (id, server_id, code, created_by, expires_at)
        VALUES ($1, $2, $3, $4, $5)
        RETURNING id, server_id, code, created_by, expires_at, created_at
        "#,
        Uuid::new_v4(),
        server_id,
        code,
        created_by,
        expires_at,
    )
    .fetch_one(pool)
    .await
    .map_err(|e| AppError::InternalError(e.to_string()))
}

pub async fn find_invitation_by_code(
    pool: &PgPool,
    code: &str,
) -> Result<Option<Invitation>, AppError> {
    sqlx::query_as!(
        Invitation,
        r#"
        SELECT id, server_id, code, created_by, expires_at, created_at
        FROM invitations
        WHERE code = $1
        "#,
        code
    )
    .fetch_optional(pool)
    .await
    .map_err(|e| AppError::InternalError(e.to_string()))
}

pub async fn remove_member(
    pool: &PgPool,
    server_id: Uuid,
    user_id: Uuid,
) -> Result<(), AppError> {
    sqlx::query!(
        r#"
        DELETE FROM server_members
        WHERE server_id = $1 AND user_id = $2
        "#,
        server_id,
        user_id,
    )
    .execute(pool)
    .await
    .map_err(|e| AppError::InternalError(e.to_string()))?;
    Ok(())
}

pub async fn find_members(
    pool: &PgPool,
    server_id: Uuid,
) -> Result<Vec<(Uuid, Uuid, String, ServerRole, OffsetDateTime)>, AppError> {
    sqlx::query!(
        r#"
        SELECT sm.server_id, sm.user_id, u.username, sm.role as "role: ServerRole", sm.joined_at
        FROM server_members sm
        INNER JOIN users u ON u.id = sm.user_id
        WHERE sm.server_id = $1
        ORDER BY sm.joined_at ASC
        "#,
        server_id
    )
    .fetch_all(pool)
    .await
    .map(|rows| rows.into_iter().map(|r| (
        r.server_id,
        r.user_id,
        r.username,
        r.role,
        r.joined_at,
    )).collect())
    .map_err(|e| AppError::InternalError(e.to_string()))
}

pub async fn update_member(
    pool: &PgPool,
    server_id: Uuid,
    user_id: Uuid,
    role: &ServerRole,
) -> Result<(), AppError> {
    sqlx::query!(
        r#"
        UPDATE server_members
        SET role = $1
        WHERE server_id = $2 AND user_id = $3
        "#,
        role as &ServerRole,
        server_id,
        user_id,
    )
    .execute(pool)
    .await
    .map_err(|e| AppError::InternalError(e.to_string()))?;
    Ok(())
}

pub async fn ban_member(
    pool: &PgPool,
    server_id: Uuid,
    user_id: Uuid,
    banned_by: Uuid,
    reason: Option<&str>,
    expires_at: Option<OffsetDateTime>,
) -> Result<Ban, AppError> {
    sqlx::query_as!(
        Ban,
        r#"
        INSERT INTO server_bans (id, server_id, user_id, banned_by, reason, expires_at)
        VALUES ($1, $2, $3, $4, $5, $6)
        RETURNING id, server_id, user_id, banned_by, reason, expires_at, created_at
        "#,
        Uuid::new_v4(),
        server_id,
        user_id,
        banned_by,
        reason,
        expires_at,
    )
    .fetch_one(pool)
    .await
    .map_err(|e| AppError::InternalError(e.to_string()))
}

pub async fn get_active_ban(
    pool: &PgPool,
    server_id: Uuid,
    user_id: Uuid,
) -> Result<Option<Ban>, AppError> {
    sqlx::query_as!(
        Ban,
        r#"
        SELECT id, server_id, user_id, banned_by, reason, expires_at, created_at
        FROM server_bans
        WHERE server_id = $1 AND user_id = $2
        AND (expires_at IS NULL OR expires_at > NOW())
        "#,
        server_id,
        user_id,
    )
    .fetch_optional(pool)
    .await
    .map_err(|e| AppError::InternalError(e.to_string()))
}

pub async fn find_bans(
    pool: &PgPool,
    server_id: Uuid,
) -> Result<Vec<(Ban, String)>, AppError> {
    sqlx::query!(
        r#"
        SELECT b.id, b.server_id, b.user_id, b.banned_by, b.reason, b.expires_at, b.created_at, u.username
        FROM server_bans b
        INNER JOIN users u ON u.id = b.user_id
        WHERE b.server_id = $1
        AND (b.expires_at IS NULL OR b.expires_at > NOW())
        ORDER BY b.created_at DESC
        "#,
        server_id,
    )
    .fetch_all(pool)
    .await
    .map(|rows| rows.into_iter().map(|r| (
        Ban {
            id: r.id,
            server_id: r.server_id,
            user_id: r.user_id,
            banned_by: r.banned_by,
            reason: r.reason,
            expires_at: r.expires_at,
            created_at: r.created_at,
        },
        r.username,
    )).collect())
    .map_err(|e| AppError::InternalError(e.to_string()))
}

pub async fn unban_member(
    pool: &PgPool,
    server_id: Uuid,
    user_id: Uuid,
) -> Result<(), AppError> {
    sqlx::query!(
        r#"
        DELETE FROM server_bans
        WHERE server_id = $1 AND user_id = $2
        "#,
        server_id,
        user_id,
    )
    .execute(pool)
    .await
    .map_err(|e| AppError::InternalError(e.to_string()))?;
    Ok(())
}
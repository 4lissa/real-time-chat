use sqlx::PgPool;
use uuid::Uuid;
use time::OffsetDateTime;

use crate::dto::server::{CreateServerRequest, UpdateServerRequest, ServerResponse, ServerDetailResponse, InvitationResponse, MemberResponse};
use crate::errors::AppError;
use crate::models::server::ServerRole;
use crate::repositories::server as server_repo;
use crate::permissions;

pub async fn create_server(
    pool: &PgPool,
    dto: CreateServerRequest,
    owner_id: Uuid,
) -> Result<ServerResponse, AppError> {
    let server = server_repo::create(pool, &dto.name, dto.description.as_deref()).await?;
    server_repo::add_member(pool, server.id, owner_id, &ServerRole::Owner).await?;

    Ok(ServerResponse {
        id: server.id,
        name: server.name,
        created_at: server.created_at,
    })
}

pub async fn list_servers(
    pool: &PgPool,
    user_id: Uuid,
) -> Result<Vec<ServerResponse>, AppError> {
    let servers = server_repo::find_by_user(pool, user_id).await?;

    Ok(servers
        .into_iter()
        .map(|s| ServerResponse {
            id: s.id,
            name: s.name,
            created_at: s.created_at,
        })
        .collect())
}

pub async fn get_server(
    pool: &PgPool,
    server_id: Uuid,
    user_id: Uuid,
) -> Result<ServerDetailResponse, AppError> {
    let server = server_repo::find_by_id(pool, server_id)
        .await?
        .ok_or_else(|| AppError::NotFound("Server not found".to_string()))?;

    let _member = server_repo::get_member(pool, server_id, user_id)
        .await?
        .ok_or_else(|| AppError::Forbidden("You are not a member of this server".to_string()))?;

    let member_count = server_repo::count_members(pool, server_id).await?;

    Ok(ServerDetailResponse {
        id: server.id,
        name: server.name,
        description: server.description,
        member_count,
        created_at: server.created_at,
    })
}

pub async fn update_server(
    pool: &PgPool,
    server_id: Uuid,
    dto: UpdateServerRequest,
    user_id: Uuid,
) -> Result<ServerResponse, AppError> {
    server_repo::find_by_id(pool, server_id)
        .await?
        .ok_or_else(|| AppError::NotFound("Server not found".to_string()))?;

    let member = server_repo::get_member(pool, server_id, user_id)
        .await?
        .ok_or_else(|| AppError::Forbidden("You are not a member of this server".to_string()))?;

    if !permissions::can_update_server(&member.role) {
        return Err(AppError::Forbidden("Only the owner can update the server".to_string()));
    }

    let updated = server_repo::update(pool, server_id, &dto.name, dto.description.as_deref()).await?;

    Ok(ServerResponse {
        id: updated.id,
        name: updated.name,
        created_at: updated.created_at,
    })
}

pub async fn delete_server(
    pool: &PgPool,
    server_id: Uuid,
    user_id: Uuid,
) -> Result<(), AppError> {
    server_repo::find_by_id(pool, server_id)
        .await?
        .ok_or_else(|| AppError::NotFound("Server not found".to_string()))?;

    let member = server_repo::get_member(pool, server_id, user_id)
        .await?
        .ok_or_else(|| AppError::Forbidden("You are not a member of this server".to_string()))?;

    if !permissions::can_delete_server(&member.role) {
        return Err(AppError::Forbidden("Only the owner can delete the server".to_string()));
    }

    server_repo::delete(pool, server_id).await
}

pub async fn create_invitation(
    pool: &PgPool,
    server_id: Uuid,
    user_id: Uuid,
) -> Result<InvitationResponse, AppError> {
    let member = server_repo::get_member(pool, server_id, user_id)
        .await?
        .ok_or_else(|| AppError::Forbidden("You are not a member of this server".to_string()))?;

    if !permissions::can_create_invitation(&member.role) {
        return Err(AppError::Forbidden("Only admins and owners can create invitations".to_string()));
    }

    let invitation = server_repo::create_invitation(pool, server_id, user_id).await?;

    Ok(InvitationResponse {
        code: invitation.code,
        server_id: invitation.server_id,
        expires_at: invitation.expires_at,
    })
}

pub async fn join_server(
    pool: &PgPool,
    server_id: Uuid,
    user_id: Uuid,
    code: &str,
) -> Result<MemberResponse, AppError> {
    server_repo::find_by_id(pool, server_id)
        .await?
        .ok_or_else(|| AppError::NotFound("Server not found".to_string()))?;

    let invitation = server_repo::find_invitation_by_code(pool, code)
        .await?
        .ok_or_else(|| AppError::NotFound("Invitation not found".to_string()))?;

    if invitation.server_id != server_id {
        return Err(AppError::BadRequest("Invitation does not belong to this server".to_string()));
    }

    if invitation.expires_at < OffsetDateTime::now_utc() {
        return Err(AppError::BadRequest("Invitation has expired".to_string()));
    }

    if server_repo::get_member(pool, server_id, user_id).await?.is_some() {
        return Err(AppError::Conflict("Already a member of this server".to_string()));
    }

    server_repo::add_member(pool, server_id, user_id, &ServerRole::Member).await?;

    let member = server_repo::get_member(pool, server_id, user_id)
        .await?
        .ok_or_else(|| AppError::InternalError("Failed to retrieve member after insert".to_string()))?;

    Ok(MemberResponse {
        server_id: member.server_id,
        user_id: member.user_id,
        role: format!("{:?}", member.role).to_lowercase(),
        joined_at: member.joined_at,
    })
}

pub async fn leave_server(
    pool: &PgPool,
    server_id: Uuid,
    user_id: Uuid,
) -> Result<(), AppError> {
    server_repo::find_by_id(pool, server_id)
        .await?
        .ok_or_else(|| AppError::NotFound("Server not found".to_string()))?;

    let member = server_repo::get_member(pool, server_id, user_id)
        .await?
        .ok_or_else(|| AppError::Forbidden("You are not a member of this server".to_string()))?;

    if member.role == ServerRole::Owner {
        return Err(AppError::Forbidden("An owner cannot leave their own server".to_string()));
    }

    server_repo::remove_member(pool, server_id, user_id).await
}

pub async fn list_members(
    pool: &PgPool,
    server_id: Uuid,
    user_id: Uuid,
) -> Result<Vec<MemberResponse>, AppError> {
    server_repo::find_by_id(pool, server_id)
        .await?
        .ok_or_else(|| AppError::NotFound("Server not found".to_string()))?;

    let member = server_repo::get_member(pool, server_id, user_id)
        .await?
        .ok_or_else(|| AppError::Forbidden("You are not a member of this server".to_string()))?;

    if !permissions::can_view_members(&member.role) {
        return Err(AppError::Forbidden("You do not have permission to view members".to_string()));
    }

    let members = server_repo::find_members(pool, server_id).await?;

    Ok(members
        .into_iter()
        .map(|m| MemberResponse {
            server_id: m.server_id,
            user_id: m.user_id,
            role: format!("{:?}", m.role).to_lowercase(),
            joined_at: m.joined_at,
        })
        .collect())
}

pub async fn update_member(
    pool: &PgPool,
    server_id: Uuid,
    user_id: Uuid,
    target_user_id: Uuid,
    role: &str,
) -> Result<MemberResponse, AppError> {
    server_repo::find_by_id(pool, server_id)
        .await?
        .ok_or_else(|| AppError::NotFound("Server not found".to_string()))?;

    let member = server_repo::get_member(pool, server_id, user_id)
        .await?
        .ok_or_else(|| AppError::Forbidden("You are not a member of this server".to_string()))?;

    if !permissions::can_manage_roles(&member.role) {
        return Err(AppError::Forbidden("Only the owner can manage roles".to_string()));
    }

    let target = server_repo::get_member(pool, server_id, target_user_id)
        .await?
        .ok_or_else(|| AppError::NotFound("Target member not found".to_string()))?;

    if target.role == ServerRole::Owner {
        return Err(AppError::Forbidden("Cannot change the role of the owner".to_string()));
    }

    let new_role = match role {
        "admin" => ServerRole::Admin,
        "member" => ServerRole::Member,
        _ => return Err(AppError::BadRequest("Invalid role, must be 'admin' or 'member'".to_string())),
    };

    server_repo::update_member(pool, server_id, target_user_id, &new_role).await?;

    let updated = server_repo::get_member(pool, server_id, target_user_id)
        .await?
        .ok_or_else(|| AppError::InternalError("Failed to retrieve member after update".to_string()))?;

    Ok(MemberResponse {
        server_id: updated.server_id,
        user_id: updated.user_id,
        role: format!("{:?}", updated.role).to_lowercase(),
        joined_at: updated.joined_at,
    })
}

pub async fn transfer_ownership(
    pool: &PgPool,
    server_id: Uuid,
    user_id: Uuid,
    target_user_id: Uuid,
) -> Result<MemberResponse, AppError> {
    server_repo::find_by_id(pool, server_id)
        .await?
        .ok_or_else(|| AppError::NotFound("Server not found".to_string()))?;

    let member = server_repo::get_member(pool, server_id, user_id)
        .await?
        .ok_or_else(|| AppError::Forbidden("You are not a member of this server".to_string()))?;

    if !permissions::can_transfer_ownership(&member.role) {
        return Err(AppError::Forbidden("Only the owner can transfer ownership".to_string()));
    }

    if user_id == target_user_id {
        return Err(AppError::BadRequest("Cannot transfer ownership to yourself".to_string()));
    }

    server_repo::get_member(pool, server_id, target_user_id)
        .await?
        .ok_or_else(|| AppError::NotFound("Target member not found".to_string()))?;

    server_repo::update_member(pool, server_id, user_id, &ServerRole::Admin).await?;
    server_repo::update_member(pool, server_id, target_user_id, &ServerRole::Owner).await?;

    let new_owner = server_repo::get_member(pool, server_id, target_user_id)
        .await?
        .ok_or_else(|| AppError::InternalError("Failed to retrieve new owner after transfer".to_string()))?;

    Ok(MemberResponse {
        server_id: new_owner.server_id,
        user_id: new_owner.user_id,
        role: format!("{:?}", new_owner.role).to_lowercase(),
        joined_at: new_owner.joined_at,
    })
}
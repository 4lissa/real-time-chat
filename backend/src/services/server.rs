use sqlx::PgPool;
use uuid::Uuid;
use time::OffsetDateTime;

use crate::dto::server::{CreateServerRequest, UpdateServerRequest, ServerResponse, ServerDetailResponse, InvitationResponse, MemberResponse, MemberDetailResponse, BanResponse};
use crate::errors::AppError;
use crate::models::server::ServerRole;
use crate::repositories::server as server_repo;
use crate::repositories::channel as channel_repo;
use crate::permissions;

// Create server

pub async fn create_server(
    pool: &PgPool,
    dto: CreateServerRequest,
    owner_id: Uuid,
) -> Result<ServerResponse, AppError> {
    let server = server_repo::create(pool, &dto.name, dto.description.as_deref()).await?;
    server_repo::add_member(pool, server.id, owner_id, &ServerRole::Owner).await?;
    channel_repo::create(pool, server.id, "général").await?;

    Ok(ServerResponse {
        id: server.id,
        name: server.name,
        created_at: server.created_at,
    })
}

// List servers of a user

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

// Get server details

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

// Update server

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

// Delete server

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

// Create invitation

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

// Join server

pub async fn join_server(
    pool: &PgPool,
    user_id: Uuid,
    code: &str,
) -> Result<ServerResponse, AppError> {
    let invitation = server_repo::find_invitation_by_code(pool, code)
        .await?
        .ok_or_else(|| AppError::NotFound("Invitation not found".to_string()))?;

    if invitation.expires_at < OffsetDateTime::now_utc() {
        return Err(AppError::BadRequest("Invitation has expired".to_string()));
    }

    let server_id = invitation.server_id;

    if server_repo::get_member(pool, server_id, user_id).await?.is_some() {
        return Err(AppError::Conflict("Already a member of this server".to_string()));
    }

    if server_repo::get_active_ban(pool, server_id, user_id).await?.is_some() {
        return Err(AppError::Forbidden("You are banned from this server".to_string()));
    }

    server_repo::add_member(pool, server_id, user_id, &ServerRole::Member).await?;

    let server = server_repo::find_by_id(pool, server_id)
        .await?
        .ok_or_else(|| AppError::InternalError("Server not found after join".to_string()))?;

    Ok(ServerResponse {
        id: server.id,
        name: server.name,
        created_at: server.created_at,
    })
}

// Leave server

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

// List members of a server

pub async fn list_members(
    pool: &PgPool,
    server_id: Uuid,
    user_id: Uuid,
) -> Result<Vec<MemberDetailResponse>, AppError> {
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
        .map(|(server_id, user_id, username, role, joined_at)| MemberDetailResponse {
            server_id,
            user_id,
            username,
            role: format!("{:?}", role).to_lowercase(),
            joined_at,
        })
        .collect())
}

// Update member role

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

// Transfer ownership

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

// Kick member

pub async fn kick_member(
    pool: &PgPool,
    server_id: Uuid,
    actor_id: Uuid,
    target_id: Uuid,
) -> Result<(), AppError> {
    server_repo::find_by_id(pool, server_id)
        .await?
        .ok_or_else(|| AppError::NotFound("Server not found".to_string()))?;

    if actor_id == target_id {
        return Err(AppError::BadRequest("You cannot kick yourself".to_string()));
    }

    let actor = server_repo::get_member(pool, server_id, actor_id)
        .await?
        .ok_or_else(|| AppError::Forbidden("You are not a member of this server".to_string()))?;

    if !permissions::can_kick(&actor.role) {
        return Err(AppError::Forbidden("Only admins and owners can kick members".to_string()));
    }

    let target = server_repo::get_member(pool, server_id, target_id)
        .await?
        .ok_or_else(|| AppError::NotFound("Target member not found".to_string()))?;

    if target.role == ServerRole::Owner {
        return Err(AppError::Forbidden("Cannot kick the owner".to_string()));
    }

    if target.role == ServerRole::Admin && actor.role != ServerRole::Owner {
        return Err(AppError::Forbidden("Only the owner can kick an admin".to_string()));
    }

    server_repo::remove_member(pool, server_id, target_id).await
}

// Ban member

pub async fn ban_member(
    pool: &PgPool,
    server_id: Uuid,
    actor_id: Uuid,
    target_id: Uuid,
    reason: Option<String>,
    duration_days: Option<u32>,
) -> Result<BanResponse, AppError> {
    server_repo::find_by_id(pool, server_id)
        .await?
        .ok_or_else(|| AppError::NotFound("Server not found".to_string()))?;

    if actor_id == target_id {
        return Err(AppError::BadRequest("You cannot ban yourself".to_string()));
    }

    let actor = server_repo::get_member(pool, server_id, actor_id)
        .await?
        .ok_or_else(|| AppError::Forbidden("You are not a member of this server".to_string()))?;

    if !permissions::can_kick(&actor.role) {
        return Err(AppError::Forbidden("Only admins and owners can ban members".to_string()));
    }

    let target = server_repo::get_member(pool, server_id, target_id)
        .await?
        .ok_or_else(|| AppError::NotFound("Target member not found".to_string()))?;

    if target.role == ServerRole::Owner {
        return Err(AppError::Forbidden("Cannot ban the owner".to_string()));
    }

    if target.role == ServerRole::Admin && actor.role != ServerRole::Owner {
        return Err(AppError::Forbidden("Only the owner can ban an admin".to_string()));
    }

    if server_repo::get_active_ban(pool, server_id, target_id).await?.is_some() {
        return Err(AppError::Conflict("This member is already banned".to_string()));
    }

    let expires_at = duration_days
        .map(|d| OffsetDateTime::now_utc() + time::Duration::days(d as i64));

    let ban = server_repo::ban_member(
        pool,
        server_id,
        target_id,
        actor_id,
        reason.as_deref(),
        expires_at,
    ).await?;

    let username = sqlx::query_scalar!("SELECT username FROM users WHERE id = $1", target_id)
        .fetch_one(pool)
        .await
        .map_err(|e| AppError::InternalError(e.to_string()))?;

    server_repo::remove_member(pool, server_id, target_id).await?;

    Ok(BanResponse {
        server_id: ban.server_id,
        user_id: ban.user_id,
        username,
        reason: ban.reason,
        expires_at: ban.expires_at,
        created_at: ban.created_at,
    })
}

pub async fn list_bans(
    pool: &PgPool,
    server_id: Uuid,
    actor_id: Uuid,
) -> Result<Vec<BanResponse>, AppError> {
    server_repo::find_by_id(pool, server_id)
        .await?
        .ok_or_else(|| AppError::NotFound("Server not found".to_string()))?;

    let actor = server_repo::get_member(pool, server_id, actor_id)
        .await?
        .ok_or_else(|| AppError::Forbidden("You are not a member of this server".to_string()))?;

    if !permissions::can_kick(&actor.role) {
        return Err(AppError::Forbidden("Only admins and owners can view bans".to_string()));
    }

    let bans = server_repo::find_bans(pool, server_id).await?;

    Ok(bans.into_iter().map(|(ban, username)| BanResponse {
        server_id: ban.server_id,
        user_id: ban.user_id,
        username,
        reason: ban.reason,
        expires_at: ban.expires_at,
        created_at: ban.created_at,
    }).collect())
}

pub async fn unban_member(
    pool: &PgPool,
    server_id: Uuid,
    actor_id: Uuid,
    target_id: Uuid,
) -> Result<(), AppError> {
    server_repo::find_by_id(pool, server_id)
        .await?
        .ok_or_else(|| AppError::NotFound("Server not found".to_string()))?;

    let actor = server_repo::get_member(pool, server_id, actor_id)
        .await?
        .ok_or_else(|| AppError::Forbidden("You are not a member of this server".to_string()))?;

    if !permissions::can_kick(&actor.role) {
        return Err(AppError::Forbidden("Only admins and owners can unban members".to_string()));
    }

    server_repo::get_active_ban(pool, server_id, target_id)
        .await?
        .ok_or_else(|| AppError::NotFound("No active ban found for this user".to_string()))?;

    server_repo::unban_member(pool, server_id, target_id).await
}

// Tests unitaires

#[cfg(test)]
mod tests {
    use super::*;
    use sqlx::PgPool;
    use crate::dto::server::CreateServerRequest;

    async fn create_user(pool: &PgPool, email: &str) -> Uuid {
        let password_hash = bcrypt::hash("secret123", bcrypt::DEFAULT_COST).unwrap();
        sqlx::query!(
            "INSERT INTO users (id, username, email, password_hash) VALUES ($1, $2, $3, $4)",
            Uuid::new_v4(),
            email.split('@').next().unwrap(),
            email,
            password_hash,
        )
        .execute(pool)
        .await
        .unwrap();

        sqlx::query!("SELECT id FROM users WHERE email = $1", email)
            .fetch_one(pool)
            .await
            .unwrap()
            .id
    }

    // Create server tests

    #[sqlx::test(migrations = "./migrations")]
    async fn test_create_server_success(pool: PgPool) {
        let owner_id = create_user(&pool, "owner@test.com").await;

        let dto = CreateServerRequest {
            name: "Test Server".to_string(),
            description: Some("Serveur de test".to_string()),
        };

        let result = create_server(&pool, dto, owner_id).await;
        assert!(result.is_ok());
        assert_eq!(result.unwrap().name, "Test Server");
    }

    // List servers tests

    #[sqlx::test(migrations = "./migrations")]
    async fn test_list_servers_success(pool: PgPool) {
        let owner_id = create_user(&pool, "owner@test.com").await;

        create_server(&pool, CreateServerRequest {
            name: "Server 1".to_string(),
            description: None,
        }, owner_id).await.unwrap();

        create_server(&pool, CreateServerRequest {
            name: "Server 2".to_string(),
            description: None,
        }, owner_id).await.unwrap();

        let result = list_servers(&pool, owner_id).await;
        assert!(result.is_ok());
        assert_eq!(result.unwrap().len(), 2);
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn test_list_servers_empty(pool: PgPool) {
        let owner_id = create_user(&pool, "owner@test.com").await;

        let result = list_servers(&pool, owner_id).await;
        assert!(result.is_ok());
        assert_eq!(result.unwrap().len(), 0);
    }

    // Server details tests

    #[sqlx::test(migrations = "./migrations")]
    async fn test_get_server_success(pool: PgPool) {
        let owner_id = create_user(&pool, "owner@test.com").await;

        let server = create_server(&pool, CreateServerRequest {
            name: "Test Server".to_string(),
            description: Some("Description".to_string()),
        }, owner_id).await.unwrap();

        let result = get_server(&pool, server.id, owner_id).await;
        assert!(result.is_ok());

        let detail = result.unwrap();
        assert_eq!(detail.name, "Test Server");
        assert_eq!(detail.description, Some("Description".to_string()));
        assert_eq!(detail.member_count, 1);
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn test_get_server_not_found(pool: PgPool) {
        let owner_id = create_user(&pool, "owner@test.com").await;
        let fake_id = Uuid::new_v4();

        let result = get_server(&pool, fake_id, owner_id).await;
        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), AppError::NotFound(_)));
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn test_get_server_not_member(pool: PgPool) {
        let owner_id = create_user(&pool, "owner@test.com").await;
        let other_id = create_user(&pool, "other@test.com").await;

        let server = create_server(&pool, CreateServerRequest {
            name: "Test Server".to_string(),
            description: None,
        }, owner_id).await.unwrap();

        let result = get_server(&pool, server.id, other_id).await;
        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), AppError::Forbidden(_)));
    }

    // Update server tests

    #[sqlx::test(migrations = "./migrations")]
    async fn test_update_server_success(pool: PgPool) {
        let owner_id = create_user(&pool, "owner@test.com").await;

        let server = create_server(&pool, CreateServerRequest {
            name: "Test Server".to_string(),
            description: None,
        }, owner_id).await.unwrap();

        let result = update_server(&pool, server.id, UpdateServerRequest {
            name: "Updated Server".to_string(),
            description: Some("Nouvelle description".to_string()),
        }, owner_id).await;

        assert!(result.is_ok());
        let updated = result.unwrap();
        assert_eq!(updated.name, "Updated Server");
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn test_update_server_not_owner(pool: PgPool) {
        let owner_id = create_user(&pool, "owner@test.com").await;
        let member_id = create_user(&pool, "member@test.com").await;

        let server = create_server(&pool, CreateServerRequest {
            name: "Test Server".to_string(),
            description: None,
        }, owner_id).await.unwrap();

        let invitation = create_invitation(&pool, server.id, owner_id).await.unwrap();
        join_server(&pool, member_id, &invitation.code).await.unwrap();

        let result = update_server(&pool, server.id, UpdateServerRequest {
            name: "Nouveau Server".to_string(),
            description: None,
        }, member_id).await;

        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), AppError::Forbidden(_)));
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn test_update_server_not_found(pool: PgPool) {
        let owner_id = create_user(&pool, "owner@test.com").await;
        let fake_id = Uuid::new_v4();

        let result = update_server(&pool, fake_id, UpdateServerRequest {
            name: "Updated Server".to_string(),
            description: None,
        }, owner_id).await;

        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), AppError::NotFound(_)));
    }

    // Delete server tests

    #[sqlx::test(migrations = "./migrations")]
    async fn test_delete_server_success(pool: PgPool) {
        let owner_id = create_user(&pool, "owner@test.com").await;

        let server = create_server(&pool, CreateServerRequest {
            name: "Test Server".to_string(),
            description: None,
        }, owner_id).await.unwrap();

        let result = delete_server(&pool, server.id, owner_id).await;
        assert!(result.is_ok());

        let servers = list_servers(&pool, owner_id).await.unwrap();
        assert_eq!(servers.len(), 0);
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn test_delete_server_not_owner(pool: PgPool) {
        let owner_id = create_user(&pool, "owner@test.com").await;
        let member_id = create_user(&pool, "member@test.com").await;

        let server = create_server(&pool, CreateServerRequest {
            name: "Test Server".to_string(),
            description: None,
        }, owner_id).await.unwrap();

        let invitation = create_invitation(&pool, server.id, owner_id).await.unwrap();
        join_server(&pool, member_id, &invitation.code).await.unwrap();

        let result = delete_server(&pool, server.id, member_id).await;
        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), AppError::Forbidden(_)));
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn test_delete_server_not_found(pool: PgPool) {
        let owner_id = create_user(&pool, "owner@test.com").await;
        let fake_id = Uuid::new_v4();

        let result = delete_server(&pool, fake_id, owner_id).await;
        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), AppError::NotFound(_)));
    }

    // Create invitation tests

    #[sqlx::test(migrations = "./migrations")]
    async fn test_create_invitation_success(pool: PgPool) {
        let owner_id = create_user(&pool, "owner@test.com").await;

        let server = create_server(&pool, CreateServerRequest {
            name: "Test Server".to_string(),
            description: None,
        }, owner_id).await.unwrap();

        let result = create_invitation(&pool, server.id, owner_id).await;
        assert!(result.is_ok());

        let invitation = result.unwrap();
        assert!(!invitation.code.is_empty());
        assert_eq!(invitation.server_id, server.id);
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn test_create_invitation_not_member(pool: PgPool) {
        let owner_id = create_user(&pool, "owner@test.com").await;
        let other_id = create_user(&pool, "other@test.com").await;

        let server = create_server(&pool, CreateServerRequest {
            name: "Test Server".to_string(),
            description: None,
        }, owner_id).await.unwrap();

        let result = create_invitation(&pool, server.id, other_id).await;
        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), AppError::Forbidden(_)));
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn test_create_invitation_member_forbidden(pool: PgPool) {
        let owner_id = create_user(&pool, "owner@test.com").await;
        let member_id = create_user(&pool, "member@test.com").await;

        let server = create_server(&pool, CreateServerRequest {
            name: "Test Server".to_string(),
            description: None,
        }, owner_id).await.unwrap();

        let invitation = create_invitation(&pool, server.id, owner_id).await.unwrap();
        join_server(&pool, member_id, &invitation.code).await.unwrap();

        let result = create_invitation(&pool, server.id, member_id).await;
        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), AppError::Forbidden(_)));
    }

    // Join server tests

    #[sqlx::test(migrations = "./migrations")]
    async fn test_join_server_success(pool: PgPool) {
        let owner_id = create_user(&pool, "owner@test.com").await;
        let member_id = create_user(&pool, "member@test.com").await;

        let server = create_server(&pool, CreateServerRequest {
            name: "Test Server".to_string(),
            description: None,
        }, owner_id).await.unwrap();

        let invitation = create_invitation(&pool, server.id, owner_id).await.unwrap();
        let result = join_server(&pool, member_id, &invitation.code).await;

        assert!(result.is_ok());
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn test_join_server_already_member(pool: PgPool) {
        let owner_id = create_user(&pool, "owner@test.com").await;
        let member_id = create_user(&pool, "member@test.com").await;

        let server = create_server(&pool, CreateServerRequest {
            name: "Test Server".to_string(),
            description: None,
        }, owner_id).await.unwrap();

        let invitation = create_invitation(&pool, server.id, owner_id).await.unwrap();
        join_server(&pool, member_id, &invitation.code).await.unwrap();

        let invitation2 = create_invitation(&pool, server.id, owner_id).await.unwrap();
        let result = join_server(&pool, member_id, &invitation2.code).await;

        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), AppError::Conflict(_)));
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn test_join_server_invalid_code(pool: PgPool) {
        let owner_id = create_user(&pool, "owner@test.com").await;
        let other_id = create_user(&pool, "other@test.com").await;

        let server = create_server(&pool, CreateServerRequest {
            name: "Test Server".to_string(),
            description: None,
        }, owner_id).await.unwrap();

        let result = join_server(&pool, other_id, "INVALID1").await;
        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), AppError::NotFound(_)));
    }

    // Leave server tests

    #[sqlx::test(migrations = "./migrations")]
    async fn test_leave_server_success(pool: PgPool) {
        let owner_id = create_user(&pool, "owner@test.com").await;
        let member_id = create_user(&pool, "member@test.com").await;

        let server = create_server(&pool, CreateServerRequest {
            name: "Test Server".to_string(),
            description: None,
        }, owner_id).await.unwrap();

        let invitation = create_invitation(&pool, server.id, owner_id).await.unwrap();
        join_server(&pool, member_id, &invitation.code).await.unwrap();

        let result = leave_server(&pool, server.id, member_id).await;
        assert!(result.is_ok());

        let members = list_members(&pool, server.id, owner_id).await.unwrap();
        assert_eq!(members.len(), 1);
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn test_leave_server_owner_forbidden(pool: PgPool) {
        let owner_id = create_user(&pool, "owner@test.com").await;

        let server = create_server(&pool, CreateServerRequest {
            name: "Test Server".to_string(),
            description: None,
        }, owner_id).await.unwrap();

        let result = leave_server(&pool, server.id, owner_id).await;
        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), AppError::Forbidden(_)));
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn test_leave_server_not_member(pool: PgPool) {
        let owner_id = create_user(&pool, "owner@test.com").await;
        let other_id = create_user(&pool, "other@test.com").await;

        let server = create_server(&pool, CreateServerRequest {
            name: "Test Server".to_string(),
            description: None,
        }, owner_id).await.unwrap();

        let result = leave_server(&pool, server.id, other_id).await;
        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), AppError::Forbidden(_)));
    }

    // List members tests

    #[sqlx::test(migrations = "./migrations")]
    async fn test_list_members_success(pool: PgPool) {
        let owner_id = create_user(&pool, "owner@test.com").await;
        let member_id = create_user(&pool, "member@test.com").await;

        let server = create_server(&pool, CreateServerRequest {
            name: "Test Server".to_string(),
            description: None,
        }, owner_id).await.unwrap();

        let invitation = create_invitation(&pool, server.id, owner_id).await.unwrap();
        join_server(&pool, member_id, &invitation.code).await.unwrap();

        let result = list_members(&pool, server.id, owner_id).await;
        assert!(result.is_ok());
        assert_eq!(result.unwrap().len(), 2);
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn test_list_members_not_member(pool: PgPool) {
        let owner_id = create_user(&pool, "owner@test.com").await;
        let other_id = create_user(&pool, "other@test.com").await;

        let server = create_server(&pool, CreateServerRequest {
            name: "Test Server".to_string(),
            description: None,
        }, owner_id).await.unwrap();

        let result = list_members(&pool, server.id, other_id).await;
        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), AppError::Forbidden(_)));
    }

    // Update member tests

    #[sqlx::test(migrations = "./migrations")]
    async fn test_update_member_success(pool: PgPool) {
        let owner_id = create_user(&pool, "owner@test.com").await;
        let member_id = create_user(&pool, "member@test.com").await;

        let server = create_server(&pool, CreateServerRequest {
            name: "Test Server".to_string(),
            description: None,
        }, owner_id).await.unwrap();

        let invitation = create_invitation(&pool, server.id, owner_id).await.unwrap();
        join_server(&pool, member_id, &invitation.code).await.unwrap();

        let result = update_member(&pool, server.id, owner_id, member_id, "admin").await;
        assert!(result.is_ok());
        assert_eq!(result.unwrap().role, "admin");
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn test_update_member_invalid_role(pool: PgPool) {
        let owner_id = create_user(&pool, "owner@test.com").await;
        let member_id = create_user(&pool, "member@test.com").await;

        let server = create_server(&pool, CreateServerRequest {
            name: "Test Server".to_string(),
            description: None,
        }, owner_id).await.unwrap();

        let invitation = create_invitation(&pool, server.id, owner_id).await.unwrap();
        join_server(&pool, member_id, &invitation.code).await.unwrap();

        let result = update_member(&pool, server.id, owner_id, member_id, "moderator").await;
        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), AppError::BadRequest(_)));
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn test_update_member_not_owner(pool: PgPool) {
        let owner_id = create_user(&pool, "owner@test.com").await;
        let member_id = create_user(&pool, "member@test.com").await;

        let server = create_server(&pool, CreateServerRequest {
            name: "Test Server".to_string(),
            description: None,
        }, owner_id).await.unwrap();

        let invitation = create_invitation(&pool, server.id, owner_id).await.unwrap();
        join_server(&pool, member_id, &invitation.code).await.unwrap();

        let result = update_member(&pool, server.id, member_id, owner_id, "member").await;
        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), AppError::Forbidden(_)));
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn test_update_member_cannot_change_owner_role(pool: PgPool) {
        let owner_id = create_user(&pool, "owner@test.com").await;
        let member_id = create_user(&pool, "member@test.com").await;

        let server = create_server(&pool, CreateServerRequest {
            name: "Test Server".to_string(),
            description: None,
        }, owner_id).await.unwrap();

        let invitation = create_invitation(&pool, server.id, owner_id).await.unwrap();
        join_server(&pool, member_id, &invitation.code).await.unwrap();

        let result = update_member(&pool, server.id, owner_id, owner_id, "member").await;
        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), AppError::Forbidden(_)));
    }

    // Transfer ownership tests

    #[sqlx::test(migrations = "./migrations")]
    async fn test_transfer_ownership_success(pool: PgPool) {
        let owner_id = create_user(&pool, "owner@test.com").await;
        let member_id = create_user(&pool, "member@test.com").await;

        let server = create_server(&pool, CreateServerRequest {
            name: "Test Server".to_string(),
            description: None,
        }, owner_id).await.unwrap();

        let invitation = create_invitation(&pool, server.id, owner_id).await.unwrap();
        join_server(&pool, member_id, &invitation.code).await.unwrap();

        let result = transfer_ownership(&pool, server.id, owner_id, member_id).await;
        assert!(result.is_ok());
        assert_eq!(result.unwrap().role, "owner");
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn test_transfer_ownership_not_owner(pool: PgPool) {
        let owner_id = create_user(&pool, "owner@test.com").await;
        let member_id = create_user(&pool, "member@test.com").await;

        let server = create_server(&pool, CreateServerRequest {
            name: "Test Server".to_string(),
            description: None,
        }, owner_id).await.unwrap();

        let invitation = create_invitation(&pool, server.id, owner_id).await.unwrap();
        join_server(&pool, member_id, &invitation.code).await.unwrap();

        let result = transfer_ownership(&pool, server.id, member_id, owner_id).await;
        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), AppError::Forbidden(_)));
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn test_transfer_ownership_target_not_member(pool: PgPool) {
        let owner_id = create_user(&pool, "owner@test.com").await;
        let other_id = create_user(&pool, "other@test.com").await;

        let server = create_server(&pool, CreateServerRequest {
            name: "Test Server".to_string(),
            description: None,
        }, owner_id).await.unwrap();

        let result = transfer_ownership(&pool, server.id, owner_id, other_id).await;
        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), AppError::NotFound(_)));
    }

    // Ban member tests

    #[sqlx::test(migrations = "./migrations")]
    async fn test_ban_member_success(pool: PgPool) {
        let owner_id = create_user(&pool, "owner@test.com").await;
        let member_id = create_user(&pool, "member@test.com").await;

        let server = create_server(&pool, CreateServerRequest {
            name: "Test Server".to_string(),
            description: None,
        }, owner_id).await.unwrap();

        let invitation = create_invitation(&pool, server.id, owner_id).await.unwrap();
        join_server(&pool, member_id, &invitation.code).await.unwrap();

        let result = ban_member(&pool, server.id, owner_id, member_id, None, None).await;
        assert!(result.is_ok());

        let members = list_members(&pool, server.id, owner_id).await.unwrap();
        assert_eq!(members.len(), 1);
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn test_ban_member_temporary(pool: PgPool) {
        let owner_id = create_user(&pool, "owner@test.com").await;
        let member_id = create_user(&pool, "member@test.com").await;

        let server = create_server(&pool, CreateServerRequest {
            name: "Test Server".to_string(),
            description: None,
        }, owner_id).await.unwrap();

        let invitation = create_invitation(&pool, server.id, owner_id).await.unwrap();
        join_server(&pool, member_id, &invitation.code).await.unwrap();

        let result = ban_member(&pool, server.id, owner_id, member_id, Some("raison".to_string()), Some(7)).await;
        assert!(result.is_ok());
        assert!(result.unwrap().expires_at.is_some());
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn test_ban_member_blocks_join(pool: PgPool) {
        let owner_id = create_user(&pool, "owner@test.com").await;
        let member_id = create_user(&pool, "member@test.com").await;

        let server = create_server(&pool, CreateServerRequest {
            name: "Test Server".to_string(),
            description: None,
        }, owner_id).await.unwrap();

        let invitation = create_invitation(&pool, server.id, owner_id).await.unwrap();
        join_server(&pool, member_id, &invitation.code).await.unwrap();
        ban_member(&pool, server.id, owner_id, member_id, None, None).await.unwrap();

        let invitation2 = create_invitation(&pool, server.id, owner_id).await.unwrap();
        let result = join_server(&pool, member_id, &invitation2.code).await;
        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), AppError::Forbidden(_)));
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn test_ban_member_target_not_member(pool: PgPool) {
        let owner_id = create_user(&pool, "owner@test.com").await;
        let member_id = create_user(&pool, "member@test.com").await;

        let server = create_server(&pool, CreateServerRequest {
            name: "Test Server".to_string(),
            description: None,
        }, owner_id).await.unwrap();

        let invitation = create_invitation(&pool, server.id, owner_id).await.unwrap();
        join_server(&pool, member_id, &invitation.code).await.unwrap();
        ban_member(&pool, server.id, owner_id, member_id, None, None).await.unwrap();

        let result = ban_member(&pool, server.id, owner_id, member_id, None, None).await;
        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), AppError::NotFound(_)));
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn test_ban_member_cannot_ban_owner(pool: PgPool) {
        let owner_id = create_user(&pool, "owner@test.com").await;
        let member_id = create_user(&pool, "member@test.com").await;

        let server = create_server(&pool, CreateServerRequest {
            name: "Test Server".to_string(),
            description: None,
        }, owner_id).await.unwrap();

        let invitation = create_invitation(&pool, server.id, owner_id).await.unwrap();
        join_server(&pool, member_id, &invitation.code).await.unwrap();

        let result = ban_member(&pool, server.id, member_id, owner_id, None, None).await;
        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), AppError::Forbidden(_)));
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn test_ban_member_admin_cannot_ban_admin(pool: PgPool) {
        let owner_id = create_user(&pool, "owner@test.com").await;
        let admin_id = create_user(&pool, "admin@test.com").await;
        let admin2_id = create_user(&pool, "admin2@test.com").await;

        let server = create_server(&pool, CreateServerRequest {
            name: "Test Server".to_string(),
            description: None,
        }, owner_id).await.unwrap();

        let invitation = create_invitation(&pool, server.id, owner_id).await.unwrap();
        join_server(&pool, admin_id, &invitation.code).await.unwrap();
        let invitation2 = create_invitation(&pool, server.id, owner_id).await.unwrap();
        join_server(&pool, admin2_id, &invitation2.code).await.unwrap();

        update_member(&pool, server.id, owner_id, admin_id, "admin").await.unwrap();
        update_member(&pool, server.id, owner_id, admin2_id, "admin").await.unwrap();

        let result = ban_member(&pool, server.id, admin_id, admin2_id, None, None).await;
        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), AppError::Forbidden(_)));
    }

    // List bans tests

    #[sqlx::test(migrations = "./migrations")]
    async fn test_list_bans_success(pool: PgPool) {
        let owner_id = create_user(&pool, "owner@test.com").await;
        let member_id = create_user(&pool, "member@test.com").await;

        let server = create_server(&pool, CreateServerRequest {
            name: "Test Server".to_string(),
            description: None,
        }, owner_id).await.unwrap();

        let invitation = create_invitation(&pool, server.id, owner_id).await.unwrap();
        join_server(&pool, member_id, &invitation.code).await.unwrap();
        ban_member(&pool, server.id, owner_id, member_id, None, None).await.unwrap();

        let result = list_bans(&pool, server.id, owner_id).await;
        assert!(result.is_ok());
        assert_eq!(result.unwrap().len(), 1);
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn test_list_bans_empty(pool: PgPool) {
        let owner_id = create_user(&pool, "owner@test.com").await;

        let server = create_server(&pool, CreateServerRequest {
            name: "Test Server".to_string(),
            description: None,
        }, owner_id).await.unwrap();

        let result = list_bans(&pool, server.id, owner_id).await;
        assert!(result.is_ok());
        assert_eq!(result.unwrap().len(), 0);
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn test_list_bans_not_admin(pool: PgPool) {
        let owner_id = create_user(&pool, "owner@test.com").await;
        let member_id = create_user(&pool, "member@test.com").await;

        let server = create_server(&pool, CreateServerRequest {
            name: "Test Server".to_string(),
            description: None,
        }, owner_id).await.unwrap();

        let invitation = create_invitation(&pool, server.id, owner_id).await.unwrap();
        join_server(&pool, member_id, &invitation.code).await.unwrap();

        let result = list_bans(&pool, server.id, member_id).await;
        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), AppError::Forbidden(_)));
    }

    // Unban member tests

    #[sqlx::test(migrations = "./migrations")]
    async fn test_unban_member_success(pool: PgPool) {
        let owner_id = create_user(&pool, "owner@test.com").await;
        let member_id = create_user(&pool, "member@test.com").await;

        let server = create_server(&pool, CreateServerRequest {
            name: "Test Server".to_string(),
            description: None,
        }, owner_id).await.unwrap();

        let invitation = create_invitation(&pool, server.id, owner_id).await.unwrap();
        join_server(&pool, member_id, &invitation.code).await.unwrap();
        ban_member(&pool, server.id, owner_id, member_id, None, None).await.unwrap();

        let result = unban_member(&pool, server.id, owner_id, member_id).await;
        assert!(result.is_ok());

        let invitation2 = create_invitation(&pool, server.id, owner_id).await.unwrap();
        let rejoin = join_server(&pool, member_id, &invitation2.code).await;
        assert!(rejoin.is_ok());
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn test_unban_member_not_banned(pool: PgPool) {
        let owner_id = create_user(&pool, "owner@test.com").await;
        let member_id = create_user(&pool, "member@test.com").await;

        let server = create_server(&pool, CreateServerRequest {
            name: "Test Server".to_string(),
            description: None,
        }, owner_id).await.unwrap();

        let invitation = create_invitation(&pool, server.id, owner_id).await.unwrap();
        join_server(&pool, member_id, &invitation.code).await.unwrap();

        let result = unban_member(&pool, server.id, owner_id, member_id).await;
        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), AppError::NotFound(_)));
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn test_unban_member_not_admin(pool: PgPool) {
        let owner_id = create_user(&pool, "owner@test.com").await;
        let member_id = create_user(&pool, "member@test.com").await;
        let other_id = create_user(&pool, "other@test.com").await;

        let server = create_server(&pool, CreateServerRequest {
            name: "Test Server".to_string(),
            description: None,
        }, owner_id).await.unwrap();

        let invitation = create_invitation(&pool, server.id, owner_id).await.unwrap();
        join_server(&pool, member_id, &invitation.code).await.unwrap();
        let invitation2 = create_invitation(&pool, server.id, owner_id).await.unwrap();
        join_server(&pool, other_id, &invitation2.code).await.unwrap();
        ban_member(&pool, server.id, owner_id, member_id, None, None).await.unwrap();

        let result = unban_member(&pool, server.id, other_id, member_id).await;
        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), AppError::Forbidden(_)));
    }
}    
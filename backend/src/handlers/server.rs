use axum::{extract::{Extension, State, Path}, http::StatusCode, Json};
use std::sync::Arc;
use uuid::Uuid;
use validator::Validate;

use crate::AppState;
use crate::dto::server::{CreateServerRequest, UpdateServerRequest, JoinServerRequest, UpdateMemberRequest, BanMemberRequest, ServerResponse, ServerDetailResponse, InvitationResponse, MemberResponse, MemberDetailResponse, BanResponse};
use crate::errors::AppError;
use crate::middleware::auth::AuthUser;
use crate::services::server as server_service;
use crate::ws::WsEvent;

pub async fn create_server(
    State(state): State<Arc<AppState>>,
    Extension(auth_user): Extension<AuthUser>,
    Json(dto): Json<CreateServerRequest>,
) -> Result<(StatusCode, Json<ServerResponse>), AppError> {
    dto.validate().map_err(|e| AppError::ValidationError(e.to_string()))?;
    let response = server_service::create_server(&state.pool, dto, auth_user.user_id).await?;
    Ok((StatusCode::CREATED, Json(response)))
}

pub async fn list_servers(
    State(state): State<Arc<AppState>>,
    Extension(auth_user): Extension<AuthUser>,
) -> Result<Json<Vec<ServerResponse>>, AppError> {
    let servers = server_service::list_servers(&state.pool, auth_user.user_id).await?;
    Ok(Json(servers))
}

pub async fn get_server(
    State(state): State<Arc<AppState>>,
    Extension(auth_user): Extension<AuthUser>,
    Path(server_id): Path<Uuid>,
) -> Result<Json<ServerDetailResponse>, AppError> {
    let response = server_service::get_server(&state.pool, server_id, auth_user.user_id).await?;
    Ok(Json(response))
}

pub async fn update_server(
    State(state): State<Arc<AppState>>,
    Extension(auth_user): Extension<AuthUser>,
    Path(server_id): Path<Uuid>,
    Json(dto): Json<UpdateServerRequest>,
) -> Result<Json<ServerResponse>, AppError> {
    dto.validate().map_err(|e| AppError::ValidationError(e.to_string()))?;
    let response = server_service::update_server(&state.pool, server_id, dto, auth_user.user_id).await?;
    state.ws.emit(server_id, WsEvent::ServerUpdated { server_id, name: response.name.clone() });
    Ok(Json(response))
}

pub async fn delete_server(
    State(state): State<Arc<AppState>>,
    Extension(auth_user): Extension<AuthUser>,
    Path(server_id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    server_service::delete_server(&state.pool, server_id, auth_user.user_id).await?;
    state.ws.emit(server_id, WsEvent::ServerDeleted { server_id });
    state.ws.remove_server(server_id);
    Ok(StatusCode::NO_CONTENT)
}

pub async fn create_invitation(
    State(state): State<Arc<AppState>>,
    Extension(auth_user): Extension<AuthUser>,
    Path(server_id): Path<Uuid>,
) -> Result<(StatusCode, Json<InvitationResponse>), AppError> {
    let response = server_service::create_invitation(&state.pool, server_id, auth_user.user_id).await?;
    Ok((StatusCode::CREATED, Json(response)))
}

pub async fn join_server(
    State(state): State<Arc<AppState>>,
    Extension(auth_user): Extension<AuthUser>,
    Json(payload): Json<JoinServerRequest>,
) -> Result<(StatusCode, Json<ServerResponse>), AppError> {
    let response = server_service::join_server(&state.pool, auth_user.user_id, &payload.code).await?;
    state.ws.emit(response.id, WsEvent::MemberJoined { server_id: response.id, user_id: auth_user.user_id, username: auth_user.username.clone(), role: "member".to_string(), joined_at: time::OffsetDateTime::now_utc()});
    Ok((StatusCode::OK, Json(response)))
}

pub async fn leave_server(
    State(state): State<Arc<AppState>>,
    Extension(auth_user): Extension<AuthUser>,
    Path(server_id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    server_service::leave_server(&state.pool, server_id, auth_user.user_id).await?;
    state.ws.emit(server_id, WsEvent::MemberLeft { server_id, user_id: auth_user.user_id });
    Ok(StatusCode::NO_CONTENT)
}

pub async fn list_members(
    State(state): State<Arc<AppState>>,
    Extension(auth_user): Extension<AuthUser>,
    Path(server_id): Path<Uuid>,
) -> Result<Json<Vec<MemberDetailResponse>>, AppError> {
    let members = server_service::list_members(&state.pool, server_id, auth_user.user_id).await?;
    Ok(Json(members))
}

pub async fn update_member(
    State(state): State<Arc<AppState>>,
    Extension(auth_user): Extension<AuthUser>,
    Path((server_id, target_user_id)): Path<(Uuid, Uuid)>,
    Json(payload): Json<UpdateMemberRequest>,
) -> Result<Json<MemberResponse>, AppError> {
    let response = server_service::update_member(&state.pool, server_id, auth_user.user_id, target_user_id, &payload.role).await?;
    state.ws.emit(server_id, WsEvent::RoleUpdated { server_id, user_id: target_user_id, role: payload.role });
    Ok(Json(response))
}

pub async fn transfer_ownership(
    State(state): State<Arc<AppState>>,
    Extension(auth_user): Extension<AuthUser>,
    Path((server_id, target_user_id)): Path<(Uuid, Uuid)>,
) -> Result<Json<MemberResponse>, AppError> {
    let response = server_service::transfer_ownership(&state.pool, server_id, auth_user.user_id, target_user_id).await?;
    state.ws.emit(server_id, WsEvent::OwnershipTransferred { server_id, new_owner_id: target_user_id, old_owner_id: auth_user.user_id });
    Ok(Json(response))
}

pub async fn kick_member(
    State(state): State<Arc<AppState>>,
    Extension(auth_user): Extension<AuthUser>,
    Path((server_id, target_user_id)): Path<(Uuid, Uuid)>,
) -> Result<StatusCode, AppError> {
    server_service::kick_member(&state.pool, server_id, auth_user.user_id, target_user_id).await?;
    state.ws.emit(server_id, WsEvent::MemberLeft { server_id, user_id: target_user_id });
    state.ws.emit_to_user(target_user_id, WsEvent::Kicked { server_id });
    Ok(StatusCode::NO_CONTENT)
}

pub async fn ban_member(
    State(state): State<Arc<AppState>>,
    Extension(auth_user): Extension<AuthUser>,
    Path((server_id, target_user_id)): Path<(Uuid, Uuid)>,
    Json(dto): Json<BanMemberRequest>,
) -> Result<(StatusCode, Json<BanResponse>), AppError> {
    let response = server_service::ban_member( &state.pool, server_id, auth_user.user_id, target_user_id, dto.reason, dto.duration_days).await?;
    state.ws.emit(server_id, WsEvent::MemberLeft { server_id, user_id: target_user_id });
    state.ws.emit_to_user(target_user_id, WsEvent::Banned { server_id });
    Ok((StatusCode::CREATED, Json(response)))
}

pub async fn list_bans(
    State(state): State<Arc<AppState>>,
    Extension(auth_user): Extension<AuthUser>,
    Path(server_id): Path<Uuid>,
) -> Result<Json<Vec<BanResponse>>, AppError> {
    let bans = server_service::list_bans(&state.pool, server_id, auth_user.user_id).await?;
    Ok(Json(bans))
}

pub async fn unban_member(
    State(state): State<Arc<AppState>>,
    Extension(auth_user): Extension<AuthUser>,
    Path((server_id, target_user_id)): Path<(Uuid, Uuid)>,
) -> Result<StatusCode, AppError> {
    server_service::unban_member(&state.pool, server_id, auth_user.user_id, target_user_id).await?;
    Ok(StatusCode::NO_CONTENT)
}
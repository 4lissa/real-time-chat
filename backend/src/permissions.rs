use crate::models::server::ServerRole;

pub fn can_view_members(role: &ServerRole) -> bool {
    matches!(role, ServerRole::Member | ServerRole::Admin | ServerRole::Owner)
}

pub fn can_create_invitation(role: &ServerRole) -> bool {
    matches!(role, ServerRole::Admin | ServerRole::Owner)
}

pub fn can_manage_roles(role: &ServerRole) -> bool {
    matches!(role, ServerRole::Owner)
}

pub fn can_transfer_ownership(role: &ServerRole) -> bool {
    matches!(role, ServerRole::Owner)
}

pub fn can_update_server(role: &ServerRole) -> bool {
    matches!(role, ServerRole::Owner)
}

pub fn can_delete_server(role: &ServerRole) -> bool {
    matches!(role, ServerRole::Owner)
}

pub fn can_manage_channels(role: &ServerRole) -> bool {
    matches!(role, ServerRole::Admin | ServerRole::Owner)
}

pub fn can_delete_message(role: &ServerRole) -> bool {
    matches!(role, ServerRole::Admin | ServerRole::Owner)
}

pub fn can_kick(role: &ServerRole) -> bool {
    matches!(role, ServerRole::Admin | ServerRole::Owner)
}
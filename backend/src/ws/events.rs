use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum WsEvent {
    ServerDeleted        { server_id: Uuid },
    ServerUpdated        { server_id: Uuid, name: String },
    MemberJoined { server_id: Uuid, user_id: Uuid, username: String, role: String, #[serde(with = "time::serde::rfc3339")] joined_at: OffsetDateTime },
    MemberLeft   { server_id: Uuid, user_id: Uuid },
    Kicked               { server_id: Uuid },
    Banned               { server_id: Uuid },
    RoleUpdated  { server_id: Uuid, user_id: Uuid, role: String },
    OwnershipTransferred { server_id: Uuid, new_owner_id: Uuid, old_owner_id: Uuid },
    ChannelCreated       { server_id: Uuid, channel_id: Uuid, name: String },
    ChannelUpdated       { server_id: Uuid, channel_id: Uuid, name: String },
    ChannelDeleted       { server_id: Uuid, channel_id: Uuid },
    MessageSent          { server_id: Uuid, channel_id: Uuid, message_id: Uuid, user_id: Uuid, username: String, content: String, #[serde(with = "time::serde::rfc3339")] created_at: OffsetDateTime },
    MessageUpdated { server_id: Uuid, channel_id: Uuid, message_id: Uuid, content: String },
    MessageDeleted { server_id: Uuid, channel_id: Uuid, message_id: Uuid },
    UserOnline           { server_id: Uuid, user_id: Uuid },
    UserOffline          { server_id: Uuid, user_id: Uuid },
    PresenceSnapshot     { server_id: Uuid, user_ids: Vec<Uuid> },
    TypingStart          { server_id: Uuid, channel_id: Uuid, user_id: Uuid, username: String },
}

#[derive(Debug, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub(crate) enum ClientMessage {
    Subscribe { server_id: Uuid },
    Unsubscribe { server_id: Uuid },
    TypingStart { server_id: Uuid, channel_id: Uuid },
    Ping,
}
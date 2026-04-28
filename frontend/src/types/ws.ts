export type WsEvent =
    | { type: "server_deleted"; server_id: string }
    | { type: "server_updated"; server_id: string; name: string }
    | { type: "member_joined"; server_id: string; user_id: string; username: string; role: string; joined_at: string }
    | { type: "member_left"; server_id: string; user_id: string }
    | { type: "kicked"; server_id: string }
    | { type: "banned"; server_id: string }
    | { type: "role_updated"; server_id: string; user_id: string; role: string }
    | { type: "ownership_transferred"; server_id: string; new_owner_id: string; old_owner_id: string }
    | { type: "channel_created"; server_id: string; channel_id: string; name: string }
    | { type: "channel_updated"; server_id: string; channel_id: string; name: string }
    | { type: "channel_deleted"; server_id: string; channel_id: string }
    | { type: "message_sent"; server_id: string; channel_id: string; message_id: string; user_id: string; username: string; content: string; created_at: string }
    | { type: "message_updated"; server_id: string; channel_id: string; message_id: string; content: string }
    | { type: "message_deleted"; server_id: string; channel_id: string; message_id: string }
    | { type: "user_online"; server_id: string; user_id: string }
    | { type: "user_offline"; server_id: string; user_id: string }
    | { type: "presence_snapshot"; server_id: string; user_ids: string[] }
    | { type: "typing_start"; server_id: string; channel_id: string; user_id: string; username: string }
    | { type: "pong" };

export type ClientMessage =
    | { type: "subscribe"; server_id: string }
    | { type: "unsubscribe"; server_id: string }
    | { type: "typing_start"; server_id: string; channel_id: string }
    | { type: "ping" };
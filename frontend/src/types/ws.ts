export type WsEvent =
    | { type: "server_deleted"; server_id: string }
    | { type: "server_updated"; server_id: string; name: string }
    | { type: "member_joined"; server_id: string; user_id: string; username: string; role: string; joined_at: string }
    | { type: "member_left"; server_id: string; user_id: string }
    | { type: "role_updated"; server_id: string; user_id: string; role: string }
    | { type: "ownership_transferred"; server_id: string; new_owner_id: string; old_owner_id: string };

export type ClientMessage =
    | { type: "subscribe"; server_id: string }
    | { type: "ping" };
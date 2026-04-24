export interface SendMessageRequest {
    content: string;
}

export interface UpdateMessageRequest {
    content: string;
}

export interface MessageResponse {
    id: string;
    channel_id: string;
    user_id: string;
    username: string;
    content: string;
    created_at: string;
    updated_at: string;
}
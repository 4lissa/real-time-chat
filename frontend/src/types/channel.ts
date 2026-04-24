export interface CreateChannelRequest {
    name: string;
}

export interface UpdateChannelRequest {
    name: string;
}

export interface ChannelResponse {
    id: string;
    server_id: string;
    name: string;
    created_at: string;
}
export interface CreateServerRequest {
    name: string;
    description?: string;
}

export interface UpdateServerRequest {
    name: string;
    description?: string;
}

export interface JoinServerRequest {
    code: string;
}

export interface UpdateMemberRequest {
    role: "admin" | "member";
}

export interface ServerResponse {
    id: string;
    name: string;
    created_at: string;
}

export interface ServerDetailResponse {
    id: string;
    name: string;
    description: string | null;
    member_count: number;
    created_at: string;
}

export interface InvitationResponse {
    code: string;
    server_id: string;
    expires_at: string;
}

export type MemberRole = "owner" | "admin" | "member";

export interface MemberResponse {
    server_id: string;
    user_id: string;
    role: MemberRole;
    joined_at: string;
}

export interface MemberDetailResponse {
    server_id: string;
    user_id: string;
    username: string;
    role: MemberRole;
    joined_at: string;
}

export interface BanResponse {
    server_id: string;
    user_id: string;
    username: string;
    reason: string | null;
    expires_at: string | null;
    created_at: string;
}
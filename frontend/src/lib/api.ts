import { setTokens, getAccessToken, getRefreshToken, clearTokens } from "./auth";
import { SignupRequest, LoginRequest, TokenRequest, AuthResponse, LoginResponse, RefreshResponse, UserResponse } from "@/types/auth";
import { CreateServerRequest, UpdateServerRequest, JoinServerRequest, UpdateMemberRequest, ServerResponse, ServerDetailResponse, InvitationResponse, MemberResponse, MemberDetailResponse, BanResponse } from "@/types/server";
import { CreateChannelRequest, UpdateChannelRequest, ChannelResponse } from "@/types/channel";
import { SendMessageRequest, UpdateMessageRequest, MessageResponse } from "@/types/message";

const API_URL = process.env.NEXT_PUBLIC_API_URL;

export class SessionExpiredError extends Error {
    constructor() { super("Session expired"); this.name = "SessionExpiredError"; }
}

let refreshPromise: Promise<string> | null = null;

const refreshAccessToken = async (): Promise<string> => {
    if (refreshPromise) return refreshPromise;

    refreshPromise = (async () => {
        const refreshToken = getRefreshToken();
        if (!refreshToken) {
            clearTokens();
            throw new SessionExpiredError();
        }
        const response = await fetch(`${API_URL}/auth/refresh`, {
            method: "POST",
            headers: { "Content-Type": "application/json" },
            body: JSON.stringify({ refresh_token: refreshToken }),
        });
        if (!response.ok) {
            clearTokens();
            throw new SessionExpiredError();
        }
        const data: RefreshResponse = await response.json();
        setTokens(data.access_token, refreshToken);
        return data.access_token;
    })().finally(() => {
        refreshPromise = null;
    });

    return refreshPromise;
};

export const apiFetch = async <T>(
    endpoint: string,
    options: RequestInit = {},
    isRetry: boolean = false,
): Promise<T> => {
    const accessToken = getAccessToken();
    const response = await fetch(`${API_URL}${endpoint}`, {
        ...options,
        headers: {
            "Content-Type": "application/json",
            ...(accessToken ? { Authorization: `Bearer ${accessToken}` } : {}),
            ...options.headers,
        },
    });

    if (response.status === 401 && !isRetry) {
        await refreshAccessToken();
        return apiFetch<T>(endpoint, options, true);
    }

    if (!response.ok) {
        const error = await response.json().catch(() => ({}));
        throw new Error(error.message || "An error occurred");
    }

    if (response.status === 204 || response.headers.get("content-length") === "0") {
        return undefined as T;
    }

    return response.json();
};

// Auth fetch

export const signup = (req: SignupRequest): Promise<AuthResponse> =>
    apiFetch<AuthResponse>("/auth/signup", {
        method: "POST",
        body: JSON.stringify(req),
    });

export const login = (req: LoginRequest): Promise<LoginResponse> =>
    apiFetch<LoginResponse>("/auth/login", {
        method: "POST",
        body: JSON.stringify(req),
    });

export const logout = (req: TokenRequest): Promise<void> =>
    apiFetch<void>("/auth/logout", {
        method: "POST",
        body: JSON.stringify(req),
    });

export const getMe = (): Promise<UserResponse> =>
    apiFetch<UserResponse>("/me");

// Server fetch

export const createServer = (req: CreateServerRequest): Promise<ServerResponse> =>
    apiFetch<ServerResponse>("/servers", {
        method: "POST",
        body: JSON.stringify(req),
    });

export const listServers = (): Promise<ServerResponse[]> =>
    apiFetch<ServerResponse[]>("/servers");

export const getServer = (serverId: string): Promise<ServerDetailResponse> =>
    apiFetch<ServerDetailResponse>(`/servers/${serverId}`);

export const updateServer = (serverId: string, req: UpdateServerRequest): Promise<ServerResponse> =>
    apiFetch<ServerResponse>(`/servers/${serverId}`, {
        method: "PUT",
        body: JSON.stringify(req),
    });

export const deleteServer = (serverId: string): Promise<void> =>
    apiFetch<void>(`/servers/${serverId}`, { method: "DELETE" });

export const createInvitation = (serverId: string): Promise<InvitationResponse> =>
    apiFetch<InvitationResponse>(`/servers/${serverId}/invitations`, { method: "POST" });

export const joinServer = (req: JoinServerRequest): Promise<ServerResponse> =>
    apiFetch<ServerResponse>("/servers/join", {
        method: "POST",
        body: JSON.stringify(req),
    });

export const leaveServer = (serverId: string): Promise<void> =>
    apiFetch<void>(`/servers/${serverId}/leave`, { method: "DELETE" });

export const listMembers = (serverId: string): Promise<MemberDetailResponse[]> =>
    apiFetch<MemberDetailResponse[]>(`/servers/${serverId}/members`);

export const updateMember = (serverId: string, userId: string, req: UpdateMemberRequest): Promise<MemberResponse> =>
    apiFetch<MemberResponse>(`/servers/${serverId}/members/${userId}`, {
        method: "PUT",
        body: JSON.stringify(req),
    });

export const transferOwnership = (serverId: string, userId: string): Promise<void> =>
    apiFetch<void>(`/servers/${serverId}/transfer/${userId}`, { method: "POST" });

export const kickMember = (serverId: string, userId: string): Promise<void> =>
    apiFetch<void>(`/servers/${serverId}/members/${userId}`, { method: "DELETE" });

export const banMember = (serverId: string, userId: string, reason?: string, durationDays?: number): Promise<void> =>
    apiFetch<void>(`/servers/${serverId}/members/${userId}/ban`, {
        method: "POST",
        body: JSON.stringify({ reason: reason ?? null, duration_days: durationDays ?? null }),
    });

export const listBans = (serverId: string): Promise<BanResponse[]> =>
    apiFetch<BanResponse[]>(`/servers/${serverId}/bans`);

export const unbanMember = (serverId: string, userId: string): Promise<void> =>
    apiFetch<void>(`/servers/${serverId}/members/${userId}/ban`, { method: "DELETE" });

// Channel fetch

export const createChannel = (serverId: string, req: CreateChannelRequest): Promise<ChannelResponse> =>
    apiFetch<ChannelResponse>(`/servers/${serverId}/channels`, {
        method: "POST",
        body: JSON.stringify(req),
    });

export const listChannels = (serverId: string): Promise<ChannelResponse[]> =>
    apiFetch<ChannelResponse[]>(`/servers/${serverId}/channels`);

export const getChannel = (channelId: string): Promise<ChannelResponse> =>
    apiFetch<ChannelResponse>(`/channels/${channelId}`);

export const updateChannel = (channelId: string, req: UpdateChannelRequest): Promise<ChannelResponse> =>
    apiFetch<ChannelResponse>(`/channels/${channelId}`, {
        method: "PUT",
        body: JSON.stringify(req),
    });

export const deleteChannel = (channelId: string): Promise<void> =>
    apiFetch<void>(`/channels/${channelId}`, { method: "DELETE" });

// Message fetch

export const sendMessage = (channelId: string, req: SendMessageRequest): Promise<MessageResponse> =>
    apiFetch<MessageResponse>(`/channels/${channelId}/messages`, {
        method: "POST",
        body: JSON.stringify(req),
    });

export const listMessages = (channelId: string): Promise<MessageResponse[]> =>
    apiFetch<MessageResponse[]>(`/channels/${channelId}/messages`);

export const updateMessage = (messageId: string, req: UpdateMessageRequest): Promise<MessageResponse> =>
    apiFetch<MessageResponse>(`/messages/${messageId}`, {
        method: "PUT",
        body: JSON.stringify(req),
    });

export const deleteMessage = (messageId: string): Promise<void> =>
    apiFetch<void>(`/messages/${messageId}`, { method: "DELETE" });
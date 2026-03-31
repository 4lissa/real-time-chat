export interface SignupRequest {
    username: string;
    email: string;
    password: string;
}

export interface LoginRequest {
    email: string;
    password: string;
}

export interface TokenRequest {
    refresh_token: string;
}

export interface AuthResponse {
    message: string;
}

export interface LoginResponse {
    access_token: string;
    refresh_token: string;
}

export interface RefreshResponse {
    access_token: string;
}

export interface UserResponse {
    id: string;
    username: string;
    email: string;
    created_at: string;
}
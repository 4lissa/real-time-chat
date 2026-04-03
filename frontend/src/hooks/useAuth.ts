import { apiFetch } from "@/lib/api";
import { setTokens, clearTokens } from "@/lib/auth";
import { useAuthStore } from "@/store/authStore";
import {
    LoginRequest,
    LoginResponse,
    SignupRequest,
    AuthResponse,
    UserResponse,
} from "@/types/auth";

export const useAuth = () => {
    const { setUser, clearUser } = useAuthStore();

    const signup = async (req: SignupRequest): Promise<AuthResponse> => {
        const data = await apiFetch<AuthResponse>("/auth/signup", {
            method: "POST",
            body: JSON.stringify(req),
        });
        return data;
    };

    const login = async (req: LoginRequest): Promise<void> => {
        const data = await apiFetch<LoginResponse>("/auth/login", {
            method: "POST",
            body: JSON.stringify(req),
        });
        setTokens(data.access_token, data.refresh_token);
        const user = await apiFetch<UserResponse>("/me");
        setUser(user);
    };

    const logout = async (): Promise<void> => {
        const { getRefreshToken } = await import("@/lib/auth");
        const refreshToken = getRefreshToken();
        if (refreshToken) {
            await apiFetch("/auth/logout", {
                method: "POST",
                body: JSON.stringify({ refresh_token: refreshToken }),
            }).catch(() => { });
        }
        clearTokens();
        clearUser();
    };

    const getMe = async (): Promise<void> => {
        const user = await apiFetch<UserResponse>("/me");
        setUser(user);
    };

    return { signup, login, logout, getMe };
};
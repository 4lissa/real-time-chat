import { useState } from "react";
import { setTokens, getRefreshToken, clearTokens } from "@/lib/auth";
import { signup as signupApi, login as loginApi, logout as logoutApi, getMe as getMeApi } from "@/lib/api";
import { useAuthStore } from "@/store/authStore";
import { SignupRequest, LoginRequest, AuthResponse } from "@/types/auth";

export const useAuth = () => {
    const { setUser, clearUser } = useAuthStore();
    const [isLoading, setIsLoading] = useState(false);
    const [error, setError] = useState<string | null>(null);

    const signup = async (req: SignupRequest): Promise<AuthResponse> => {
        setIsLoading(true);
        setError(null);
        try {
            return await signupApi(req);
        } catch (err) {
            const message = err instanceof Error ? err.message : "Une erreur est survenue";
            setError(message);
            throw err;
        } finally {
            setIsLoading(false);
        }
    };

    const login = async (req: LoginRequest): Promise<void> => {
        setIsLoading(true);
        setError(null);
        try {
            const data = await loginApi(req);
            setTokens(data.access_token, data.refresh_token);
            const user = await getMeApi();
            setUser(user);
        } catch (err) {
            const message = err instanceof Error ? err.message : "Une erreur est survenue";
            setError(message);
            throw err;
        } finally {
            setIsLoading(false);
        }
    };

    const logout = async (): Promise<void> => {
        setIsLoading(true);
        setError(null);
        try {
            const refreshToken = getRefreshToken();
            if (refreshToken) {
                await logoutApi({ refresh_token: refreshToken }).catch(() => { });
            }
            clearTokens();
            clearUser();
        } finally {
            setIsLoading(false);
        }
    };

    const getMe = async (): Promise<void> => {
        setIsLoading(true);
        setError(null);
        try {
            const user = await getMeApi();
            setUser(user);
        } catch (err) {
            const message = err instanceof Error ? err.message : "Une erreur est survenue";
            setError(message);
            throw err;
        } finally {
            setIsLoading(false);
        }
    };

    return { signup, login, logout, getMe, isLoading, error };
};
"use client";

import { useRouter } from "next/navigation";
import { useAuth } from "@/hooks/useAuth";
import { Button } from "@/components/ui/Button";
import { Input } from "@/components/ui/Input";

export const LoginForm = () => {
    const { login, isLoading, error } = useAuth();
    const router = useRouter();

    const handleSubmit = async (e: React.BaseSyntheticEvent) => {
        e.preventDefault();

        const form = e.currentTarget;
        const email = (form.elements.namedItem("email") as HTMLInputElement).value;
        const password = (form.elements.namedItem("password") as HTMLInputElement).value;

        try {
            await login({ email, password });
            router.push("/servers");
        } catch {
            
        }
    };

    return (
        <form onSubmit={handleSubmit} className="flex flex-col gap-4">
            {error && (
                <div className="bg-red-400/10 border border-red-400/30 text-red-500 px-4 py-2 rounded-lg text-sm">
                    {error}
                </div>
            )}
            <Input name="email" type="email" label="Email" required />
            <Input name="password" type="password" label="Mot de passe" required />
            <Button type="submit" isLoading={isLoading} className="w-full mt-2">
                Se connecter
            </Button>
        </form>
    );
};
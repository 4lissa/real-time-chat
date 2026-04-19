"use client";

import { useRouter } from "next/navigation";
import { useAuth } from "@/hooks/useAuth";
import { Button } from "@/components/ui/Button";
import { Input } from "@/components/ui/Input";

export const SignupForm = () => {
    const { signup, isLoading, error } = useAuth();
    const router = useRouter();

    const handleSubmit = async (e: React.BaseSyntheticEvent) => {
        e.preventDefault();

        const form = e.currentTarget;
        const username = (form.elements.namedItem("username") as HTMLInputElement).value;
        const email = (form.elements.namedItem("email") as HTMLInputElement).value;
        const password = (form.elements.namedItem("password") as HTMLInputElement).value;

        try {
            await signup({ username, email, password });
            router.push("/login");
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
            <Input name="username" label="Nom d'utilisateur" required />
            <Input name="email" type="email" label="Email" required />
            <Input name="password" type="password" label="Mot de passe" required />
            <Button type="submit" isLoading={isLoading} className="w-full mt-2">
                S'inscrire
            </Button>
        </form>
    );
};
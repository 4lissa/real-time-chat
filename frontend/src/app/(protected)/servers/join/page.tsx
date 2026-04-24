"use client";

import { useState } from "react";
import { useRouter } from "next/navigation";
import { useServers } from "@/hooks/useServers";
import { Button } from "@/components/ui/Button";
import { Input } from "@/components/ui/Input";

export default function JoinServerPage() {
    const { joinServer, isLoading, error } = useServers();
    const router = useRouter();
    const [code, setCode] = useState("");

    const handleSubmit = async (e: React.BaseSyntheticEvent) => {
        e.preventDefault();
        try {
            const server = await joinServer({ code: code.toUpperCase() });
            router.push(`/servers/${server.id}`);
        } catch { }
    };

    return (
        <div className="flex min-h-screen items-center justify-center bg-white">
            <div className="w-full max-w-md bg-gradient-to-br from-[#f0eeff] via-[#e8e4ff] to-[#ddd6ff] border border-white/50 rounded-2xl p-8 shadow-xl shadow-[#7C65F0]/10">
                <h1 className="text-xl font-semibold text-gray-700 mb-5 text-center">
                    Rejoindre un serveur
                </h1>
                <form onSubmit={handleSubmit} className="flex flex-col gap-4">
                    {error && (
                        <div className="bg-red-400/10 border border-red-400/30 text-red-500 px-4 py-2 rounded-lg text-sm">
                            {error}
                        </div>
                    )}
                    <Input
                        label="Code d'invitation"
                        value={code}
                        onChange={(e) => setCode(e.target.value.toUpperCase())}
                        required
                    />
                    <Button type="submit" isLoading={isLoading} className="w-full mt-2">
                        Rejoindre
                    </Button>
                    <Button variant="outline" className="w-full" onClick={() => router.push("/dm")} type="button">
                        Annuler
                    </Button>
                </form>
            </div>
        </div>
    );
}
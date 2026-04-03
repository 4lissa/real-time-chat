"use client";

import { useAuthStore } from "@/store/authStore";

export default function MePage() {
    const { user } = useAuthStore();

    return (
        <div className="flex min-h-screen items-center justify-center bg-gradient-to-br from-[#f0eeff] via-[#e8e4ff] to-[#ddd6ff]">
            <div className="w-full max-w-md bg-white/40 backdrop-blur-md border border-white/50 rounded-2xl p-8 shadow-xl shadow-[#7C65F0]/10">
                
                <h1 className="text-xl font-semibold text-gray-700 mb-6 text-center">Mon profil</h1>
                
                <div className="flex flex-col gap-4">
                    <div className="flex flex-col gap-1">
                        <span className="text-sm font-medium text-gray-500">Nom d'utilisateur</span>
                        <span className="text-gray-700 font-medium">{user?.username}</span>
                    </div>
                    <div className="flex flex-col gap-1">
                        <span className="text-sm font-medium text-gray-500">Email</span>
                        <span className="text-gray-700 font-medium">{user?.email}</span>
                    </div>
                </div>
            
            </div>
        </div>
    );
}
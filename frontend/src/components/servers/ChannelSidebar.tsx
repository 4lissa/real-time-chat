"use client";

import { useRouter } from "next/navigation";
import { useServerStore } from "@/store/serverStore";

export const ChannelSidebar = ({ serverId }: { serverId: string }) => {
    const { currentServer } = useServerStore();
    const router = useRouter();

    return (
        <div className="flex flex-col w-60 h-screen bg-gradient-to-br from-[#f0eeff] via-[#e8e4ff] to-[#ddd6ff] border-r border-white/40">
            <div className="flex items-center justify-between px-4 py-4 border-b border-white/30">
                <h2 className="font-semibold text-gray-700 truncate">
                    {currentServer?.name ?? "Serveur"}
                </h2>
                <button
                    onClick={() => router.push(`/servers/${serverId}/settings`)}
                    title="Paramètres"
                    className="text-gray-400 hover:text-[#7C65F0] transition-colors text-lg"
                >
                    ⚙
                </button>
            </div>

            <div className="flex flex-col px-2 py-3 gap-1">
                <span className="text-xs font-semibold text-gray-400 uppercase px-2 mb-1">
                    Channels
                </span>
                <button className="flex items-center gap-2 px-2 py-1.5 rounded-lg text-gray-600 hover:bg-white/40 transition-colors text-sm font-medium">
                    <span className="text-gray-400">#</span>
                    général
                </button>
            </div>
        </div>
    );
};
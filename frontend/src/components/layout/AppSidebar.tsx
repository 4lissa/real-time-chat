"use client";

import { useEffect, useState } from "react";
import { useRouter, useParams, usePathname } from "next/navigation";
import { useServers } from "@/hooks/useServers";
import { useAuthStore } from "@/store/authStore";
import { ServerResponse } from "@/types/server";
import { CreateServerModal } from "@/components/servers/CreateServerModal";
import { JoinServerModal } from "@/components/servers/JoinServerModal";

const getInitials = (name: string): string => {
    return name
        .split(" ")
        .map((word) => word[0])
        .join("")
        .toUpperCase()
        .slice(0, 2);
};

const SidebarButton = ({
    onClick,
    title,
    isActive,
    children,
}: {
    onClick: () => void;
    title: string;
    isActive?: boolean;
    children: React.ReactNode;
}) => (
    <button
        onClick={onClick}
        title={title}
        className={`w-12 h-12 rounded-2xl font-bold text-sm transition-all duration-200 flex items-center justify-center
            ${isActive
                ? "bg-[#7C65F0] text-white rounded-xl shadow-lg shadow-[#7C65F0]/30"
                : "bg-white/40 text-gray-600 hover:bg-[#7C65F0] hover:text-white hover:rounded-xl border border-white/60"
            }`}
    >
        {children}
    </button>
);

const ServerAvatar = ({ server, isActive }: { server: ServerResponse; isActive: boolean }) => {
    const router = useRouter();
    return (
        <SidebarButton
            onClick={() => router.push(`/servers/${server.id}`)}
            title={server.name}
            isActive={isActive}
        >
            {getInitials(server.name)}
        </SidebarButton>
    );
};

export const AppSidebar = () => {
    const { servers, listServers } = useServers();
    const { user } = useAuthStore();
    const router = useRouter();
    const params = useParams();
    const pathname = usePathname();
    const activeServerId = params?.id as string | undefined;
    const isDm = pathname === "/dm";
    const [showCreate, setShowCreate] = useState(false);
    const [showJoin, setShowJoin] = useState(false);

    useEffect(() => {
        listServers();
    }, []);

    return (
        <>
            <CreateServerModal isOpen={showCreate} onClose={() => setShowCreate(false)} />
            <JoinServerModal isOpen={showJoin} onClose={() => setShowJoin(false)} />
            
            <div className="flex flex-col items-center gap-3 w-20 h-screen py-4 bg-[#7C65F0]/20 backdrop-blur-md border-r border-[#7C65F0]/30">
            
                <SidebarButton
                    onClick={() => router.push("/dm")}
                    title="Messages directs"
                    isActive={isDm}
                >
                    DM
                </SidebarButton>

                <div className="w-8 h-px bg-white/40 my-1" />

                {servers.map((server) => (
                    <ServerAvatar
                        key={server.id}
                        server={server}
                        isActive={activeServerId === server.id}
                    />
                ))}

                <SidebarButton onClick={() => setShowCreate(true)} title="Créer un serveur">
                    ＋
                </SidebarButton>
                <SidebarButton onClick={() => setShowJoin(true)} title="Rejoindre un serveur">
                    →
                </SidebarButton>

                <div className="flex-1" />

                <button
                    onClick={() => router.push("/me")}
                    title="Mon profil"
                    className="w-12 h-12 rounded-2xl bg-[#7C65F0] hover:bg-[#8570e2] text-white font-bold text-sm transition-all duration-200 flex items-center justify-center shadow-lg shadow-[#7C65F0]/30"
                >
                    {user?.username?.[0]?.toUpperCase() ?? "?"}
                </button>
            </div>
        </>
    );
};
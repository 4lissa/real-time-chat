"use client";

import { useEffect, useState } from "react";
import { useParams } from "next/navigation";
import { useServers } from "@/hooks/useServers";
import { useServerStore } from "@/store/serverStore";
import { AppSidebar } from "@/components/layout/AppSidebar";
import { AppTopbar } from "@/components/layout/AppTopbar";
import { ChannelSidebar } from "@/components/servers/ChannelSidebar";
import { MemberSidebar } from "@/components/servers/MemberSidebar";

export default function ServerPage() {
    const params = useParams();
    const serverId = params.id as string;
    const { getServer, listMembers } = useServers();
    const { currentServer } = useServerStore();
    const [showChannels, setShowChannels] = useState(true);
    const [showMembers, setShowMembers] = useState(true);

    useEffect(() => {
        getServer(serverId);
        listMembers(serverId);
    }, [serverId]);

    return (
        <div className="flex h-screen bg-white/60 backdrop-blur-sm">
            <AppSidebar />
            <div className="flex flex-col flex-1 overflow-hidden">
                <AppTopbar
                    title={currentServer?.name ?? "Serveur"}
                    showLeft={showChannels}
                    showRight={showMembers}
                    onToggleLeft={() => setShowChannels(!showChannels)}
                    onToggleRight={() => setShowMembers(!showMembers)}
                />
                <div className="flex flex-1 overflow-hidden">
                    {showChannels && <ChannelSidebar serverId={serverId} />}
                    <div className="flex flex-1 items-center justify-center">
                        <p className="text-gray-400 text-sm">Channel à venir</p>
                    </div>
                    {showMembers && <MemberSidebar />}
                </div>
            </div>
        </div>
    );
}
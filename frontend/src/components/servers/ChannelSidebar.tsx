"use client";

import { useEffect, useState } from "react";
import { useRouter } from "next/navigation";
import { Settings, Pencil, Trash2, Plus } from "lucide-react";
import { useServerStore } from "@/store/serverStore";
import { useChannelStore } from "@/store/channelStore";
import { useChannels } from "@/hooks/useChannels";
import { useAuthStore } from "@/store/authStore";

export const ChannelSidebar = ({ serverId }: { serverId: string }) => {
    const { currentServer, members } = useServerStore();
    const { channels, currentChannel, setCurrentChannel } = useChannelStore();
    const { listChannels, createChannel, updateChannel, deleteChannel } = useChannels();
    const { user } = useAuthStore();
    const router = useRouter();

    const [isCreating, setIsCreating] = useState(false);
    const [newChannelName, setNewChannelName] = useState("");
    const [createError, setCreateError] = useState<string | null>(null);

    const [editingChannelId, setEditingChannelId] = useState<string | null>(null);
    const [editingName, setEditingName] = useState("");
    const [editError, setEditError] = useState<string | null>(null);

    const [hoveredChannelId, setHoveredChannelId] = useState<string | null>(null);

    const currentMember = members.find((m) => m.user_id === user?.id);
    const canManage = currentMember?.role === "owner" || currentMember?.role === "admin";

    useEffect(() => {
        listChannels(serverId);
    }, [serverId]);

    const handleCreate = async () => {
        if (!newChannelName.trim()) return;
        setCreateError(null);
        try {
            await createChannel(serverId, { name: newChannelName.trim() });
            setNewChannelName("");
            setIsCreating(false);
        } catch (err) {
            setCreateError(err instanceof Error ? err.message : "Erreur");
        }
    };

    const handleEdit = async (channelId: string) => {
        if (!editingName.trim()) return;
        setEditError(null);
        try {
            await updateChannel(channelId, { name: editingName.trim() });
            setEditingChannelId(null);
            setEditingName("");
        } catch (err) {
            setEditError(err instanceof Error ? err.message : "Erreur");
        }
    };

    const handleDelete = async (channelId: string) => {
        try {
            await deleteChannel(channelId);
            if (currentChannel?.id === channelId) setCurrentChannel(null);
        } catch (err) {
            console.error(err);
        }
    };

    return (
        <div className="flex flex-col w-60 h-screen bg-gradient-to-br from-[#f0eeff] via-[#e8e4ff] to-[#ddd6ff] border-r border-white/40">
            <div className="flex items-center justify-between px-4 py-4 border-b border-white/30">
                <h2 className="font-semibold text-gray-700 truncate">
                    {currentServer?.name ?? "Serveur"}
                </h2>
                {canManage && (
                    <button
                        onClick={() => router.push(`/servers/${serverId}/settings`)}
                        title="Paramètres"
                        className="text-gray-400 hover:text-[#7C65F0] transition-colors"
                    >
                        <Settings size={16} />
                    </button>
                )}
            </div>

            <div className="flex flex-col px-2 py-3 gap-1">
                <div className="flex items-center justify-between px-2 mb-1">
                    <span className="text-xs font-semibold text-gray-400 uppercase">
                        Channels
                    </span>
                    {canManage && (
                        <button
                            onClick={() => setIsCreating(true)}
                            title="Créer un channel"
                            className="text-gray-400 hover:text-[#7C65F0] transition-colors"
                        >
                            <Plus size={16} />
                        </button>
                    )}
                </div>

                {isCreating && (
                    <div className="flex flex-col gap-1 px-2 mb-1">
                        <input
                            autoFocus
                            type="text"
                            value={newChannelName}
                            onChange={(e) => setNewChannelName(e.target.value)}
                            onKeyDown={(e) => {
                                if (e.key === "Enter") handleCreate();
                                if (e.key === "Escape") {
                                    setIsCreating(false);
                                    setNewChannelName("");
                                    setCreateError(null);
                                }
                            }}
                            className="w-full px-2 py-1 text-sm rounded-lg border border-[#7C65F0]/30 bg-white/60 focus:outline-none focus:border-[#7C65F0]"
                        />
                        {createError && <span className="text-xs text-red-500">{createError}</span>}
                        <div className="flex gap-1">
                            <button
                                onClick={handleCreate}
                                className="flex-1 text-xs py-1 rounded-lg bg-[#7C65F0] text-white hover:bg-[#8570e2] transition-colors"
                            >
                                Créer
                            </button>
                            <button
                                onClick={() => {
                                    setIsCreating(false);
                                    setNewChannelName("");
                                    setCreateError(null);
                                }}
                                className="flex-1 text-xs py-1 rounded-lg bg-white/40 text-gray-500 hover:bg-white/60 transition-colors"
                            >
                                Annuler
                            </button>
                        </div>
                    </div>
                )}

                {channels.length === 0 && (
                    <span className="text-xs text-gray-400 px-2">
                        Aucun channel
                    </span>
                )}

                {channels.map((channel) => (
                    <div
                        key={channel.id}
                        onMouseEnter={() => setHoveredChannelId(channel.id)}
                        onMouseLeave={() => setHoveredChannelId(null)}
                        className="relative"
                    >
                        {editingChannelId === channel.id ? (
                            <div className="flex flex-col gap-1 px-2">
                                <input
                                    autoFocus
                                    type="text"
                                    value={editingName}
                                    onChange={(e) => setEditingName(e.target.value)}
                                    onKeyDown={(e) => {
                                        if (e.key === "Enter") handleEdit(channel.id);
                                        if (e.key === "Escape") {
                                            setEditingChannelId(null);
                                            setEditingName("");
                                            setEditError(null);
                                        }
                                    }}
                                    className="w-full px-2 py-1 text-sm rounded-lg border border-[#7C65F0]/30 bg-white/60 focus:outline-none focus:border-[#7C65F0]"
                                />
                                {editError && <span className="text-xs text-red-500">{editError}</span>}
                            </div>
                        ) : (
                            <button
                                onClick={() => setCurrentChannel(channel)}
                                className={`flex items-center gap-2 px-2 py-1.5 rounded-lg text-sm font-medium transition-colors w-full ${currentChannel?.id === channel.id
                                        ? "bg-[#7C65F0]/20 text-[#7C65F0]"
                                        : "text-gray-600 hover:bg-white/40"
                                    }`}
                            >
                                <span className="text-gray-400">#</span>
                                <span className="flex-1 text-left truncate">{channel.name}</span>
                                {canManage && hoveredChannelId === channel.id && (
                                    <div className="flex items-center gap-1 ml-auto">
                                        <span
                                            role="button"
                                            onClick={(e) => {
                                                e.stopPropagation();
                                                setEditingChannelId(channel.id);
                                                setEditingName(channel.name);
                                            }}
                                            className="text-gray-400 hover:text-[#7C65F0] transition-colors"
                                            title="Renommer"
                                        >
                                            <Pencil size={14} />
                                        </span>
                                        <span
                                            role="button"
                                            onClick={(e) => {
                                                e.stopPropagation();
                                                handleDelete(channel.id);
                                            }}
                                            className="text-gray-400 hover:text-red-400 transition-colors"
                                            title="Supprimer"
                                        >
                                            <Trash2 size={14} />
                                        </span>
                                    </div>
                                )}
                            </button>
                        )}
                    </div>
                ))}
            </div>
        </div>
    );
};
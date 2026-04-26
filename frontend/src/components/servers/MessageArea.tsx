"use client";

import { useEffect, useRef, useState } from "react";
import { useParams } from "next/navigation";
import { useMessages } from "@/hooks/useMessages";
import { useTyping } from "@/hooks/useTyping";
import { useAuthStore } from "@/store/authStore";
import { useChannelStore } from "@/store/channelStore";
import { useServerStore } from "@/store/serverStore";
import { Pencil, Trash2, Send } from "lucide-react";

export const MessageArea = () => {
    const params = useParams();
    const serverId = params.id as string;
    const { currentChannel } = useChannelStore();
    const { messages, listMessages, sendMessage, updateMessage, deleteMessage } = useMessages();
    const { user } = useAuthStore();
    const { members } = useServerStore();
    const { typingUsers, notifyTyping } = useTyping(serverId, currentChannel?.id);

    const [content, setContent] = useState("");
    const [editingMessageId, setEditingMessageId] = useState<string | null>(null);
    const [editingContent, setEditingContent] = useState("");
    const [hoveredMessageId, setHoveredMessageId] = useState<string | null>(null);

    const bottomRef = useRef<HTMLDivElement>(null);

    const currentMember = members.find((m) => m.user_id === user?.id);
    const canModerate = currentMember?.role === "owner" || currentMember?.role === "admin";

    useEffect(() => {
        if (!currentChannel) return;
        listMessages(currentChannel.id);
    }, [currentChannel?.id]);

    useEffect(() => {
        bottomRef.current?.scrollIntoView({ behavior: "smooth" });
    }, [messages]);

    const handleSend = async () => {
        if (!content.trim() || !currentChannel) return;
        try {
            await sendMessage(currentChannel.id, { content: content.trim() });
            setContent("");
        } catch (err) {
            console.error(err);
        }
    };

    const handleEdit = async (messageId: string) => {
        if (!editingContent.trim()) return;
        try {
            await updateMessage(messageId, { content: editingContent.trim() });
            setEditingMessageId(null);
            setEditingContent("");
        } catch (err) {
            console.error(err);
        }
    };

    const handleDelete = async (messageId: string) => {
        try {
            await deleteMessage(messageId);
        } catch (err) {
            console.error(err);
        }
    };

    const typingLabel = (() => {
        if (typingUsers.length === 0) return null;
        if (typingUsers.length === 1) return `${typingUsers[0].username} est en train d'écrire...`;
        if (typingUsers.length === 2) return `${typingUsers[0].username} et ${typingUsers[1].username} sont en train d'écrire...`;
        return "Plusieurs personnes sont en train d'écrire...";
    })();

    if (!currentChannel) {
        return (
            <div className="flex flex-1 items-center justify-center">
                <p className="text-gray-400 text-sm">Sélectionnez un channel pour commencer</p>
            </div>
        );
    }

    return (
        <div className="flex flex-col flex-1 overflow-hidden bg-white">
            <div className="px-4 py-3 border-b border-gray-100">
                <span className="text-gray-400 mr-1">#</span>
                <span className="font-semibold text-gray-700">{currentChannel.name}</span>
            </div>

            <div className="flex flex-col flex-1 overflow-y-auto px-4 py-3 gap-3">
                {messages.length === 0 && (
                    <div className="flex flex-1 items-center justify-center">
                        <p className="text-gray-400 text-sm">Aucun message pour l'instant</p>
                    </div>
                )}

                {messages.map((message) => {
                    const isOwn = message.user_id === user?.id;

                    return (
                        <div
                            key={message.id}
                            onMouseEnter={() => setHoveredMessageId(message.id)}
                            onMouseLeave={() => setHoveredMessageId(null)}
                            className={`flex items-end gap-2 ${isOwn ? "flex-row-reverse" : "flex-row"}`}
                        >
                            {!isOwn && (
                                <div className="w-7 h-7 rounded-full bg-[#7C65F0]/20 flex items-center justify-center text-[#7C65F0] font-semibold text-xs flex-shrink-0">
                                    {message.username[0].toUpperCase()}
                                </div>
                            )}

                            <div className={`flex flex-col max-w-[65%] ${isOwn ? "items-end" : "items-start"}`}>
                                {!isOwn && (
                                    <span className="text-xs font-semibold text-gray-500 mb-0.5 px-1">
                                        {message.username}
                                    </span>
                                )}

                                {editingMessageId === message.id ? (
                                    <div className="flex flex-col gap-1 w-full">
                                        <textarea
                                            autoFocus
                                            value={editingContent}
                                            onChange={(e) => setEditingContent(e.target.value)}
                                            onKeyDown={(e) => {
                                                if (e.key === "Enter" && !e.shiftKey) {
                                                    e.preventDefault();
                                                    handleEdit(message.id);
                                                }
                                            }}
                                            onBlur={() => {
                                                setEditingMessageId(null);
                                                setEditingContent("");
                                            }}
                                            className="w-full px-3 py-1.5 text-sm rounded-xl border border-[#7C65F0]/30 bg-white focus:outline-none focus:border-[#7C65F0] resize-none [field-sizing:content]"
                                        />
                                        <span className="text-xs text-gray-400 px-1">
                                            Entrée pour sauvegarder
                                        </span>
                                    </div>
                                ) : (
                                    <div
                                        className={`px-3 py-2 rounded-2xl text-sm break-words whitespace-pre-wrap ${isOwn
                                            ? "bg-[#7C65F0]/95 text-white rounded-br-sm"
                                            : "bg-gray-100 text-gray-600 rounded-bl-sm"
                                            }`}
                                    >
                                        {message.content}
                                    </div>
                                )}

                                <div className="flex items-center gap-1 px-1 mt-0.5">
                                    <span className="text-xs text-gray-400">
                                        {new Date(message.created_at).toLocaleTimeString("fr-FR", {
                                            hour: "2-digit",
                                            minute: "2-digit",
                                        })}
                                    </span>
                                    {message.updated_at !== message.created_at && (
                                        <span className="text-xs text-gray-400 italic">(modifié)</span>
                                    )}
                                </div>
                            </div>

                            {hoveredMessageId === message.id && editingMessageId !== message.id && (
                                <div className={`flex items-center gap-1 ${isOwn ? "flex-row-reverse" : "flex-row"}`}>
                                    {isOwn && (
                                        <button
                                            onClick={() => {
                                                setEditingMessageId(message.id);
                                                setEditingContent(message.content);
                                            }}
                                            className="text-gray-400 hover:text-[#7C65F0] transition-colors p-1"
                                            title="Modifier"
                                        >
                                            <Pencil size={13} />
                                        </button>
                                    )}
                                    {(isOwn || canModerate) && (
                                        <button
                                            onClick={() => handleDelete(message.id)}
                                            className="text-gray-400 hover:text-red-400 transition-colors p-1"
                                            title="Supprimer"
                                        >
                                            <Trash2 size={13} />
                                        </button>
                                    )}
                                </div>
                            )}
                        </div>
                    );
                })}
                <div ref={bottomRef} />
            </div>

            <div className="px-4 pt-1 h-5">
                {typingLabel && (
                    <span className="text-xs text-gray-400 italic">{typingLabel}</span>
                )}
            </div>

            <div className="px-4 py-3 border-t border-gray-100">
                <div className="flex items-center gap-2 px-3 py-2 rounded-xl border border-gray-200 bg-white focus-within:border-[#7C65F0] transition-colors">
                    <textarea
                        value={content}
                        onChange={(e) => {
                            setContent(e.target.value);
                            if (e.target.value.trim().length > 0) notifyTyping();
                        }}
                        onKeyDown={(e) => {
                            if (e.key === "Enter" && !e.shiftKey) {
                                e.preventDefault();
                                handleSend();
                            }
                        }}
                        placeholder={`Message #${currentChannel.name}`}
                        className="flex-1 text-sm text-gray-700 bg-transparent focus:outline-none resize-none [field-sizing:content] max-h-40"
                    />
                    <button
                        onClick={handleSend}
                        disabled={!content.trim()}
                        className="text-gray-400 hover:text-[#7C65F0] transition-colors disabled:opacity-30"
                    >
                        <Send size={16} />
                    </button>
                </div>
            </div>
        </div>
    );
};
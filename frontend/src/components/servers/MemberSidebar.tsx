"use client";

import { useState, useRef, useEffect } from "react";
import { useParams } from "next/navigation";
import { MoreVertical, UserX, ShieldOff } from "lucide-react";
import { useServerStore } from "@/store/serverStore";
import { useRealtimeStore } from "@/store/realtimeStore";
import { useAuthStore } from "@/store/authStore";
import { kickMember, banMember } from "@/lib/api";
import { MemberRole, MemberDetailResponse } from "@/types/server";
import { Modal } from "@/components/ui/Modal";
import { Button } from "@/components/ui/Button";
import { Input } from "@/components/ui/Input";

const RoleBadge = ({ role }: { role: MemberRole }) => {
    if (role === "member") return null;
    return (
        <span className={`text-xs px-1.5 py-0.5 rounded font-medium ${role === "owner"
            ? "bg-[#7C65F0]/20 text-[#7C65F0]"
            : "bg-gray-100 text-gray-500"
            }`}>
            {role === "owner" ? "owner" : "admin"}
        </span>
    );
};

const canKick = (actorRole: MemberRole, targetRole: MemberRole): boolean => {
    if (targetRole === "owner") return false;
    if (actorRole === "owner") return true;
    if (actorRole === "admin" && targetRole === "member") return true;
    return false;
};

const DURATION_PRESETS = [
    { label: "1 jour", value: "1" },
    { label: "7 jours", value: "7" },
    { label: "30 jours", value: "30" },
    { label: "Permanent", value: "" },
];

export const MemberSidebar = () => {
    const params = useParams();
    const serverId = params.id as string;
    const { members, removeMember } = useServerStore();
    const currentUser = useAuthStore((state) => state.user);
    const onlineSet = useRealtimeStore((state) => state.online.get(serverId));

    const actorRole = members.find((m) => m.user_id === currentUser?.id)?.role ?? null;

    const [hoveredId, setHoveredId] = useState<string | null>(null);
    const [menuOpenId, setMenuOpenId] = useState<string | null>(null);
    const [banModal, setBanModal] = useState<{ userId: string; username: string } | null>(null);
    const [banReason, setBanReason] = useState("");
    const [banDays, setBanDays] = useState("");
    const [customDays, setCustomDays] = useState("");
    const menuRef = useRef<HTMLDivElement>(null);

    useEffect(() => {
        if (!menuOpenId) return;
        const handleClick = (e: MouseEvent) => {
            if (menuRef.current && !menuRef.current.contains(e.target as Node)) {
                setMenuOpenId(null);
            }
        };
        document.addEventListener("mousedown", handleClick);
        return () => document.removeEventListener("mousedown", handleClick);
    }, [menuOpenId]);

    const resetBanModal = () => {
        setBanModal(null);
        setBanReason("");
        setBanDays("");
        setCustomDays("");
    };

    const handleKick = async (userId: string) => {
        setMenuOpenId(null);
        try {
            await kickMember(serverId, userId);
            removeMember(serverId, userId);
        } catch (e) {
            console.error("Kick failed", e);
        }
    };

    const handleBan = async () => {
        if (!banModal) return;
        let days: number | undefined;
        if (banDays === "custom") {
            days = customDays ? parseInt(customDays) : undefined;
        } else if (banDays !== "") {
            days = parseInt(banDays);
        }
        try {
            await banMember(serverId, banModal.userId, banReason || undefined, days);
            removeMember(serverId, banModal.userId);
        } catch (e) {
            console.error("Ban failed", e);
        } finally {
            resetBanModal();
        }
    };

    const sortedMembers = [...members].sort((a: MemberDetailResponse, b: MemberDetailResponse) => {
        const aOnline = onlineSet?.has(a.user_id) ?? false;
        const bOnline = onlineSet?.has(b.user_id) ?? false;
        if (aOnline !== bOnline) return aOnline ? -1 : 1;
        return a.username.localeCompare(b.username);
    });

    const onlineMembers = sortedMembers.filter((m) => onlineSet?.has(m.user_id));
    const offlineMembers = sortedMembers.filter((m) => !onlineSet?.has(m.user_id));

    const renderMember = (member: MemberDetailResponse, isOnline: boolean) => {
        const showMenu = actorRole !== null && canKick(actorRole, member.role);
        const isHovered = hoveredId === member.user_id;
        const isMenuOpen = menuOpenId === member.user_id;

        return (
            <div
                key={member.user_id}
                className="relative flex items-center gap-2 px-2 py-1.5 rounded-lg hover:bg-white/40 transition-colors"
                onMouseEnter={() => setHoveredId(member.user_id)}
                onMouseLeave={() => setHoveredId(null)}
            >
                <div className="relative flex-shrink-0">
                    <div className={`w-8 h-8 rounded-full bg-[#7C65F0]/20 flex items-center justify-center text-[#7C65F0] font-bold text-xs ${!isOnline ? "opacity-60" : ""}`}>
                        {member.username[0].toUpperCase()}
                    </div>
                    {isOnline && (
                        <span className="absolute bottom-0 right-0 w-2.5 h-2.5 bg-green-500 rounded-full border-2 border-[#e8e4ff]" />
                    )}
                </div>
                <span className={`text-sm truncate flex-1 ${isOnline ? "text-gray-600" : "text-gray-400"}`}>
                    {member.username}
                </span>
                {showMenu && isHovered ? (
                    <div ref={menuRef} className="relative">
                        <button
                            onClick={() => setMenuOpenId(isMenuOpen ? null : member.user_id)}
                            className="p-1 rounded hover:bg-white/60 text-gray-400 hover:text-gray-600 transition-colors"
                        >
                            <MoreVertical size={14} />
                        </button>
                        {isMenuOpen && (
                            <div className="absolute right-0 top-6 z-50 bg-white rounded-lg shadow-lg border border-gray-100 py-1 min-w-[130px]">
                                <button
                                    onClick={() => handleKick(member.user_id)}
                                    className="flex items-center gap-2 w-full px-3 py-2 text-sm text-red-500 hover:bg-red-50 transition-colors"
                                >
                                    <UserX size={14} />
                                    Expulser
                                </button>
                                <button
                                    onClick={() => { setMenuOpenId(null); setBanModal({ userId: member.user_id, username: member.username }); }}
                                    className="flex items-center gap-2 w-full px-3 py-2 text-sm text-red-500 hover:bg-red-50 transition-colors"
                                >
                                    <ShieldOff size={14} />
                                    Bannir
                                </button>
                            </div>
                        )}
                    </div>
                ) : (
                    <RoleBadge role={member.role} />
                )}
            </div>
        );
    };

    return (
        <div className="flex flex-col w-60 h-full bg-gradient-to-br from-[#f0eeff] via-[#e8e4ff] to-[#ddd6ff] border-l border-white/40">
            <div className="px-4 py-4 border-b border-white/30">
                <h2 className="font-semibold text-gray-700 text-center">
                    Membres · {members.length}
                </h2>
            </div>

            <div className="flex flex-col px-2 py-3 gap-2 overflow-y-auto">

                {onlineMembers.length > 0 && (
                    <>
                        <span className="text-xs font-semibold text-gray-400 uppercase px-2">
                            En ligne — {onlineMembers.length}
                        </span>
                        {onlineMembers.map((member) => renderMember(member, true))}
                    </>
                )}
                
                {offlineMembers.length > 0 && (
                    <>
                        <span className="text-xs font-semibold text-gray-400 uppercase px-2 mt-2">
                            Hors ligne — {offlineMembers.length}
                        </span>
                        {offlineMembers.map((member) => renderMember(member, false))}
                    </>
                )}

            </div>

            <Modal
                isOpen={!!banModal}
                onClose={resetBanModal}
                title={`Bannir ${banModal?.username ?? ""}`}
            >
                <div className="flex flex-col gap-4">
                    <Input
                        label="Raison (optionnel)"
                        value={banReason}
                        onChange={(e) => setBanReason(e.target.value)}
                    />
                    <div className="flex flex-col gap-1">
                        <label className="text-sm font-medium text-gray-600">Durée</label>
                        <div className="grid grid-cols-2 gap-2">
                            {DURATION_PRESETS.map((opt) => (
                                <button
                                    key={opt.label}
                                    onClick={() => setBanDays(opt.value)}
                                    className={`px-3 py-2 text-sm rounded-lg border font-medium transition-colors ${banDays === opt.value
                                            ? "bg-[#7C65F0] text-white border-[#7C65F0] shadow-lg shadow-[#9580f2]/20"
                                            : "bg-white/40 text-gray-600 border-white/60 hover:bg-[#7C65F0] hover:text-white"
                                        }`}
                                >
                                    {opt.label}
                                </button>
                            ))}
                        </div>
                        <button
                            onClick={() => setBanDays("custom")}
                            className={`mt-1 px-3 py-2 text-sm rounded-lg border font-medium transition-colors ${banDays === "custom"
                                    ? "bg-[#7C65F0] text-white border-[#7C65F0] shadow-lg shadow-[#9580f2]/20"
                                    : "bg-white/40 text-gray-600 border-white/60 hover:bg-[#7C65F0] hover:text-white"
                                }`}
                        >
                            Durée personnalisée (en jours)
                        </button>
                        {banDays === "custom" && (
                            <Input
                                value={customDays}
                                onChange={(e) => setCustomDays(e.target.value.replace(/\D/g, ""))}
                                autoFocus
                            />
                        )}
                    </div>
                    <Button variant="danger" onClick={handleBan} className="w-full mt-2">
                        Bannir
                    </Button>
                </div>
            </Modal>
        </div>
    );
};
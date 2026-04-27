"use client";

import { useParams } from "next/navigation";
import { useServerStore } from "@/store/serverStore";
import { useRealtimeStore } from "@/store/realtimeStore";
import { MemberRole, MemberDetailResponse } from "@/types/server";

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

export const MemberSidebar = () => {
    const params = useParams();
    const serverId = params.id as string;
    const { members } = useServerStore();
    const onlineSet = useRealtimeStore((state) => state.online.get(serverId));

    const sortedMembers = [...members].sort((a: MemberDetailResponse, b: MemberDetailResponse) => {
        const aOnline = onlineSet?.has(a.user_id) ?? false;
        const bOnline = onlineSet?.has(b.user_id) ?? false;
        if (aOnline !== bOnline) return aOnline ? -1 : 1;
        return a.username.localeCompare(b.username);
    });

    const onlineMembers = sortedMembers.filter((m) => onlineSet?.has(m.user_id));
    const offlineMembers = sortedMembers.filter((m) => !onlineSet?.has(m.user_id));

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

                        {onlineMembers.map((member) => {
                            const isOnline = true;
                            return (
                                <div
                                    key={member.user_id}
                                    className="flex items-center gap-2 px-2 py-1.5 rounded-lg hover:bg-white/40 transition-colors"
                                >
                                    <div className="relative flex-shrink-0">
                                        <div className="w-8 h-8 rounded-full bg-[#7C65F0]/20 flex items-center justify-center text-[#7C65F0] font-bold text-xs">
                                            {member.username[0].toUpperCase()}
                                        </div>
                                        {isOnline && (
                                            <span className="absolute bottom-0 right-0 w-2.5 h-2.5 bg-green-500 rounded-full border-2 border-[#e8e4ff]" />
                                        )}
                                    </div>
                                    <span className="text-sm text-gray-600 truncate flex-1">
                                        {member.username}
                                    </span>
                                    <RoleBadge role={member.role} />
                                </div>
                            );
                        })}
                    </>
                )}

                {offlineMembers.length > 0 && (
                    <>
                        <span className="text-xs font-semibold text-gray-400 uppercase px-2 mt-2">
                            Hors ligne — {offlineMembers.length}
                        </span>

                        {offlineMembers.map((member) => (
                            <div
                                key={member.user_id}
                                className="flex items-center gap-2 px-2 py-1.5 rounded-lg hover:bg-white/40 transition-colors"
                            >
                                <div className="relative flex-shrink-0">
                                    <div className="w-8 h-8 rounded-full bg-[#7C65F0]/20 flex items-center justify-center text-[#7C65F0] font-bold text-xs opacity-60">
                                        {member.username[0].toUpperCase()}
                                    </div>
                                </div>
                                <span className="text-sm text-gray-400 truncate flex-1">
                                    {member.username}
                                </span>
                                <RoleBadge role={member.role} />
                            </div>
                        ))}
                    </>
                )}

            </div>
        </div>
    );
};
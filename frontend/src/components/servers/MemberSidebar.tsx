"use client";

import { useServerStore } from "@/store/serverStore";
import { MemberRole } from "@/types/server";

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
    const { members } = useServerStore();

    return (
        <div className="flex flex-col w-60 h-screen bg-gradient-to-br from-[#f0eeff] via-[#e8e4ff] to-[#ddd6ff] border-l border-white/40">
            <div className="px-4 py-4 border-b border-white/30">
                <h2 className="font-semibold text-gray-700">
                    Membres · {members.length}
                </h2>
            </div>
            <div className="flex flex-col px-2 py-3 gap-1 overflow-y-auto">
                {members.map((member) => (
                    <div
                        key={member.user_id}
                        className="flex items-center gap-2 px-2 py-1.5 rounded-lg hover:bg-white/40 transition-colors"
                    >
                        <div className="w-8 h-8 rounded-full bg-[#7C65F0]/20 flex items-center justify-center text-[#7C65F0] font-bold text-xs flex-shrink-0">
                            {member.username[0].toUpperCase()}
                        </div>
                        <span className="text-sm text-gray-600 truncate flex-1">
                            {member.username}
                        </span>
                        <RoleBadge role={member.role} />
                    </div>
                ))}
            </div>
        </div>
    );
};
import { create } from "zustand";
import { ServerResponse, ServerDetailResponse, MemberRole, MemberDetailResponse } from "@/types/server";

interface ServerState {
    servers: ServerResponse[];
    currentServer: ServerDetailResponse | null;
    members: MemberDetailResponse[];
    setServers: (servers: ServerResponse[]) => void;
    setCurrentServer: (server: ServerDetailResponse | null) => void;
    addServer: (server: ServerResponse) => void;
    removeServer: (serverId: string) => void;
    editServer: (server: ServerResponse) => void;
    setMembers: (members: MemberDetailResponse[]) => void;
    addMember: (member: MemberDetailResponse) => void;
    removeMember: (serverId: string, userId: string) => void;
    editMember: (serverId: string, userId: string, role: MemberRole) => void;
}

export const useServerStore = create<ServerState>((set) => ({
    servers: [],
    currentServer: null,
    members: [],
    setServers: (servers) => set({ servers }),
    setCurrentServer: (server) => set({ currentServer: server }),
    addServer: (server) => set((state) =>
        state.servers.some((s) => s.id === server.id)
            ? state
            : { servers: [...state.servers, server] }
    ),
    removeServer: (serverId) => set((state) => ({ servers: state.servers.filter((s) => s.id !== serverId) })),
    editServer: (server) => set((state) => ({ servers: state.servers.map((s) => s.id === server.id ? server : s) })),
    setMembers: (members) => set({ members }),
    addMember: (member) => set((state) =>
        state.members.some((m) => m.server_id === member.server_id && m.user_id === member.user_id)
            ? state
            : { members: [...state.members, member] }
    ),
    removeMember: (serverId, userId) => set((state) => ({ members: state.members.filter((m) => !(m.server_id === serverId && m.user_id === userId)) })),
    editMember: (serverId, userId, role) => set((state) => ({ members: state.members.map((m) => m.server_id === serverId && m.user_id === userId ? { ...m, role } : m) })),
}));
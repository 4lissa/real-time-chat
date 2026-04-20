import { create } from "zustand";
import { ServerResponse, ServerDetailResponse, MemberRole, MemberResponse } from "@/types/server";

interface ServerState {
    servers: ServerResponse[];
    currentServer: ServerDetailResponse | null;
    members: MemberResponse[];
    setServers: (servers: ServerResponse[]) => void;
    setCurrentServer: (server: ServerDetailResponse | null) => void;
    addServer: (server: ServerResponse) => void;
    removeServer: (serverId: string) => void;
    editServer: (server: ServerResponse) => void;
    setMembers: (members: MemberResponse[]) => void;
    addMember: (member: MemberResponse) => void;
    removeMember: (userId: string) => void;
    editMember: (userId: string, role: MemberRole) => void;
}

export const useServerStore = create<ServerState>((set) => ({
    servers: [],
    currentServer: null,
    members: [],
    setServers: (servers) => set({ servers }),
    setCurrentServer: (server) => set({ currentServer: server }),
    addServer: (server) => set((state) => ({ servers: [...state.servers, server] })),
    removeServer: (serverId) => set((state) => ({ servers: state.servers.filter((s) => s.id !== serverId) })),
    editServer: (server) => set((state) => ({
        servers: state.servers.map((s) => s.id === server.id ? server : s),
    })),
    setMembers: (members) => set({ members }),
    addMember: (member) => set((state) => ({ members: [...state.members, member] })),
    removeMember: (userId) => set((state) => ({ members: state.members.filter((m) => m.user_id !== userId) })),
    editMember: (userId, role) => set((state) => ({
        members: state.members.map((m) => m.user_id === userId ? { ...m, role } : m),
    })),
}));
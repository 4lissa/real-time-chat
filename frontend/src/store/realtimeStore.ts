import { create } from "zustand";

interface RealtimeState {
    online: Map<string, Set<string>>;
    setSnapshot: (serverId: string, userIds: string[]) => void;
    setOnline: (serverId: string, userId: string) => void;
    setOffline: (serverId: string, userId: string) => void;
    clearServer: (serverId: string) => void;
    isOnline: (serverId: string, userId: string) => boolean;
}

export const useRealtimeStore = create<RealtimeState>((set, get) => ({
    online: new Map(),
    setSnapshot: (serverId, userIds) => set((state) => {
        const next = new Map(state.online);
        next.set(serverId, new Set(userIds));
        return { online: next };
    }),
    setOnline: (serverId, userId) => set((state) => {
        const next = new Map(state.online);
        const set_ = new Set(next.get(serverId) ?? []);
        set_.add(userId);
        next.set(serverId, set_);
        return { online: next };
    }),
    setOffline: (serverId, userId) => set((state) => {
        const existing = state.online.get(serverId);
        if (!existing || !existing.has(userId)) return state;
        const next = new Map(state.online);
        const set_ = new Set(existing);
        set_.delete(userId);
        next.set(serverId, set_);
        return { online: next };
    }),
    clearServer: (serverId) => set((state) => {
        if (!state.online.has(serverId)) return state;
        const next = new Map(state.online);
        next.delete(serverId);
        return { online: next };
    }),
    isOnline: (serverId, userId) => {
        return get().online.get(serverId)?.has(userId) ?? false;
    },
}));
import { create } from "zustand";

const TYPING_TTL_MS = 5000;

interface TypingEntry {
    username: string;
    expiresAt: number;
}

interface RealtimeState {
    online: Map<string, Set<string>>;
    typing: Map<string, Map<string, TypingEntry>>;
    setSnapshot: (serverId: string, userIds: string[]) => void;
    setOnline: (serverId: string, userId: string) => void;
    setOffline: (serverId: string, userId: string) => void;
    clearServer: (serverId: string) => void;
    isOnline: (serverId: string, userId: string) => boolean;
    setTyping: (channelId: string, userId: string, username: string) => void;
    pruneExpiredTyping: () => void;
}

export const useRealtimeStore = create<RealtimeState>((set, get) => ({
    online: new Map(),
    typing: new Map(),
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
        const onlineHas = state.online.has(serverId);
        if (!onlineHas) return state;
        const nextOnline = new Map(state.online);
        nextOnline.delete(serverId);
        return { online: nextOnline };
    }),
    isOnline: (serverId, userId) => {
        return get().online.get(serverId)?.has(userId) ?? false;
    },
    setTyping: (channelId, userId, username) => set((state) => {
        const next = new Map(state.typing);
        const channelMap = new Map(next.get(channelId) ?? []);
        channelMap.set(userId, { username, expiresAt: Date.now() + TYPING_TTL_MS });
        next.set(channelId, channelMap);
        return { typing: next };
    }),
    pruneExpiredTyping: () => set((state) => {
        const now = Date.now();
        let mutated = false;
        const next = new Map(state.typing);
        for (const [channelId, channelMap] of next) {
            const filtered = new Map<string, TypingEntry>();
            for (const [userId, entry] of channelMap) {
                if (entry.expiresAt > now) filtered.set(userId, entry);
                else mutated = true;
            }
            if (filtered.size === 0) {
                next.delete(channelId);
                mutated = true;
            } else if (filtered.size !== channelMap.size) {
                next.set(channelId, filtered);
            }
        }
        return mutated ? { typing: next } : state;
    }),
}));
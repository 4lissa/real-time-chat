import { useCallback, useEffect, useMemo, useRef } from "react";
import { useRealtimeStore } from "@/store/realtimeStore";
import { useAuthStore } from "@/store/authStore";
import { useWebSocket } from "@/providers/WebSocketProvider";

const TYPING_THROTTLE_MS = 3000;

export const useTyping = (serverId: string | undefined, channelId: string | undefined) => {
    const { user } = useAuthStore();
    const { sendMessage } = useWebSocket();
    const lastSentRef = useRef<number>(0);

    useEffect(() => {
        lastSentRef.current = 0;
    }, [channelId]);

    const channelMap = useRealtimeStore((state) => channelId ? state.typing.get(channelId) : undefined);

    const typingUsers = useMemo(() => {
        if (!channelMap || !user) return [];
        const result: { user_id: string; username: string }[] = [];
        for (const [userId, entry] of channelMap) {
            if (userId !== user.id) result.push({ user_id: userId, username: entry.username });
        }
        return result;
    }, [channelMap, user]);

    const notifyTyping = useCallback(() => {
        if (!serverId || !channelId) return;
        const now = Date.now();
        if (now - lastSentRef.current < TYPING_THROTTLE_MS) return;
        lastSentRef.current = now;
        sendMessage({ type: "typing_start", server_id: serverId, channel_id: channelId });
    }, [serverId, channelId, sendMessage]);

    return { typingUsers, notifyTyping };
};
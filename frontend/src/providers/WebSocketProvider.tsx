"use client";

import { createContext, useCallback, useContext, useEffect, useRef } from "react";
import { useRouter } from "next/navigation";
import { useServerStore } from "@/store/serverStore";
import { useChannelStore } from "@/store/channelStore";
import { useMessageStore } from "@/store/messageStore";
import { useRealtimeStore } from "@/store/realtimeStore";
import { getAccessToken } from "@/lib/auth";
import { getMe, SessionExpiredError } from "@/lib/api";
import { WsEvent, ClientMessage } from "@/types/ws";

const WS_URL = process.env.NEXT_PUBLIC_WS_URL;
const PING_INTERVAL = 30000;
const STABLE_CONNECTION_THRESHOLD = 60000;
const MAX_BACKOFF = 30000;
const TYPING_PRUNE_INTERVAL = 1000;

interface WebSocketContextValue {
    sendMessage: (msg: ClientMessage) => void;
}

const WebSocketContext = createContext<WebSocketContextValue | null>(null);

export const useWebSocket = () => {
    const ctx = useContext(WebSocketContext);
    if (!ctx) throw new Error("useWebSocket must be used within WebSocketProvider");
    return ctx;
};

export const WebSocketProvider = ({ children }: { children: React.ReactNode }) => {
    const router = useRouter();
    const wsRef = useRef<WebSocket | null>(null);
    const subscribedIdsRef = useRef<Set<string>>(new Set());
    const pendingMessagesRef = useRef<ClientMessage[]>([]);
    const isUnmountingRef = useRef(false);
    const attemptRef = useRef(0);
    const reconnectTimeoutRef = useRef<ReturnType<typeof setTimeout> | null>(null);
    const stableTimeoutRef = useRef<ReturnType<typeof setTimeout> | null>(null);
    const pingIntervalRef = useRef<ReturnType<typeof setInterval> | null>(null);
    const typingPruneIntervalRef = useRef<ReturnType<typeof setInterval> | null>(null);
    const unsubscribeStoreRef = useRef<(() => void) | null>(null);

    const sendMessage = useCallback((msg: ClientMessage) => {
        const ws = wsRef.current;
        if (ws && ws.readyState === WebSocket.OPEN) {
            ws.send(JSON.stringify(msg));
        } else {
            pendingMessagesRef.current.push(msg);
        }
    }, []);

    useEffect(() => {
        isUnmountingRef.current = false;

        const closeCurrentSocket = () => {
            const ws = wsRef.current;
            if (!ws) return;
            ws.onopen = null;
            ws.onmessage = null;
            ws.onerror = null;
            ws.onclose = null;
            ws.close();
            wsRef.current = null;
        };

        const sendWhenReady = (msg: ClientMessage) => {
            const ws = wsRef.current;
            if (ws && ws.readyState === WebSocket.OPEN) {
                ws.send(JSON.stringify(msg));
            } else {
                pendingMessagesRef.current.push(msg);
            }
        };

        const syncSubscriptions = (serverIds: string[]) => {
            const target = new Set(serverIds);
            const current = subscribedIdsRef.current;
            for (const id of target) {
                if (!current.has(id)) {
                    sendWhenReady({ type: "subscribe", server_id: id });
                    current.add(id);
                }
            }
            for (const id of current) {
                if (!target.has(id)) {
                    sendWhenReady({ type: "unsubscribe", server_id: id });
                    current.delete(id);
                    useRealtimeStore.getState().clearServer(id);
                }
            }
        };

        const scheduleReconnect = () => {
            if (isUnmountingRef.current) return;
            if (reconnectTimeoutRef.current) clearTimeout(reconnectTimeoutRef.current);
            const delay = Math.min(1000 * Math.pow(2, attemptRef.current), MAX_BACKOFF);
            attemptRef.current += 1;
            reconnectTimeoutRef.current = setTimeout(() => { connect(); }, delay);
        };

        const connect = async () => {
            if (isUnmountingRef.current) return;

            closeCurrentSocket();
            if (reconnectTimeoutRef.current) { clearTimeout(reconnectTimeoutRef.current); reconnectTimeoutRef.current = null; }

            try {
                await getMe();
            } catch (err) {
                if (err instanceof SessionExpiredError) {
                    router.push("/login");
                    return;
                }
            }

            if (isUnmountingRef.current) return;

            const token = getAccessToken();
            if (!token) {
                router.push("/login");
                return;
            }

            const ws = new WebSocket(`${WS_URL}/ws?token=${token}`);
            wsRef.current = ws;
            subscribedIdsRef.current.clear();

            ws.onopen = () => {
                if (wsRef.current !== ws) return;
                stableTimeoutRef.current = setTimeout(() => { attemptRef.current = 0; }, STABLE_CONNECTION_THRESHOLD);
                for (const msg of pendingMessagesRef.current) {
                    ws.send(JSON.stringify(msg));
                }
                pendingMessagesRef.current = [];
                syncSubscriptions(useServerStore.getState().servers.map((s) => s.id));
            };

            ws.onmessage = (event) => {
                if (wsRef.current !== ws) return;
                const wsEvent: WsEvent = JSON.parse(event.data);
                const { removeServer, editServer, addMember, removeMember, editMember, servers } = useServerStore.getState();
                const { addChannel, removeChannel, editChannel } = useChannelStore.getState();
                const { addMessage, removeMessage, editMessage } = useMessageStore.getState();
                const { setSnapshot, setOnline, setOffline, clearServer, setTyping } = useRealtimeStore.getState();

                switch (wsEvent.type) {
                    case "pong":
                        break;
                    case "server_deleted":
                        subscribedIdsRef.current.delete(wsEvent.server_id);
                        clearServer(wsEvent.server_id);
                        removeServer(wsEvent.server_id);
                        break;
                    case "server_updated": {
                        const existing = servers.find((s) => s.id === wsEvent.server_id);
                        if (existing) {
                            editServer({ ...existing, name: wsEvent.name });
                        }
                        break;
                    }
                    case "member_joined":
                        addMember({
                            server_id: wsEvent.server_id,
                            user_id: wsEvent.user_id,
                            username: wsEvent.username,
                            role: wsEvent.role as "owner" | "admin" | "member",
                            joined_at: wsEvent.joined_at,
                        });
                        break;
                    case "member_left":
                        removeMember(wsEvent.server_id, wsEvent.user_id);
                        setOffline(wsEvent.server_id, wsEvent.user_id);
                        break;
                    case "kicked":
                        subscribedIdsRef.current.delete(wsEvent.server_id);
                        clearServer(wsEvent.server_id);
                        removeServer(wsEvent.server_id);
                        router.push("/dm");
                        break;
                    case "banned":
                        subscribedIdsRef.current.delete(wsEvent.server_id);
                        clearServer(wsEvent.server_id);
                        removeServer(wsEvent.server_id);
                        router.push("/dm");
                        break;
                    case "role_updated":
                        editMember(wsEvent.server_id, wsEvent.user_id, wsEvent.role as "owner" | "admin" | "member");
                        break;
                    case "ownership_transferred":
                        editMember(wsEvent.server_id, wsEvent.new_owner_id, "owner");
                        editMember(wsEvent.server_id, wsEvent.old_owner_id, "member");
                        break;
                    case "channel_created":
                        addChannel({
                            id: wsEvent.channel_id,
                            server_id: wsEvent.server_id,
                            name: wsEvent.name,
                            created_at: new Date().toISOString(),
                        });
                        break;
                    case "channel_updated":
                        editChannel(wsEvent.channel_id, wsEvent.name);
                        break;
                    case "channel_deleted":
                        removeChannel(wsEvent.channel_id);
                        break;
                    case "message_sent":
                        addMessage({
                            id: wsEvent.message_id,
                            channel_id: wsEvent.channel_id,
                            user_id: wsEvent.user_id,
                            username: wsEvent.username,
                            content: wsEvent.content,
                            created_at: wsEvent.created_at,
                            updated_at: wsEvent.created_at,
                        });
                        break;
                    case "message_updated":
                        editMessage(wsEvent.message_id, wsEvent.content);
                        break;
                    case "message_deleted":
                        removeMessage(wsEvent.message_id);
                        break;
                    case "presence_snapshot":
                        setSnapshot(wsEvent.server_id, wsEvent.user_ids);
                        break;
                    case "user_online":
                        setOnline(wsEvent.server_id, wsEvent.user_id);
                        break;
                    case "user_offline":
                        setOffline(wsEvent.server_id, wsEvent.user_id);
                        break;
                    case "typing_start":
                        setTyping(wsEvent.channel_id, wsEvent.user_id, wsEvent.username);
                        break;
                }
            };

            ws.onerror = (error) => {
                console.error("WebSocket error:", error);
            };

            ws.onclose = () => {
                if (wsRef.current !== ws) return;
                wsRef.current = null;
                if (pingIntervalRef.current) { clearInterval(pingIntervalRef.current); pingIntervalRef.current = null; }
                if (stableTimeoutRef.current) { clearTimeout(stableTimeoutRef.current); stableTimeoutRef.current = null; }
                scheduleReconnect();
            };

            pingIntervalRef.current = setInterval(() => {
                if (ws.readyState === WebSocket.OPEN) {
                    ws.send(JSON.stringify({ type: "ping" } satisfies ClientMessage));
                }
            }, PING_INTERVAL);
        };

        unsubscribeStoreRef.current = useServerStore.subscribe((state, prev) => {
            if (state.servers === prev.servers) return;
            syncSubscriptions(state.servers.map((s) => s.id));
        });

        typingPruneIntervalRef.current = setInterval(() => {
            useRealtimeStore.getState().pruneExpiredTyping();
        }, TYPING_PRUNE_INTERVAL);

        connect();

        return () => {
            isUnmountingRef.current = true;
            if (reconnectTimeoutRef.current) { clearTimeout(reconnectTimeoutRef.current); reconnectTimeoutRef.current = null; }
            if (stableTimeoutRef.current) { clearTimeout(stableTimeoutRef.current); stableTimeoutRef.current = null; }
            if (pingIntervalRef.current) { clearInterval(pingIntervalRef.current); pingIntervalRef.current = null; }
            if (typingPruneIntervalRef.current) { clearInterval(typingPruneIntervalRef.current); typingPruneIntervalRef.current = null; }
            if (unsubscribeStoreRef.current) unsubscribeStoreRef.current();
            subscribedIdsRef.current.clear();
            pendingMessagesRef.current = [];
            closeCurrentSocket();
        };
    }, [router]);

    return (
        <WebSocketContext.Provider value={{ sendMessage }}>
            {children}
        </WebSocketContext.Provider>
    );
};
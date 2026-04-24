"use client";

import { useEffect, useRef } from "react";
import { useServerStore } from "@/store/serverStore";
import { getAccessToken } from "@/lib/auth";
import { WsEvent, ClientMessage } from "@/types/ws";

const WS_URL = process.env.NEXT_PUBLIC_WS_URL;
const PING_INTERVAL = 30000;

export const WebSocketProvider = ({ children }: { children: React.ReactNode }) => {
    const wsRef = useRef<WebSocket | null>(null);

    useEffect(() => {
        const token = getAccessToken();
        if (!token) return;

        const ws = new WebSocket(`${WS_URL}/ws?token=${token}`);
        wsRef.current = ws;

        ws.onopen = () => {
            const { servers } = useServerStore.getState();
            servers.forEach((server) => {
                const msg: ClientMessage = { type: "subscribe", server_id: server.id };
                ws.send(JSON.stringify(msg));
            });
        };

        ws.onmessage = (event) => {
            const wsEvent: WsEvent = JSON.parse(event.data);
            const { removeServer, editServer, addMember, removeMember, editMember } = useServerStore.getState();

            switch (wsEvent.type) {
                case "server_deleted":
                    removeServer(wsEvent.server_id);
                    break;
                case "server_updated":
                    editServer({ id: wsEvent.server_id, name: wsEvent.name, created_at: "" });
                    break;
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
                    removeMember(wsEvent.user_id);
                    break;
                case "role_updated":
                    editMember(wsEvent.user_id, wsEvent.role as "owner" | "admin" | "member");
                    break;
                case "ownership_transferred":
                    editMember(wsEvent.new_owner_id, "owner");
                    editMember(wsEvent.old_owner_id, "member");
                    break;
            }
        };

        ws.onerror = (error) => {
            console.error("WebSocket error:", error);
        };

        ws.onclose = () => {
            wsRef.current = null;
        };

        const ping = setInterval(() => {
            if (ws.readyState === WebSocket.OPEN) {
                const msg: ClientMessage = { type: "ping" };
                ws.send(JSON.stringify(msg));
            }
        }, PING_INTERVAL);

        return () => {
            clearInterval(ping);
            ws.close();
        };
    }, []);

    return <>{children}</>;
};
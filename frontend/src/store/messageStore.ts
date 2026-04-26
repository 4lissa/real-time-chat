import { create } from "zustand";
import { MessageResponse } from "@/types/message";

interface MessageState {
    messages: MessageResponse[];
    setMessages: (messages: MessageResponse[]) => void;
    addMessage: (message: MessageResponse) => void;
    removeMessage: (messageId: string) => void;
    editMessage: (messageId: string, content: string) => void;
}

export const useMessageStore = create<MessageState>((set) => ({
    messages: [],
    setMessages: (messages) => set({ messages }),
    addMessage: (message) => set((state) =>
        state.messages.some((m) => m.id === message.id)
            ? state
            : { messages: [...state.messages, message] }
    ),
    removeMessage: (messageId) => set((state) => ({
        messages: state.messages.filter((m) => m.id !== messageId),
    })),
    editMessage: (messageId, content) => set((state) => ({
        messages: state.messages.map((m) =>
            m.id === messageId ? { ...m, content, updated_at: new Date().toISOString() } : m
        ),
    })),
}));
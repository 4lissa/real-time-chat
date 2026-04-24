import { useState } from "react";
import {
    sendMessage as sendMessageApi,
    listMessages as listMessagesApi,
    updateMessage as updateMessageApi,
    deleteMessage as deleteMessageApi,
} from "@/lib/api";
import { useMessageStore } from "@/store/messageStore";
import { SendMessageRequest, UpdateMessageRequest, MessageResponse } from "@/types/message";

export const useMessages = () => {
    const { messages, setMessages, addMessage, removeMessage, editMessage } = useMessageStore();
    const [isLoading, setIsLoading] = useState(false);
    const [error, setError] = useState<string | null>(null);

    const sendMessage = async (channelId: string, req: SendMessageRequest): Promise<MessageResponse> => {
        setIsLoading(true);
        setError(null);
        try {
            const message = await sendMessageApi(channelId, req);
            addMessage(message);
            return message;
        } catch (err) {
            const message = err instanceof Error ? err.message : "Une erreur est survenue";
            setError(message);
            throw err;
        } finally {
            setIsLoading(false);
        }
    };

    const listMessages = async (channelId: string): Promise<void> => {
        setIsLoading(true);
        setError(null);
        try {
            const data = await listMessagesApi(channelId);
            setMessages(data);
        } catch (err) {
            const message = err instanceof Error ? err.message : "Une erreur est survenue";
            setError(message);
            throw err;
        } finally {
            setIsLoading(false);
        }
    };

    const updateMessage = async (messageId: string, req: UpdateMessageRequest): Promise<void> => {
        setIsLoading(true);
        setError(null);
        try {
            const data = await updateMessageApi(messageId, req);
            editMessage(data.id, data.content);
        } catch (err) {
            const message = err instanceof Error ? err.message : "Une erreur est survenue";
            setError(message);
            throw err;
        } finally {
            setIsLoading(false);
        }
    };

    const deleteMessage = async (messageId: string): Promise<void> => {
        setIsLoading(true);
        setError(null);
        try {
            await deleteMessageApi(messageId);
            removeMessage(messageId);
        } catch (err) {
            const message = err instanceof Error ? err.message : "Une erreur est survenue";
            setError(message);
            throw err;
        } finally {
            setIsLoading(false);
        }
    };

    return {
        messages,
        isLoading,
        error,
        sendMessage,
        listMessages,
        updateMessage,
        deleteMessage,
    };
};
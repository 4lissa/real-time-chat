import { useState } from "react";
import { createChannel as createChannelApi, listChannels as listChannelsApi, updateChannel as updateChannelApi, deleteChannel as deleteChannelApi } from "@/lib/api";
import { useChannelStore } from "@/store/channelStore";
import { CreateChannelRequest, UpdateChannelRequest, ChannelResponse } from "@/types/channel";

export const useChannels = () => {
    const { channels, currentChannel, setChannels, addChannel, removeChannel, editChannel } = useChannelStore();
    const [isLoading, setIsLoading] = useState(false);
    const [error, setError] = useState<string | null>(null);

    const createChannel = async (serverId: string, req: CreateChannelRequest): Promise<ChannelResponse> => {
        setIsLoading(true);
        setError(null);
        try {
            const channel = await createChannelApi(serverId, req);
            addChannel(channel);
            return channel;
        } catch (err) {
            const message = err instanceof Error ? err.message : "Une erreur est survenue";
            setError(message);
            throw err;
        } finally {
            setIsLoading(false);
        }
    };

    const listChannels = async (serverId: string): Promise<void> => {
        setIsLoading(true);
        setError(null);
        try {
            const data = await listChannelsApi(serverId);
            setChannels(data);
        } catch (err) {
            const message = err instanceof Error ? err.message : "Une erreur est survenue";
            setError(message);
            throw err;
        } finally {
            setIsLoading(false);
        }
    };

    const updateChannel = async (channelId: string, req: UpdateChannelRequest): Promise<void> => {
        setIsLoading(true);
        setError(null);
        try {
            const data = await updateChannelApi(channelId, req);
            editChannel(data.id, data.name);
        } catch (err) {
            const message = err instanceof Error ? err.message : "Une erreur est survenue";
            setError(message);
            throw err;
        } finally {
            setIsLoading(false);
        }
    };

    const deleteChannel = async (channelId: string): Promise<void> => {
        setIsLoading(true);
        setError(null);
        try {
            await deleteChannelApi(channelId);
            removeChannel(channelId);
        } catch (err) {
            const message = err instanceof Error ? err.message : "Une erreur est survenue";
            setError(message);
            throw err;
        } finally {
            setIsLoading(false);
        }
    };

    return {
        channels,
        currentChannel,
        isLoading,
        error,
        createChannel,
        listChannels,
        updateChannel,
        deleteChannel,
    };
};
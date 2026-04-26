import { create } from "zustand";
import { ChannelResponse } from "@/types/channel";

interface ChannelState {
    channels: ChannelResponse[];
    currentChannel: ChannelResponse | null;
    setChannels: (channels: ChannelResponse[]) => void;
    setCurrentChannel: (channel: ChannelResponse | null) => void;
    addChannel: (channel: ChannelResponse) => void;
    removeChannel: (channelId: string) => void;
    editChannel: (channelId: string, name: string) => void;
}

export const useChannelStore = create<ChannelState>((set) => ({
    channels: [],
    currentChannel: null,
    setChannels: (channels) => set({ channels }),
    setCurrentChannel: (channel) => set({ currentChannel: channel }),
    addChannel: (channel) => set((state) =>
        state.channels.some((c) => c.id === channel.id)
            ? state
            : { channels: [...state.channels, channel] }
    ),
    removeChannel: (channelId) => set((state) => ({ channels: state.channels.filter((c) => c.id !== channelId) })),
    editChannel: (channelId, name) => set((state) => ({
        channels: state.channels.map((c) => c.id === channelId ? { ...c, name } : c),
    })),
}));
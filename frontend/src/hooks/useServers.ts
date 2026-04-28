import { useState } from "react";
import { createServer as createServerApi, listServers as listServersApi, getServer as getServerApi, updateServer as updateServerApi, deleteServer as deleteServerApi, createInvitation as createInvitationApi, joinServer as joinServerApi, leaveServer as leaveServerApi, listMembers as listMembersApi, updateMember as updateMemberApi, transferOwnership as transferOwnershipApi, listBans as listBansApi, unbanMember as unbanMemberApi } from "@/lib/api";
import { useServerStore } from "@/store/serverStore";
import { CreateServerRequest, UpdateServerRequest, JoinServerRequest, UpdateMemberRequest, ServerResponse, InvitationResponse, BanResponse } from "@/types/server";

export const useServers = () => {
    const { servers, currentServer, members, setServers, setCurrentServer, setMembers, addServer, removeServer, editServer } = useServerStore();
    const [isLoading, setIsLoading] = useState(false);
    const [error, setError] = useState<string | null>(null);

    const createServer = async (req: CreateServerRequest): Promise<ServerResponse> => {
        setIsLoading(true);
        setError(null);
        try {
            const server = await createServerApi(req);
            addServer(server);
            return server;
        } catch (err) {
            const message = err instanceof Error ? err.message : "Une erreur est survenue";
            setError(message);
            throw err;
        } finally {
            setIsLoading(false);
        }
    };

    const listServers = async (): Promise<void> => {
        setIsLoading(true);
        setError(null);
        try {
            const data = await listServersApi();
            setServers(data);
        } catch (err) {
            const message = err instanceof Error ? err.message : "Une erreur est survenue";
            setError(message);
            throw err;
        } finally {
            setIsLoading(false);
        }
    };

    const getServer = async (serverId: string): Promise<void> => {
        setIsLoading(true);
        setError(null);
        try {
            const data = await getServerApi(serverId);
            setCurrentServer(data);
        } catch (err) {
            const message = err instanceof Error ? err.message : "Une erreur est survenue";
            setError(message);
            throw err;
        } finally {
            setIsLoading(false);
        }
    };

    const updateServer = async (serverId: string, req: UpdateServerRequest): Promise<void> => {
        setIsLoading(true);
        setError(null);
        try {
            const data = await updateServerApi(serverId, req);
            editServer(data);
        } catch (err) {
            const message = err instanceof Error ? err.message : "Une erreur est survenue";
            setError(message);
            throw err;
        } finally {
            setIsLoading(false);
        }
    };

    const deleteServer = async (serverId: string): Promise<void> => {
        setIsLoading(true);
        setError(null);
        try {
            await deleteServerApi(serverId);
            removeServer(serverId);
        } catch (err) {
            const message = err instanceof Error ? err.message : "Une erreur est survenue";
            setError(message);
            throw err;
        } finally {
            setIsLoading(false);
        }
    };

    const createInvitation = async (serverId: string): Promise<InvitationResponse> => {
        setIsLoading(true);
        setError(null);
        try {
            return await createInvitationApi(serverId);
        } catch (err) {
            const message = err instanceof Error ? err.message : "Une erreur est survenue";
            setError(message);
            throw err;
        } finally {
            setIsLoading(false);
        }
    };

    const joinServer = async (req: JoinServerRequest): Promise<ServerResponse> => {
        setIsLoading(true);
        setError(null);
        try {
            const server = await joinServerApi(req);
            addServer(server);
            return server;
        } catch (err) {
            const message = err instanceof Error ? err.message : "Une erreur est survenue";
            setError(message);
            throw err;
        } finally {
            setIsLoading(false);
        }
    };

    const leaveServer = async (serverId: string): Promise<void> => {
        setIsLoading(true);
        setError(null);
        try {
            await leaveServerApi(serverId);
            removeServer(serverId);
        } catch (err) {
            const message = err instanceof Error ? err.message : "Une erreur est survenue";
            setError(message);
            throw err;
        } finally {
            setIsLoading(false);
        }
    };

    const listMembers = async (serverId: string): Promise<void> => {
        setIsLoading(true);
        setError(null);
        try {
            const data = await listMembersApi(serverId);
            setMembers(data);
        } catch (err) {
            const message = err instanceof Error ? err.message : "Une erreur est survenue";
            setError(message);
            throw err;
        } finally {
            setIsLoading(false);
        }
    };

    const updateMember = async (serverId: string, userId: string, req: UpdateMemberRequest): Promise<void> => {
        setIsLoading(true);
        setError(null);
        try {
            await updateMemberApi(serverId, userId, req);
        } catch (err) {
            const message = err instanceof Error ? err.message : "Une erreur est survenue";
            setError(message);
            throw err;
        } finally {
            setIsLoading(false);
        }
    };

    const transferOwnership = async (serverId: string, userId: string): Promise<void> => {
        setIsLoading(true);
        setError(null);
        try {
            await transferOwnershipApi(serverId, userId);
        } catch (err) {
            const message = err instanceof Error ? err.message : "Une erreur est survenue";
            setError(message);
            throw err;
        } finally {
            setIsLoading(false);
        }
    };

    const listBans = async (serverId: string): Promise<BanResponse[]> => {
        setIsLoading(true);
        setError(null);
        try {
            return await listBansApi(serverId);
        } catch (err) {
            const message = err instanceof Error ? err.message : "Une erreur est survenue";
            setError(message);
            throw err;
        } finally {
            setIsLoading(false);
        }
    };

    const unbanMember = async (serverId: string, userId: string): Promise<void> => {
        setIsLoading(true);
        setError(null);
        try {
            await unbanMemberApi(serverId, userId);
        } catch (err) {
            const message = err instanceof Error ? err.message : "Une erreur est survenue";
            setError(message);
            throw err;
        } finally {
            setIsLoading(false);
        }
    };

    return {
        servers,
        currentServer,
        members,
        isLoading,
        error,
        createServer,
        listServers,
        getServer,
        updateServer,
        deleteServer,
        createInvitation,
        joinServer,
        leaveServer,
        listMembers,
        updateMember,
        transferOwnership,
        listBans,
        unbanMember,
    };
};
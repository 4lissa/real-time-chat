"use client";

import { useEffect, useState } from "react";
import { useParams, useRouter } from "next/navigation";
import { useServers } from "@/hooks/useServers";
import { useServerStore } from "@/store/serverStore";
import { useAuthStore } from "@/store/authStore";
import { Button } from "@/components/ui/Button";
import { Input } from "@/components/ui/Input";
import { Copy, Check } from "lucide-react";
import { BanResponse } from "@/types/server";

export default function ServerSettingsPage() {
    const params = useParams();
    const router = useRouter();
    const serverId = params.id as string;
    const { getServer, updateServer, deleteServer, createInvitation, leaveServer, listMembers, updateMember, transferOwnership, listBans, unbanMember } = useServers();
    const { currentServer, members } = useServerStore();
    const { user } = useAuthStore();
    const [invitationCode, setInvitationCode] = useState<string | null>(null);
    const [isGenerating, setIsGenerating] = useState(false);
    const [copied, setCopied] = useState(false);
    const [name, setName] = useState("");
    const [description, setDescription] = useState("");
    const [success, setSuccess] = useState(false);
    const [bans, setBans] = useState<BanResponse[]>([]);
    const myRole = members.find((m) => m.user_id === user?.id)?.role;

    useEffect(() => {
        getServer(serverId);
        listMembers(serverId);
    }, [serverId]);

    useEffect(() => {
        if (myRole === "owner" || myRole === "admin") {
            listBans(serverId).then(setBans).catch(() => { });
        }
    }, [serverId, myRole]);

    useEffect(() => {
        if (currentServer) {
            setName(currentServer.name);
            setDescription(currentServer.description ?? "");
        }
    }, [currentServer]);

    const handleUpdateServer = async (e: React.BaseSyntheticEvent) => {
        e.preventDefault();
        try {
            await updateServer(serverId, { name, description: description || undefined });
            setSuccess(true);
            setTimeout(() => setSuccess(false), 2000);
        } catch { }
    };

    const handleGenerateInvitation = async () => {
        setIsGenerating(true);
        try {
            const invitation = await createInvitation(serverId);
            setInvitationCode(invitation.code);
        } catch { }
        setIsGenerating(false);
    };

    const handleCopy = async () => {
        if (!invitationCode) return;
        await navigator.clipboard.writeText(invitationCode);
        setCopied(true);
        setTimeout(() => setCopied(false), 1200);
    };

    const handleUpdateMember = async (userId: string, role: "admin" | "member") => {
        try {
            await updateMember(serverId, userId, { role });
        } catch { }
    };

    const handleTransferOwnership = async (userId: string) => {
        try {
            await transferOwnership(serverId, userId);
        } catch { }
    };

    const handleDeleteServer = async () => {
        try {
            await deleteServer(serverId);
            router.push("/dm");
        } catch (err) {
            console.error("Delete error:", err);
        }
    };

    const handleLeaveServer = async () => {
        try {
            await leaveServer(serverId);
            router.push("/dm");
        } catch (err) {
            console.error("Leave error:", err);
        }
    };

    const handleUnban = async (userId: string) => {
        try {
            await unbanMember(serverId, userId);
            setBans((prev) => prev.filter((b) => b.user_id !== userId));
        } catch { }
    };

    return (
        <div className="flex min-h-screen bg-white">
            <div className="w-full max-w-2xl mx-auto py-12 px-8 flex flex-col gap-8">

                <div className="relative flex items-center justify-center">
                    <button
                        onClick={() => router.push(`/servers/${serverId}`)}
                        className="absolute left-0 text-gray-400 hover:text-[#7C65F0] transition-colors text-sm"
                    >
                        ← Retour
                    </button>
                    <h1 className="text-xl font-semibold text-gray-700">
                        Paramètres du serveur
                    </h1>
                </div>

                {myRole === "owner" && (
                    <div className="bg-gradient-to-br from-[#f0eeff] via-[#e8e4ff] to-[#ddd6ff] rounded-2xl p-6 flex flex-col gap-4">
                        <h2 className="font-semibold text-gray-700 text-center">Modifier le serveur</h2>
                        <form onSubmit={handleUpdateServer} className="flex flex-col gap-4">
                            <Input
                                label="Nom du serveur"
                                value={name}
                                onChange={(e) => setName(e.target.value)}
                                required
                            />
                            <div className="flex flex-col gap-1">
                                <label className="text-sm font-medium text-gray-600">
                                    Description <span className="text-gray-400 font-normal">(optionnel)</span>
                                </label>
                                <textarea
                                    value={description}
                                    onChange={(e) => setDescription(e.target.value)}
                                    rows={3}
                                    className="px-4 py-2 rounded-lg bg-white/50 backdrop-blur-sm border border-white/60 text-gray-700 focus:outline-none focus:border-[#7C65F0]/50 focus:bg-white/70 transition-all shadow-sm resize-none"
                                />
                            </div>
                            <Button
                                type="submit"
                                className="w-full flex items-center justify-center gap-2"
                            >
                                {success && <Check className="w-4 h-4 animate-scale-in" />}
                                {success ? "Enregistré" : "Enregistrer"}
                            </Button>
                        </form>
                    </div>
                )}

                {(myRole === "owner" || myRole === "admin") && (
                    <div className="bg-gradient-to-br from-[#f0eeff] via-[#e8e4ff] to-[#ddd6ff] rounded-2xl p-6 flex flex-col gap-4">
                        <h2 className="font-semibold text-gray-700 text-center">Inviter sur le serveur</h2>
                        {invitationCode && (
                            <div className="flex items-center justify-center gap-2 bg-white/50 rounded-lg px-4 py-3">
                                <span className="font-mono text-[#7C65F0] font-bold tracking-widest text-lg text-center">
                                    {invitationCode}
                                </span>
                                <button
                                    onClick={handleCopy}
                                    className="transition"
                                >
                                    {copied ? (
                                        <Check className="w-4 h-4 text-gray-400 animate-scale-in" />
                                    ) : (
                                        <Copy className="w-4 h-4 text-gray-400 hover:text-[#7C65F0]" />
                                    )}
                                </button>
                            </div>
                        )}
                        <Button
                            variant="secondary"
                            onClick={handleGenerateInvitation}
                            isLoading={isGenerating}
                        >
                            Générer un code d'invitation
                        </Button>
                    </div>
                )}

                {myRole === "owner" && (
                    <div className="bg-gradient-to-br from-[#f0eeff] via-[#e8e4ff] to-[#ddd6ff] rounded-2xl p-6 flex flex-col gap-4">
                        <h2 className="font-semibold text-gray-700 text-center">Gérer les membres</h2>
                        <div className="flex flex-col gap-2">
                            {members.filter((m) => m.user_id !== user?.id).length === 0 ? (
                                <p className="text-sm text-gray-400 text-center">Aucun autre membre pour le moment</p>
                            ) : (
                                members.filter((m) => m.user_id !== user?.id).map((member) => (
                                    <div key={member.user_id} className="flex items-center gap-3 bg-white/50 rounded-lg px-4 py-3">
                                        <div className="w-8 h-8 rounded-full bg-[#7C65F0]/20 flex items-center justify-center text-[#7C65F0] font-bold text-xs">
                                            {member.username[0].toUpperCase()}
                                        </div>
                                        <span className="text-sm text-gray-600 flex-1">{member.username}</span>
                                        <span className="text-xs text-gray-400">{member.role}</span>
                                        <div className="flex gap-2">
                                            {member.role !== "admin" && (
                                                <button
                                                    onClick={() => handleUpdateMember(member.user_id, "admin")}
                                                    className="text-xs text-[#7C65F0] hover:underline"
                                                >
                                                    Promouvoir admin
                                                </button>
                                            )}
                                            {member.role === "admin" && (
                                                <button
                                                    onClick={() => handleUpdateMember(member.user_id, "member")}
                                                    className="text-xs text-gray-400 hover:underline"
                                                >
                                                    Rétrograder
                                                </button>
                                            )}
                                            <button
                                                onClick={() => handleTransferOwnership(member.user_id)}
                                                className="text-xs text-amber-500 hover:underline"
                                            >
                                                Transférer ownership
                                            </button>
                                        </div>
                                    </div>
                                ))
                            )}
                        </div>
                    </div>
                )}

                {(myRole === "owner" || myRole === "admin") && (
                    <div className="bg-gradient-to-br from-[#f0eeff] via-[#e8e4ff] to-[#ddd6ff] rounded-2xl p-6 flex flex-col gap-4">
                        <h2 className="font-semibold text-gray-700 text-center">Membres bannis</h2>
                        <div className="flex flex-col gap-2">
                            {bans.length === 0 ? (
                                <p className="text-sm text-gray-400 text-center">Aucun membre banni</p>
                            ) : (
                                bans.map((ban) => (
                                    <div key={ban.user_id} className="flex items-center gap-3 bg-white/50 rounded-lg px-4 py-3">
                                        <div className="w-8 h-8 rounded-full bg-red-100 flex items-center justify-center text-red-400 font-bold text-xs">
                                            {ban.username[0].toUpperCase()}
                                        </div>
                                        <div className="flex flex-col flex-1 min-w-0">
                                            <span className="text-sm text-gray-600 font-medium">{ban.username}</span>
                                            {ban.reason && (
                                                <span className="text-xs text-gray-400 truncate">{ban.reason}</span>
                                            )}
                                            <span className="text-xs text-gray-400">
                                                {ban.expires_at
                                                    ? `Jusqu'au ${new Date(ban.expires_at).toLocaleDateString("fr-FR")}`
                                                    : "Permanent"
                                                }
                                            </span>
                                        </div>
                                        <button
                                            onClick={() => handleUnban(ban.user_id)}
                                            className="text-xs text-[#7C65F0] hover:underline whitespace-nowrap"
                                        >
                                            Débannir
                                        </button>
                                    </div>
                                ))
                            )}
                        </div>
                    </div>
                )}

                <div className="bg-red-50 border border-red-100 rounded-2xl p-6 flex flex-col gap-4">
                    <h2 className="font-semibold text-red-500 text-center">Zone dangereuse</h2>
                    {myRole === "owner" ? (
                        <>
                            <p className="text-sm text-gray-400 text-center">Cette action est irréversible</p>
                            <Button variant="danger" onClick={handleDeleteServer}>
                                Supprimer le serveur
                            </Button>
                        </>
                    ) : (
                        <>
                            <p className="text-sm text-gray-400 text-center">Vous perdrez l'accès aux channels et messages de ce serveur</p>
                            <Button variant="danger" onClick={handleLeaveServer}>
                                Quitter le serveur
                            </Button>
                        </>
                    )}
                </div>

            </div>
        </div>
    );
}
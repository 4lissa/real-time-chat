"use client";

import { useState } from "react";
import { useRouter } from "next/navigation";
import { useServers } from "@/hooks/useServers";
import { Modal } from "@/components/ui/Modal";
import { Button } from "@/components/ui/Button";
import { Input } from "@/components/ui/Input";

interface JoinServerModalProps {
    isOpen: boolean;
    onClose: () => void;
}

export const JoinServerModal = ({ isOpen, onClose }: JoinServerModalProps) => {
    const { joinServer, isLoading, error } = useServers();
    const router = useRouter();
    const [code, setCode] = useState("");

    const handleSubmit = async (e: React.BaseSyntheticEvent) => {
        e.preventDefault();
        try {
            const server = await joinServer({ code: code.toUpperCase() });
            onClose();
            router.push(`/servers/${server.id}`);
        } catch { }
    };

    return (
        <Modal isOpen={isOpen} onClose={onClose} title="Rejoindre un serveur">
            <form onSubmit={handleSubmit} className="flex flex-col gap-4">
                {error && (
                    <div className="bg-red-400/10 border border-red-400/30 text-red-500 px-4 py-2 rounded-lg text-sm">
                        {error}
                    </div>
                )}
                <Input
                    label="Code d'invitation"
                    value={code}
                    onChange={(e) => setCode(e.target.value.toUpperCase())}
                    required
                />
                <Button type="submit" isLoading={isLoading} className="w-full mt-2">
                    Rejoindre
                </Button>
            </form>
        </Modal>
    );
};
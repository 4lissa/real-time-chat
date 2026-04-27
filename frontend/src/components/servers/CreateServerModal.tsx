"use client";

import { useState } from "react";
import { useRouter } from "next/navigation";
import { useServers } from "@/hooks/useServers";
import { Modal } from "@/components/ui/Modal";
import { Button } from "@/components/ui/Button";
import { Input } from "@/components/ui/Input";

interface CreateServerModalProps {
    isOpen: boolean;
    onClose: () => void;
}

export const CreateServerModal = ({ isOpen, onClose }: CreateServerModalProps) => {
    const { createServer, isLoading, error } = useServers();
    const router = useRouter();
    const [description, setDescription] = useState("");

    const handleSubmit = async (e: React.BaseSyntheticEvent) => {
        e.preventDefault();
        const form = e.currentTarget;
        const name = (form.elements.namedItem("name") as HTMLInputElement).value;
        try {
            const server = await createServer({ name, description: description || undefined });
            onClose();
            router.push(`/servers/${server.id}`);
        } catch { }
    };

    return (
        <Modal isOpen={isOpen} onClose={onClose} title="Créer un serveur">
            <form onSubmit={handleSubmit} className="flex flex-col gap-4">
                {error && (
                    <div className="bg-red-400/10 border border-red-400/30 text-red-500 px-4 py-2 rounded-lg text-sm">
                        {error}
                    </div>
                )}
                <Input name="name" label="Nom du serveur" required />
                <div className="flex flex-col gap-1">
                    <label className="text-sm font-medium text-gray-600">
                        Description <span className="text-gray-400 font-normal">(optionnel)</span>
                    </label>
                    <textarea
                        value={description}
                        onChange={(e) => setDescription(e.target.value)}
                        rows={3}
                        className="px-4 py-2 rounded-lg bg-white/50 backdrop-blur-sm border border-white/60 text-gray-700 placeholder-gray-400 focus:outline-none focus:border-[#7C65F0]/50 focus:bg-white/70 transition-all shadow-sm resize-none"
                    />
                </div>
                <Button type="submit" isLoading={isLoading} className="w-full mt-2">
                    Créer
                </Button>
            </form>
        </Modal>
    );
};
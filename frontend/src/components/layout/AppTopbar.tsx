"use client";

import { PanelLeftClose, PanelLeftOpen, PanelRightClose, PanelRightOpen } from "lucide-react";

interface AppTopbarProps {
    title: string;
    showLeft?: boolean;
    showRight?: boolean;
    onToggleLeft?: () => void;
    onToggleRight?: () => void;
}

export const AppTopbar = ({
    title,
    showLeft,
    showRight,
    onToggleLeft,
    onToggleRight,
}: AppTopbarProps) => {
    return (
        <div className="flex items-center justify-between px-4 h-14 bg-gradient-to-br from-[#f0eeff] via-[#e8e4ff] to-[#ddd6ff] border-b border-white/40 relative">
            <div className="flex items-center">
                {onToggleLeft && (
                    <button
                        onClick={onToggleLeft}
                        className="text-gray-500 hover:text-[#7C65F0] transition-colors"
                        title={showLeft ? "Masquer" : "Afficher"}
                    >
                        {showLeft ? <PanelLeftClose size={20} /> : <PanelLeftOpen size={20} />}
                    </button>
                )}
            </div>
            <h1 className="absolute left-1/2 -translate-x-1/2 font-semibold text-gray-700">
                {title}
            </h1>
            {onToggleRight && (
                <button
                    onClick={onToggleRight}
                    className="text-gray-500 hover:text-[#7C65F0] transition-colors"
                    title={showRight ? "Masquer" : "Afficher"}
                >
                    {showRight ? <PanelRightClose size={20} /> : <PanelRightOpen size={20} />}
                </button>
            )}
        </div>
    );
};
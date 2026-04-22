"use client";

import { useState } from "react";
import { AppSidebar } from "@/components/layout/AppSidebar";
import { AppTopbar } from "@/components/layout/AppTopbar";

export default function DmPage() {
    const [showDmList, setShowDmList] = useState(true);

    return (
        <div className="flex h-screen bg-white/60 backdrop-blur-sm">
            <AppSidebar />
            <div className="flex flex-col flex-1 overflow-hidden">
                <AppTopbar
                    title="Messages directs"
                    showLeft={showDmList}
                    onToggleLeft={() => setShowDmList(!showDmList)}
                />
                <div className="flex flex-1 items-center justify-center">
                    <p className="text-gray-400 text-sm">DM à venir</p>
                </div>
            </div>
        </div>
    );
}
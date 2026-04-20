"use client";

import { AppSidebar } from "@/components/layout/AppSidebar";

export default function DmPage() {
    return (
        <div className="flex h-screen bg-gradient-to-br from-[#f0eeff] via-[#e8e4ff] to-[#ddd6ff]">
            <AppSidebar />
            <div className="flex flex-1 items-center justify-center">
                <p className="text-gray-700 text-sm">DM à venir</p>
            </div>
        </div>
    );
}
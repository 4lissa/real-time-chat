"use client";

import { useEffect } from "react";
import { useRouter } from "next/navigation";
import { useAuth } from "@/hooks/useAuth";
import { getAccessToken } from "@/lib/auth";

export default function ProtectedLayout({
    children,
}: {
    children: React.ReactNode;
}) {
    const { getMe } = useAuth();
    const router = useRouter();

    useEffect(() => {
        const token = getAccessToken();
        if (!token) {
            router.push("/login");
            return;
        }
        getMe().catch(() => {
            router.push("/login");
        });
    }, []);

    return <>{children}</>;
}
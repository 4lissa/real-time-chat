import { Navbar } from "@/components/layout/Navbar";

export default function AuthLayout({
    children,
}: {
    children: React.ReactNode;
}) {
    return (
        <div className="min-h-screen flex flex-col bg-gradient-to-br from-[#f0eeff] via-[#e8e4ff] to-[#ddd6ff]">
            
            <Navbar variant="auth" />

            <div className="flex-1 flex items-center justify-center">
                {children}
            </div>
            
        </div>
    );
}
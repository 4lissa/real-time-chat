import Image from "next/image";
import { Button } from "@/components/ui/Button";

interface NavbarProps {
    variant: "home" | "auth";
}

export const Navbar = ({ variant }: NavbarProps) => {
    return (
        <nav className="flex items-center justify-between px-8 py-4 bg-[#7C65F0]/20 backdrop-blur-md border-b border-[#7C65F0]/30">

            <div className="flex items-center gap-3">
                <Image src="/logo_placeholder.png" alt="instanT chat" width={32} height={32} className="rounded-lg" />
                <div className="flex items-baseline gap-1">
                    <span className="font-bold text-xl text-[#7C65F0]">instanT</span>
                    <span className="font-medium text-xl text-gray-400">chat</span>
                </div>
            </div>

            {variant === "home" && (
                <div className="flex gap-3">
                    <Button href="/login" variant="outline" className="text-sm px-4 py-2">
                        Se connecter
                    </Button>
                    <Button href="/signup" variant="primary" className="text-sm px-4 py-2">
                        S'inscrire
                    </Button>
                </div>
            )}

            {variant === "auth" && (
                <Button href="/" variant="outline" className="text-sm px-4 py-2">
                    ← Accueil
                </Button>
            )}
        </nav>
    );
};
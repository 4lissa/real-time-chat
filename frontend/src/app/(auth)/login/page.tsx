import Link from "next/link";
import { LoginForm } from "@/components/auth/LoginForm";

export default function LoginPage() {
    return (
        <div className="w-full max-w-md bg-white/40 backdrop-blur-md border border-white/50 rounded-2xl p-8 shadow-xl shadow-[#7C65F0]/10">
            
            <h1 className="text-xl font-semibold text-gray-700 mb-5 text-center">Bon retour parmi nous !</h1>
            
            <LoginForm />
            
            <p className="text-gray-400 text-sm mt-4 text-center">
                Pas encore de compte ?{" "}
                <Link href="/signup" className="text-[#7C65F0] hover:underline font-medium">
                    S'inscrire
                </Link>
            </p>
        
        </div>
    );
}
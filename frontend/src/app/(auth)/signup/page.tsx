import Link from "next/link";
import { SignupForm } from "@/components/auth/SignupForm";

export default function SignupPage() {
    return (
        <div className="w-full max-w-md bg-gradient-to-br from-[#f0eeff] via-[#e8e4ff] to-[#ddd6ff] border border-white/50 rounded-2xl p-8 shadow-xl shadow-[#7C65F0]/10">            
            
            <h1 className="text-xl font-semibold text-gray-700 mb-5 text-center">Créer un compte</h1>
            
            <SignupForm />
            
            <p className="text-gray-400 text-sm mt-4 text-center">
                Déjà un compte ?{" "}
                <Link href="/login" className="text-[#7C65F0] hover:underline font-medium">
                    Se connecter
                </Link>
            </p>
        
        </div>
    );
}
import { CreateServerForm } from "@/components/servers/CreateServerForm";

export default function CreateServerPage() {
    return (
        <div className="flex min-h-screen items-center justify-center bg-white/60 backdrop-blur-sm">
            <div className="w-full max-w-md bg-gradient-to-br from-[#f0eeff] via-[#e8e4ff] to-[#ddd6ff] border border-white/50 rounded-2xl p-8 shadow-xl shadow-[#7C65F0]/10">
                <h1 className="text-xl font-semibold text-gray-700 mb-5 text-center">
                    Créer un serveur
                </h1>
                <CreateServerForm />
            </div>
        </div>
    );
}
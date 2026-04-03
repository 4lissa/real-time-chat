import Image from "next/image";
import { Navbar } from "@/components/layout/Navbar";
import { Button } from "@/components/ui/Button";

export default function Home() {
  return (
    <div className="min-h-screen flex flex-col bg-gradient-to-br from-[#f0eeff] via-[#e8e4ff] to-[#ddd6ff]">

      <Navbar variant="home" />

      <main className="flex-1 flex flex-col md:flex-row items-center px-8 md:px-16 py-12 md:py-0 gap-8 md:gap-12 max-w-6xl mx-auto w-full">
        
        <div className="flex-1 flex flex-col gap-6 order-last md:order-first">
          <div className="flex items-baseline gap-2">
            <span className="text-6xl font-bold text-[#7C65F0]">instanT</span>
            <span className="text-6xl font-medium text-gray-400">chat</span>
          </div>
          <p className="text-gray-500 text-lg max-w-md">
            Lorem ipsum dolor sit, amet consectetur adipisicing elit. Repudiandae necessitatibus a, autem totam sunt ea molestias fuga quisquam placeat culpa reiciendis.
          </p>
          <div className="flex gap-4">
            <Button href="/signup" variant="primary" className="text-sm px-6 py-3 rounded-xl">
              Première fois ici ? Rejoins-nous !
            </Button>
            <Button href="/login" variant="secondary" className="text-sm px-6 py-3 rounded-xl">
              J'ai déjà un compte
            </Button>
          </div>
        </div>

        <div className="flex-1 flex items-center justify-center order-first md:order-last">
          <Image
            src="/preview_placeholder.png"
            alt="Aperçu de l'application"
            width={600}
            height={338}
            className="w-full max-w-lg rounded-2xl shadow-xl shadow-[#7C65F0]/10 border border-white/50"
          />
        </div>

      </main>

    </div>
  );
}
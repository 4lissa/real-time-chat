import type { Metadata } from "next";
import "./globals.css";

export const metadata: Metadata = {
  title: "instanT chat",
  description: "instanT chat",
};

export default function RootLayout({
  children,
}: {
  children: React.ReactNode;
}) {
  return (
    <html lang="fr">
      <body className="bg-slate-100 text-gray-800">
        {children}
      </body>
    </html>
  );
}
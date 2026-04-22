import Link from "next/link";

interface ButtonProps extends React.ButtonHTMLAttributes<HTMLButtonElement> {
    isLoading?: boolean;
    variant?: "primary" | "secondary" | "outline" | "danger";
    href?: string;
}

export const Button = ({
    children,
    isLoading,
    variant = "primary",
    className = "",
    href,
    ...props
}: ButtonProps) => {
    const variants = {
        primary: "bg-[#7C65F0] hover:bg-[#8570e2] text-white shadow-lg shadow-[#9580f2]/20",
        secondary: "bg-gray-100 hover:bg-gray-200 text-gray-600 border border-gray-200",
        outline: "bg-white/40 text-gray-600 border border-white/60 hover:bg-[#7C65F0] hover:text-white",
        danger: "bg-red-500 hover:bg-red-600 text-white",
    };

    const baseClass = `px-4 py-2 rounded-lg font-medium transition-colors disabled:opacity-50 disabled:cursor-not-allowed ${variants[variant]} ${className}`;

    if (href) {
        return (
            <Link href={href} className={baseClass}>
                {children}
            </Link>
        );
    }

    return (
        <button
            disabled={isLoading || props.disabled}
            className={baseClass}
            {...props}
        >
            {isLoading ? "Chargement..." : children}
        </button>
    );
};
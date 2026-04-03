interface InputProps extends React.InputHTMLAttributes<HTMLInputElement> {
    label?: string;
    error?: string;
}

export const Input = ({ label, error, className = "", ...props }: InputProps) => {
    return (
        <div className="flex flex-col gap-1">
            {label && (
                <label className="text-sm font-medium text-gray-600">{label}</label>
            )}
            <input
                className={`px-4 py-2 rounded-lg bg-white/50 backdrop-blur-sm border border-white/60 text-gray-700 placeholder-gray-400 focus:outline-none focus:border-[#7C65F0]/50 focus:bg-white/70 transition-all shadow-sm ${error ? "border-red-400" : ""
                    } ${className}`}
                {...props}
            />
            {error && <span className="text-sm text-red-400">{error}</span>}
        </div>
    );
};
import React from "react";
import { clsx } from "clsx";
import { twMerge } from "tailwind-merge";

export interface ButtonProps extends React.ButtonHTMLAttributes<HTMLButtonElement> {
  variant?: "primary" | "secondary" | "outline" | "danger" | "ghost";
  size?: "sm" | "md" | "lg" | "icon";
}

export const Button: React.FC<ButtonProps> = ({
  className,
  variant = "primary",
  size = "md",
  children,
  ...props
}) => {
  const base = "inline-flex items-center justify-center font-medium transition-colors focus-visible:outline-none focus-visible:ring-1 focus-visible:ring-zinc-400 disabled:pointer-events-none disabled:opacity-50 select-none tracking-tight cursor-pointer";

  const variants = {
    primary: "bg-zinc-100 text-zinc-950 hover:bg-white active:bg-zinc-200 border border-zinc-100 shadow-sm",
    secondary: "bg-zinc-900 text-zinc-100 hover:bg-zinc-800 active:bg-zinc-700 border border-zinc-800",
    outline: "bg-transparent text-zinc-200 hover:bg-zinc-900 border border-zinc-700 active:border-zinc-500",
    danger: "bg-zinc-900 text-red-400 border border-red-900/50 hover:bg-red-950/40 active:bg-red-900/60",
    ghost: "bg-transparent text-zinc-400 hover:text-zinc-100 hover:bg-zinc-900/60",
  };

  const sizes = {
    sm: "h-8 px-3 text-xs rounded",
    md: "h-10 px-4 text-sm rounded-md",
    lg: "h-12 px-6 text-base rounded-md",
    icon: "h-9 w-9 p-0 rounded-md",
  };

  return (
    <button className={twMerge(clsx(base, variants[variant], sizes[size], className))} {...props}>
      {children}
    </button>
  );
};

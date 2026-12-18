import React from "react";
import { clsx } from "clsx";
import { twMerge } from "tailwind-merge";

export interface BadgeProps extends React.HTMLAttributes<HTMLSpanElement> {
  variant?: "default" | "success" | "warning" | "error" | "outline" | "active";
}

export const Badge: React.FC<BadgeProps> = ({
  className,
  variant = "default",
  children,
  ...props
}) => {
  const base = "inline-flex items-center px-2 py-0.5 text-xs font-mono font-medium rounded border uppercase tracking-wider select-none";

  const variants = {
    default: "bg-zinc-900 text-zinc-300 border-zinc-800",
    success: "bg-zinc-900 text-zinc-100 border-zinc-600",
    warning: "bg-zinc-900 text-zinc-300 border-zinc-700",
    error: "bg-zinc-950 text-zinc-200 border-zinc-700",
    outline: "bg-transparent text-zinc-400 border-zinc-800",
    active: "bg-zinc-100 text-zinc-950 border-zinc-100 font-semibold",
  };

  return (
    <span className={twMerge(clsx(base, variants[variant], className))} {...props}>
      {children}
    </span>
  );
};

import React from "react";
import { clsx } from "clsx";
import { twMerge } from "tailwind-merge";

export interface CardProps extends React.HTMLAttributes<HTMLDivElement> {
  active?: boolean;
}

export const Card: React.FC<CardProps> = ({ className, active, children, ...props }) => {
  return (
    <div
      className={twMerge(
        clsx(
          "rounded-lg border bg-zinc-950 p-4 transition-all",
          active ? "border-zinc-100 shadow-[0_0_15px_rgba(255,255,255,0.07)]" : "border-zinc-800/80 hover:border-zinc-700",
          className
        )
      )}
      {...props}
    >
      {children}
    </div>
  );
};

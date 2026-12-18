import React from "react";
import { clsx } from "clsx";
import { twMerge } from "tailwind-merge";

export interface ProgressBarProps {
  percent: number;
  className?: string;
  stage?: string;
}

export const ProgressBar: React.FC<ProgressBarProps> = ({ percent, className, stage }) => {
  const clamped = Math.min(100, Math.max(0, percent));
  return (
    <div className={twMerge(clsx("w-full", className))}>
      <div className="flex justify-between items-center text-xs font-mono text-zinc-400 mb-1">
        <span>{stage || "PROGRESS"}</span>
        <span>{clamped.toFixed(1)}%</span>
      </div>
      <div className="h-1.5 w-full bg-zinc-900 rounded-full overflow-hidden border border-zinc-800">
        <div
          className="h-full bg-zinc-100 transition-all duration-200"
          style={{ width: `${clamped}%` }}
        />
      </div>
    </div>
  );
};

import React from "react";
import { Layers, ShieldCheck, Sun, Moon, Sparkles, Type } from "lucide-react";
import { useAppStore } from "../store/useAppStore";
import { Badge } from "./ui/Badge";

export const Header: React.FC = () => {
  const { queueStats, setActiveTab, theme, setTheme, uiScale, setUiScale } = useAppStore();

  const toggleTheme = () => {
    if (theme === "oled") setTheme("dark");
    else if (theme === "dark") setTheme("light");
    else setTheme("oled");
  };

  const toggleScale = () => {
    if (uiScale === "normal") setUiScale("large");
    else if (uiScale === "large") setUiScale("huge");
    else setUiScale("normal");
  };

  return (
    <header className="h-14 border-b border-zinc-900 bg-black/80 backdrop-blur px-6 flex items-center justify-between select-none">
      <div className="flex items-center space-x-3 text-xs font-mono text-zinc-400">
        <div className="flex items-center space-x-1.5">
          <span className="w-2 h-2 rounded-full bg-zinc-300 animate-pulse" />
          <span className="text-zinc-300 font-semibold uppercase tracking-wider">[SYS ONLINE]</span>
        </div>
        <span className="text-zinc-800">/</span>
        <span className="text-zinc-500">Professional Media Workspace</span>
      </div>

      <div className="flex items-center space-x-3">
        {/* Active downloads counter */}
        {queueStats.activeCount > 0 && (
          <button
            onClick={() => setActiveTab("queue")}
            className="flex items-center space-x-1.5 px-2.5 py-1 rounded bg-zinc-900 border border-zinc-800 text-xs font-mono text-zinc-200 hover:border-zinc-700 cursor-pointer"
          >
            <Layers className="w-3.5 h-3.5 text-zinc-400" />
            <span>{queueStats.activeCount} Active</span>
          </button>
        )}

        {/* Font Scale Button */}
        <button
          onClick={toggleScale}
          title={`Current UI Scaling: ${uiScale === "normal" ? "100%" : uiScale === "large" ? "125% (2K Display)" : "150% (4K Display)"}`}
          className="flex items-center space-x-1 px-2.5 py-1 rounded bg-zinc-950 border border-zinc-800 text-xs font-mono text-zinc-300 hover:border-zinc-700 hover:text-white cursor-pointer transition-colors"
        >
          <Type className="w-3.5 h-3.5 text-zinc-400" />
          <span>Scale: {uiScale === "normal" ? "100%" : uiScale === "large" ? "125%" : "150%"}</span>
        </button>

        {/* Theme Switcher Button */}
        <button
          onClick={toggleTheme}
          title={`Theme: ${theme.toUpperCase()}`}
          className="flex items-center space-x-1.5 px-2.5 py-1 rounded bg-zinc-950 border border-zinc-800 text-xs font-mono text-zinc-300 hover:border-zinc-700 hover:text-white cursor-pointer transition-colors"
        >
          {theme === "oled" && <Sparkles className="w-3.5 h-3.5 text-zinc-300" />}
          {theme === "dark" && <Moon className="w-3.5 h-3.5 text-zinc-400" />}
          {theme === "light" && <Sun className="w-3.5 h-3.5 text-amber-400" />}
          <span className="capitalize">{theme}</span>
        </button>

        <Badge variant="outline" className="text-[10px] text-zinc-400 border-zinc-800 flex items-center space-x-1">
          <ShieldCheck className="w-3 h-3 text-zinc-400" />
          <span>PRIVATE</span>
        </Badge>
      </div>
    </header>
  );
};

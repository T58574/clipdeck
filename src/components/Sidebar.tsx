import React from "react";
import {
  Download,
  FolderDown,
  Layers,
  SlidersHorizontal,
  Activity,
  Settings,
  Terminal,
  Compass,
  FileCode2,
} from "lucide-react";
import { useAppStore, ActiveTab } from "../store/useAppStore";
import { Badge } from "./ui/Badge";

interface NavItem {
  id: ActiveTab;
  label: string;
  icon: React.ReactNode;
  badge?: number;
  shortcut?: string;
}

export const Sidebar: React.FC = () => {
  const { activeTab, setActiveTab, queueStats, setCommandPaletteOpen } = useAppStore();

  const navItems: NavItem[] = [
    { id: "home", label: "Analyze & Down", icon: <Download className="w-4 h-4" />, shortcut: "⌘1" },
    {
      id: "queue",
      label: "Queue",
      icon: <Layers className="w-4 h-4" />,
      badge: queueStats.activeCount + queueStats.queuedCount,
      shortcut: "⌘2",
    },
    { id: "library", label: "Library", icon: <FolderDown className="w-4 h-4" />, shortcut: "⌘3" },
    { id: "batch", label: "Batch & Playlist", icon: <Compass className="w-4 h-4" />, shortcut: "⌘4" },
    { id: "presets", label: "Presets", icon: <SlidersHorizontal className="w-4 h-4" />, shortcut: "⌘5" },
    { id: "diagnostics", label: "Diagnostics", icon: <Activity className="w-4 h-4" />, shortcut: "⌘6" },
    { id: "settings", label: "Settings", icon: <Settings className="w-4 h-4" />, shortcut: "⌘7" },
    { id: "logs", label: "System Logs", icon: <Terminal className="w-4 h-4" />, shortcut: "⌘8" },
  ];

  return (
    <aside className="w-64 h-screen bg-black border-r border-zinc-900 flex flex-col justify-between select-none">
      <div>
        {/* Brand header */}
        <div className="p-5 border-b border-zinc-900 flex items-center justify-between">
          <div className="flex items-center space-x-2.5">
            <div className="w-7 h-7 bg-zinc-100 text-zinc-950 font-mono font-bold flex items-center justify-center rounded text-xs tracking-tighter">
              0x
            </div>
            <div>
              <div className="text-sm font-semibold tracking-tight text-zinc-100 font-mono">0xYTDownload</div>
              <div className="text-[10px] text-zinc-500 font-mono tracking-wider uppercase">Studio Workspace</div>
            </div>
          </div>
          <Badge variant="outline" className="text-[9px] px-1.5 py-0 border-zinc-800 text-zinc-400">
            v1.0
          </Badge>
        </div>

        {/* Navigation list */}
        <nav className="p-3 space-y-1">
          {navItems.map((item) => {
            const isActive = activeTab === item.id;
            return (
              <button
                key={item.id}
                onClick={() => setActiveTab(item.id)}
                className={`w-full flex items-center justify-between px-3 py-2 rounded-md text-xs font-mono transition-all cursor-pointer ${
                  isActive
                    ? "bg-zinc-900 text-zinc-100 font-medium border border-zinc-800 shadow-sm"
                    : "text-zinc-400 hover:text-zinc-200 hover:bg-zinc-950 border border-transparent"
                }`}
              >
                <div className="flex items-center space-x-2.5">
                  <span className={isActive ? "text-zinc-100" : "text-zinc-500"}>{item.icon}</span>
                  <span>{item.label}</span>
                </div>
                <div className="flex items-center space-x-1.5">
                  {item.badge !== undefined && item.badge > 0 && (
                    <Badge variant={isActive ? "active" : "default"} className="text-[10px] px-1.5 py-0">
                      {item.badge}
                    </Badge>
                  )}
                  {item.shortcut && (
                    <span className="text-[10px] text-zinc-600 font-mono hidden md:inline">{item.shortcut}</span>
                  )}
                </div>
              </button>
            );
          })}
        </nav>
      </div>

      {/* Bottom Command Palette Quick Prompt */}
      <div className="p-3 border-t border-zinc-900">
        <button
          onClick={() => setCommandPaletteOpen(true)}
          className="w-full flex items-center justify-between px-3 py-2 rounded-md bg-zinc-950 border border-zinc-800 text-zinc-400 hover:text-zinc-200 hover:border-zinc-700 transition-colors text-xs font-mono cursor-pointer"
        >
          <div className="flex items-center space-x-2">
            <FileCode2 className="w-3.5 h-3.5 text-zinc-500" />
            <span>Command Palette</span>
          </div>
          <kbd className="px-1.5 py-0.5 text-[10px] bg-zinc-900 border border-zinc-800 rounded text-zinc-400">
            Ctrl+K
          </kbd>
        </button>
      </div>
    </aside>
  );
};

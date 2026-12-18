import React, { useEffect, useState } from "react";
import { Search, Download, Layers, FolderDown, Activity, Settings, RefreshCw, X } from "lucide-react";
import { useAppStore } from "../store/useAppStore";

export const CommandPaletteModal: React.FC = () => {
  const {
    commandPaletteOpen,
    setCommandPaletteOpen,
    setActiveTab,
    retryAllFailed,
    clearCompleted,
    runDiagnostics,
  } = useAppStore();
  const [query, setQuery] = useState("");

  useEffect(() => {
    const handleKeyDown = (e: KeyboardEvent) => {
      if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "k") {
        e.preventDefault();
        setCommandPaletteOpen(!commandPaletteOpen);
      }
      if (e.key === "Escape" && commandPaletteOpen) {
        setCommandPaletteOpen(false);
      }
    };
    window.addEventListener("keydown", handleKeyDown);
    return () => window.removeEventListener("keydown", handleKeyDown);
  }, [commandPaletteOpen, setCommandPaletteOpen]);

  if (!commandPaletteOpen) return null;

  const actions = [
    {
      id: "nav_home",
      label: "New Media Download / Analyze",
      icon: <Download className="w-4 h-4" />,
      action: () => setActiveTab("home"),
    },
    {
      id: "nav_queue",
      label: "Open Download Queue",
      icon: <Layers className="w-4 h-4" />,
      action: () => setActiveTab("queue"),
    },
    {
      id: "nav_library",
      label: "Open Media Library",
      icon: <FolderDown className="w-4 h-4" />,
      action: () => setActiveTab("library"),
    },
    {
      id: "queue_retry",
      label: "Retry All Failed Jobs",
      icon: <RefreshCw className="w-4 h-4" />,
      action: () => retryAllFailed(),
    },
    {
      id: "queue_clear",
      label: "Clear Completed Jobs from Queue",
      icon: <X className="w-4 h-4" />,
      action: () => clearCompleted(),
    },
    {
      id: "nav_diag",
      label: "Run Full System Diagnostics",
      icon: <Activity className="w-4 h-4" />,
      action: () => {
        setActiveTab("diagnostics");
        runDiagnostics();
      },
    },
    {
      id: "nav_settings",
      label: "Open Settings",
      icon: <Settings className="w-4 h-4" />,
      action: () => setActiveTab("settings"),
    },
  ];

  const filtered = actions.filter((a) => a.label.toLowerCase().includes(query.toLowerCase()));

  return (
    <div className="fixed inset-0 z-50 bg-black/80 backdrop-blur-sm flex items-start justify-center pt-24 select-none">
      <div className="w-full max-w-xl bg-zinc-950 border border-zinc-800 rounded-lg shadow-2xl overflow-hidden animate-in fade-in zoom-in-95 duration-100">
        <div className="p-3 border-b border-zinc-800 flex items-center space-x-2.5">
          <Search className="w-4 h-4 text-zinc-500" />
          <input
            type="text"
            placeholder="Type a command or navigate..."
            value={query}
            onChange={(e) => setQuery(e.target.value)}
            autoFocus
            className="w-full bg-transparent text-sm font-mono text-zinc-100 placeholder:text-zinc-600 focus:outline-none"
          />
          <kbd className="px-1.5 py-0.5 text-[10px] bg-zinc-900 border border-zinc-800 rounded text-zinc-500">
            ESC
          </kbd>
        </div>

        <div className="max-h-72 overflow-y-auto p-2 space-y-1">
          {filtered.map((item) => (
            <button
              key={item.id}
              onClick={() => {
                item.action();
                setCommandPaletteOpen(false);
              }}
              className="w-full flex items-center space-x-3 px-3 py-2 rounded text-xs font-mono text-zinc-300 hover:bg-zinc-900 hover:text-zinc-100 transition-colors text-left cursor-pointer"
            >
              <span className="text-zinc-500">{item.icon}</span>
              <span>{item.label}</span>
            </button>
          ))}
          {filtered.length === 0 && (
            <div className="py-6 text-center text-xs font-mono text-zinc-600">No matching commands found.</div>
          )}
        </div>
      </div>
    </div>
  );
};

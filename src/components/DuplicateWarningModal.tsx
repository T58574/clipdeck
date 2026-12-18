import React from "react";
import { AlertCircle, Play, FolderOpen } from "lucide-react";
import { useAppStore } from "../store/useAppStore";
import { api } from "../lib/api";
import { Button } from "./ui/Button";

export const DuplicateWarningModal: React.FC = () => {
  const { duplicateItem, setDuplicateItem } = useAppStore();

  if (!duplicateItem) return null;

  const handleOpenLocal = async () => {
    await api.openMediaFile(duplicateItem.localPath);
    setDuplicateItem(null);
  };

  const handleReveal = async () => {
    await api.revealInFolder(duplicateItem.localPath);
    setDuplicateItem(null);
  };

  return (
    <div className="fixed inset-0 z-50 bg-black/85 backdrop-blur-sm flex items-center justify-center p-4 select-none">
      <div className="w-full max-w-md bg-zinc-950 border border-zinc-800 rounded-lg p-6 shadow-2xl space-y-4">
        <div className="flex items-start space-x-3">
          <div className="w-8 h-8 rounded bg-zinc-900 border border-zinc-700 flex items-center justify-center text-zinc-100 shrink-0">
            <AlertCircle className="w-4 h-4" />
          </div>
          <div>
            <h3 className="text-sm font-semibold text-zinc-100 font-mono">Media Already in Library</h3>
            <p className="text-xs text-zinc-400 mt-1">
              This media file has already been downloaded and verified on your device.
            </p>
          </div>
        </div>

        <div className="p-3 bg-zinc-900/50 border border-zinc-800 rounded text-xs font-mono space-y-1">
          <div className="text-zinc-200 font-medium truncate">{duplicateItem.title}</div>
          <div className="text-zinc-500">
            Format: {duplicateItem.formatNote || duplicateItem.container.toUpperCase()} • {(duplicateItem.filesizeBytes / (1024 * 1024)).toFixed(1)} MB
          </div>
        </div>

        <div className="flex flex-col space-y-2 pt-2">
          <Button variant="primary" size="sm" onClick={handleOpenLocal} className="w-full flex items-center space-x-2">
            <Play className="w-3.5 h-3.5" />
            <span>Open Existing File</span>
          </Button>

          <Button variant="outline" size="sm" onClick={handleReveal} className="w-full flex items-center space-x-2">
            <FolderOpen className="w-3.5 h-3.5" />
            <span>Reveal in File Explorer</span>
          </Button>

          <div className="flex items-center space-x-2 pt-1">
            <Button
              variant="secondary"
              size="sm"
              onClick={() => setDuplicateItem(null)}
              className="w-1/2 text-xs"
            >
              Download Another Format
            </Button>
            <Button
              variant="ghost"
              size="sm"
              onClick={() => setDuplicateItem(null)}
              className="w-1/2 text-xs text-zinc-500"
            >
              Dismiss
            </Button>
          </div>
        </div>
      </div>
    </div>
  );
};

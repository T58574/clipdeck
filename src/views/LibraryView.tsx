import React, { useEffect } from "react";
import {
  FolderDown,
  Search,
  Play,
  FolderOpen,
  Star,
  Trash2,
  Film,
  Music,
} from "lucide-react";
import { useAppStore } from "../store/useAppStore";
import { Input } from "../components/ui/Input";
import { Button } from "../components/ui/Button";
import { Badge } from "../components/ui/Badge";
import { api } from "../lib/api";

export const LibraryView: React.FC = () => {
  const {
    libraryItems,
    librarySearch,
    setLibrarySearch,
    libraryFilter,
    setLibraryFilter,
    fetchLibrary,
    deleteLibraryItem,
    toggleFavorite,
  } = useAppStore();

  useEffect(() => {
    fetchLibrary();
  }, [fetchLibrary]);

  const filterTabs = [
    { id: "all", label: "All Media" },
    { id: "videos", label: "Videos" },
    { id: "music", label: "Music & Audio" },
    { id: "favorites", label: "Favorites" },
  ];

  return (
    <div className="max-w-5xl mx-auto py-8 px-6 space-y-6 select-none">
      {/* Header */}
      <div className="flex flex-col sm:flex-row sm:items-center justify-between gap-4 border-b border-zinc-900 pb-4">
        <div>
          <h1 className="text-xl font-bold font-mono text-zinc-100 flex items-center space-x-2">
            <FolderDown className="w-5 h-5 text-zinc-400" />
            <span>Media Library</span>
          </h1>
          <p className="text-xs font-mono text-zinc-500 mt-0.5">
            {libraryItems.length} verified downloads in local storage
          </p>
        </div>

        {/* Search */}
        <div className="w-full sm:w-64">
          <div className="relative">
            <Search className="w-3.5 h-3.5 text-zinc-500 absolute left-3 top-1/2 -translate-y-1/2" />
            <Input
              type="text"
              placeholder="Search library..."
              value={librarySearch}
              onChange={(e) => setLibrarySearch(e.target.value)}
              className="h-9 pl-8 text-xs font-mono bg-zinc-950 border-zinc-800"
            />
          </div>
        </div>
      </div>

      {/* Filter tabs */}
      <div className="flex items-center space-x-2 border-b border-zinc-900 pb-2">
        {filterTabs.map((t) => {
          const isActive = libraryFilter === t.id;
          return (
            <button
              key={t.id}
              onClick={() => setLibraryFilter(t.id)}
              className={`px-3 py-1.5 rounded text-xs font-mono transition-colors cursor-pointer ${
                isActive
                  ? "bg-zinc-100 text-zinc-950 font-semibold"
                  : "text-zinc-400 hover:text-zinc-200 hover:bg-zinc-900"
              }`}
            >
              {t.label}
            </button>
          );
        })}
      </div>

      {/* Items list */}
      {libraryItems.length === 0 ? (
        <div className="py-16 text-center border border-dashed border-zinc-900 rounded-lg space-y-2">
          <FolderDown className="w-8 h-8 text-zinc-700 mx-auto" />
          <div className="text-sm font-mono text-zinc-400">No media found in library</div>
          <p className="text-xs text-zinc-600 font-sans">
            Completed downloads with verified headers appear here automatically.
          </p>
        </div>
      ) : (
        <div className="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-3 gap-4">
          {libraryItems.map((item) => (
            <div
              key={item.id}
              className="bg-zinc-950 border border-zinc-800/80 rounded-lg overflow-hidden flex flex-col justify-between hover:border-zinc-600 transition-colors shadow-sm group"
            >
              <div className="p-4 space-y-3">
                <div className="flex items-start justify-between gap-2">
                  <div className="flex items-center space-x-2">
                    {item.container === "mp3" || item.container === "m4a" || item.container === "flac" ? (
                      <Music className="w-4 h-4 text-zinc-400 shrink-0" />
                    ) : (
                      <Film className="w-4 h-4 text-zinc-400 shrink-0" />
                    )}
                    <Badge variant="outline" className="text-[9px]">
                      {item.container.toUpperCase()}
                    </Badge>
                  </div>

                  <button
                    onClick={() => toggleFavorite(item.id)}
                    className={`p-1 rounded cursor-pointer ${
                      item.isFavorite ? "text-zinc-100" : "text-zinc-600 hover:text-zinc-400"
                    }`}
                  >
                    <Star className={`w-3.5 h-3.5 ${item.isFavorite ? "fill-current" : ""}`} />
                  </button>
                </div>

                <div>
                  <h3 className="text-xs font-mono font-medium text-zinc-100 line-clamp-2 leading-snug">
                    {item.title}
                  </h3>
                  <div className="text-[11px] font-mono text-zinc-500 mt-1">
                    {item.uploader || "Unknown Author"}
                  </div>
                </div>

                <div className="text-[10px] font-mono text-zinc-500 flex justify-between pt-2 border-t border-zinc-900">
                  <span>{item.resolution || item.formatNote || item.container.toUpperCase()}</span>
                  <span>{(item.filesizeBytes / (1024 * 1024)).toFixed(1)} MB</span>
                </div>
              </div>

              {/* Action row */}
              <div className="p-3 bg-zinc-900/40 border-t border-zinc-900 flex items-center justify-between">
                <Button
                  size="sm"
                  variant="primary"
                  onClick={() => api.openMediaFile(item.localPath)}
                  className="text-xs h-7 px-3 flex items-center space-x-1.5 cursor-pointer"
                >
                  <Play className="w-3 h-3 fill-current" />
                  <span>Play</span>
                </Button>

                <div className="flex items-center space-x-1">
                  <Button
                    size="icon"
                    variant="ghost"
                    onClick={() => api.revealInFolder(item.localPath)}
                    className="h-7 w-7 text-zinc-400 hover:text-zinc-100"
                    title="Reveal in File Explorer"
                  >
                    <FolderOpen className="w-3.5 h-3.5" />
                  </Button>

                  <Button
                    size="icon"
                    variant="ghost"
                    onClick={() => deleteLibraryItem(item.id, true)}
                    className="h-7 w-7 text-zinc-500 hover:text-red-400"
                    title="Delete item and local file"
                  >
                    <Trash2 className="w-3.5 h-3.5" />
                  </Button>
                </div>
              </div>
            </div>
          ))}
        </div>
      )}
    </div>
  );
};

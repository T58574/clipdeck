import React, { useEffect, useState } from "react";
import { SlidersHorizontal, Plus, Trash2 } from "lucide-react";
import { useAppStore } from "../store/useAppStore";
import { Preset } from "../types";
import { Button } from "../components/ui/Button";
import { Badge } from "../components/ui/Badge";
import { Card } from "../components/ui/Card";
import { Input } from "../components/ui/Input";

export const PresetsView: React.FC = () => {
  const { presets, fetchPresets, activePresetId, setActivePresetId, savePreset, deletePreset } = useAppStore();
  const [isEditing, setIsEditing] = useState(false);
  const [editPreset, setEditPreset] = useState<Preset>({
    id: "",
    name: "",
    description: "",
    preferredContainer: "mp4",
    preferredVideoCodec: "h264",
    preferredAudioCodec: "aac",
    maxResolution: "1080p",
    audioOnly: false,
    embedThumbnail: true,
    embedSubtitles: false,
    autoFallback: true,
    isDefault: false,
  });

  useEffect(() => {
    fetchPresets();
  }, [fetchPresets]);

  const handleCreateNew = () => {
    setEditPreset({
      id: "preset-" + Math.random().toString(36).substring(2, 9),
      name: "Custom Studio Profile",
      description: "Custom format configuration with preferred stream constraints",
      preferredContainer: "mp4",
      preferredVideoCodec: "h264",
      preferredAudioCodec: "aac",
      maxResolution: "1080p",
      audioOnly: false,
      embedThumbnail: true,
      embedSubtitles: false,
      autoFallback: true,
      isDefault: false,
    });
    setIsEditing(true);
  };

  const handleSave = async (e: React.FormEvent) => {
    e.preventDefault();
    await savePreset(editPreset);
    setIsEditing(false);
  };

  return (
    <div className="max-w-4xl mx-auto py-8 px-6 space-y-6 select-none">
      <div className="flex items-center justify-between border-b border-zinc-900 pb-4">
        <div>
          <h1 className="text-xl font-bold font-mono text-zinc-100 flex items-center space-x-2">
            <SlidersHorizontal className="w-5 h-5 text-zinc-400" />
            <span>Format Presets</span>
          </h1>
          <p className="text-xs font-mono text-zinc-500 mt-0.5">
            Configure default resolution, codecs, audio extraction, and container profiles
          </p>
        </div>

        <Button size="sm" variant="primary" onClick={handleCreateNew} className="text-xs font-mono flex items-center space-x-1.5">
          <Plus className="w-3.5 h-3.5" />
          <span>New Preset</span>
        </Button>
      </div>

      {/* Preset cards */}
      <div className="grid grid-cols-1 sm:grid-cols-2 gap-4">
        {presets.map((preset) => {
          const isActive = activePresetId === preset.id;
          return (
            <Card
              key={preset.id}
              active={isActive}
              className="p-5 space-y-3 flex flex-col justify-between"
            >
              <div className="space-y-2">
                <div className="flex items-center justify-between">
                  <span className="text-sm font-bold font-mono text-zinc-100">{preset.name}</span>
                  {isActive && <Badge variant="active">ACTIVE</Badge>}
                </div>
                <p className="text-xs text-zinc-400 leading-relaxed font-sans">{preset.description}</p>
              </div>

              <div className="pt-3 border-t border-zinc-900 flex items-center justify-between text-xs font-mono text-zinc-500">
                <span>
                  {preset.audioOnly ? "Audio Extract" : "Video + Audio"} • {preset.preferredContainer.toUpperCase()}
                </span>
                <div className="flex items-center space-x-2">
                  {!isActive && (
                    <Button
                      size="sm"
                      variant="outline"
                      onClick={() => setActivePresetId(preset.id)}
                      className="text-xs h-7 px-2.5"
                    >
                      Set Active
                    </Button>
                  )}
                  {!preset.isDefault && (
                    <button
                      onClick={() => deletePreset(preset.id)}
                      className="text-zinc-600 hover:text-red-400 p-1 cursor-pointer"
                    >
                      <Trash2 className="w-3.5 h-3.5" />
                    </button>
                  )}
                </div>
              </div>
            </Card>
          );
        })}
      </div>

      {/* Preset Editor Modal */}
      {isEditing && (
        <div className="fixed inset-0 z-50 bg-black/85 backdrop-blur-sm flex items-center justify-center p-4">
          <div className="w-full max-w-lg bg-zinc-950 border border-zinc-800 rounded-lg p-6 space-y-4 shadow-2xl">
            <h3 className="text-sm font-bold font-mono text-zinc-100">Create Preset</h3>
            <form onSubmit={handleSave} className="space-y-3 text-xs font-mono">
              <div>
                <label className="text-zinc-400">Preset Name</label>
                <Input
                  value={editPreset.name}
                  onChange={(e) => setEditPreset({ ...editPreset, name: e.target.value })}
                  required
                  className="mt-1"
                />
              </div>

              <div>
                <label className="text-zinc-400">Description</label>
                <Input
                  value={editPreset.description}
                  onChange={(e) => setEditPreset({ ...editPreset, description: e.target.value })}
                  className="mt-1"
                />
              </div>

              <div className="grid grid-cols-2 gap-3">
                <div>
                  <label className="text-zinc-400">Target Container</label>
                  <select
                    value={editPreset.preferredContainer}
                    onChange={(e) => setEditPreset({ ...editPreset, preferredContainer: e.target.value })}
                    className="w-full mt-1 bg-zinc-900 border border-zinc-800 text-zinc-200 px-3 py-2 rounded"
                  >
                    <option value="mp4">MP4 (Universal)</option>
                    <option value="mkv">MKV (Matroska)</option>
                    <option value="webm">WebM</option>
                    <option value="mp3">MP3 (Audio)</option>
                    <option value="flac">FLAC (Lossless)</option>
                  </select>
                </div>

                <div>
                  <label className="text-zinc-400">Max Resolution</label>
                  <select
                    value={editPreset.maxResolution || "best"}
                    onChange={(e) => setEditPreset({ ...editPreset, maxResolution: e.target.value })}
                    className="w-full mt-1 bg-zinc-900 border border-zinc-800 text-zinc-200 px-3 py-2 rounded"
                  >
                    <option value="best">Best Available</option>
                    <option value="2160p">4K UHD (2160p)</option>
                    <option value="1440p">1440p QHD</option>
                    <option value="1080p">1080p FHD</option>
                    <option value="720p">720p HD</option>
                  </select>
                </div>
              </div>

              <div className="flex items-center space-x-2 pt-2">
                <input
                  type="checkbox"
                  id="chk-auto"
                  checked={editPreset.autoFallback}
                  onChange={(e) => setEditPreset({ ...editPreset, autoFallback: e.target.checked })}
                  className="rounded border-zinc-800"
                />
                <label htmlFor="chk-auto" className="text-zinc-300 cursor-pointer">
                  Enable Automatic Fallback (avoids download failure if preferred stream missing)
                </label>
              </div>

              <div className="flex justify-end space-x-2 pt-4 border-t border-zinc-900">
                <Button variant="ghost" size="sm" type="button" onClick={() => setIsEditing(false)}>
                  Cancel
                </Button>
                <Button variant="primary" size="sm" type="submit">
                  Save Preset
                </Button>
              </div>
            </form>
          </div>
        </div>
      )}
    </div>
  );
};

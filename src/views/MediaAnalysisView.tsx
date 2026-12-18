import React, { useState } from "react";
import {
  Download,
  Check,
  Sliders,
  User,
  Eye,
  Calendar,
  FileText,
  Volume2,
  Tv,
  ArrowLeft,
} from "lucide-react";
import { useAppStore } from "../store/useAppStore";
import { Button } from "../components/ui/Button";
import { Badge } from "../components/ui/Badge";
import { Card } from "../components/ui/Card";
import { AdvancedFormatModal } from "../components/AdvancedFormatModal";

export const MediaAnalysisView: React.FC = () => {
  const {
    metadata,
    playlistInfo,
    selectedFormat,
    selectFormat,
    startDownloadCurrent,
    setActiveTab,
    resetAnalysis,
    setAdvancedFormatModalOpen,
  } = useAppStore();

  const [selectedSubtitle, setSelectedSubtitle] = useState<string>("none");

  if (!metadata && !playlistInfo) {
    return (
      <div className="p-12 text-center space-y-4">
        <div className="text-zinc-500 font-mono text-sm">No active media analysis.</div>
        <Button variant="outline" size="sm" onClick={() => setActiveTab("home")}>
          Return to URL input
        </Button>
      </div>
    );
  }

  // If playlist was returned
  if (playlistInfo) {
    return (
      <div className="max-w-4xl mx-auto py-8 px-6 space-y-6 select-none">
        <div className="flex items-center space-x-3">
          <Button variant="outline" size="sm" onClick={() => setActiveTab("home")}>
            <ArrowLeft className="w-3.5 h-3.5 mr-1" />
            <span>Back</span>
          </Button>
          <h2 className="text-lg font-bold font-mono text-zinc-100">{playlistInfo.title}</h2>
          <Badge variant="outline">{playlistInfo.videoCount} Items</Badge>
        </div>

        <Card className="p-4 space-y-3">
          <div className="text-xs font-mono text-zinc-400">Playlist Entries:</div>
          <div className="max-h-96 overflow-y-auto space-y-2">
            {playlistInfo.items.map((item) => (
              <div
                key={item.id}
                className="p-2.5 bg-zinc-900/40 border border-zinc-800 rounded flex items-center justify-between text-xs font-mono"
              >
                <div className="flex items-center space-x-3 overflow-hidden">
                  <span className="text-zinc-500 w-6 text-right font-bold">{item.index}.</span>
                  <span className="text-zinc-200 truncate">{item.title}</span>
                </div>
                <Badge variant="outline">{item.durationSecs ? `${Math.floor(item.durationSecs / 60)}m` : "N/A"}</Badge>
              </div>
            ))}
          </div>
          <Button variant="primary" size="md" onClick={() => setActiveTab("batch")} className="w-full">
            Open in Batch Downloader
          </Button>
        </Card>
      </div>
    );
  }

  if (!metadata) return null;

  // Curate human-readable smart format cards
  const videoFormats = metadata.formats.filter((f) => f.hasVideo);
  const audioFormats = metadata.formats.filter((f) => f.hasAudio && !f.hasVideo);

  // Group by distinct heights from 4K/2K down to 360p/240p/144p
  const heights = [4320, 2160, 1440, 1080, 720, 480, 360, 240, 144];
  const matchedOptions = heights
    .map((h) => videoFormats.find((f) => f.height === h))
    .filter(Boolean) as typeof metadata.formats;

  const curatedOptions = matchedOptions.length > 0 ? matchedOptions : videoFormats.slice(0, 6);

  const bestAudio = audioFormats[0] || metadata.formats.find((f) => f.id === metadata.bestAudioFormatId);

  const durationStr = metadata.duration
    ? `${Math.floor(metadata.duration / 60)}:${(metadata.duration % 60).toString().padStart(2, "0")}`
    : "Live / Unknown";

  return (
    <div className="max-w-4xl mx-auto py-8 px-6 space-y-8 select-none">
      {/* Top action bar */}
      <div className="flex items-center justify-between border-b border-zinc-900 pb-4">
        <button
          onClick={() => {
            resetAnalysis();
            setActiveTab("home");
          }}
          className="flex items-center space-x-2 text-xs font-mono text-zinc-400 hover:text-zinc-100 transition-colors cursor-pointer"
        >
          <ArrowLeft className="w-3.5 h-3.5" />
          <span>New Analysis</span>
        </button>

        <div className="flex items-center space-x-2">
          <Badge variant="outline" className="text-[10px] text-zinc-400 font-mono">
            {metadata.formats.length} STREAMS EXTRACTED
          </Badge>
        </div>
      </div>

      {/* Media Header Showcase */}
      <div className="grid grid-cols-1 md:grid-cols-3 gap-6 items-start">
        <div className="md:col-span-1 aspect-video bg-zinc-950 border border-zinc-800 rounded-lg overflow-hidden relative shadow-lg">
          {metadata.thumbnailUrl ? (
            <img
              src={metadata.thumbnailUrl}
              alt={metadata.title}
              className="w-full h-full object-cover"
            />
          ) : (
            <div className="w-full h-full flex items-center justify-center text-zinc-600 font-mono text-xs">
              No Thumbnail
            </div>
          )}
          <div className="absolute bottom-2 right-2 px-1.5 py-0.5 bg-black/90 border border-zinc-800 rounded text-[10px] font-mono text-zinc-200">
            {durationStr}
          </div>
        </div>

        <div className="md:col-span-2 space-y-3">
          <h2 className="text-lg sm:text-xl font-bold font-mono text-zinc-100 tracking-tight leading-snug">
            {metadata.title}
          </h2>

          <div className="flex flex-wrap gap-4 text-xs font-mono text-zinc-400">
            {metadata.uploader && (
              <div className="flex items-center space-x-1.5">
                <User className="w-3.5 h-3.5 text-zinc-500" />
                <span>{metadata.uploader}</span>
              </div>
            )}
            {metadata.viewCount && (
              <div className="flex items-center space-x-1.5">
                <Eye className="w-3.5 h-3.5 text-zinc-500" />
                <span>{metadata.viewCount.toLocaleString()} views</span>
              </div>
            )}
            {metadata.uploadDate && (
              <div className="flex items-center space-x-1.5">
                <Calendar className="w-3.5 h-3.5 text-zinc-500" />
                <span>{metadata.uploadDate}</span>
              </div>
            )}
          </div>

          {metadata.description && (
            <p className="text-xs text-zinc-500 line-clamp-2 leading-relaxed">
              {metadata.description}
            </p>
          )}
        </div>
      </div>

      {/* Format Selection Matrix */}
      <div className="space-y-4">
        <div className="flex items-center justify-between">
          <div className="text-xs font-mono text-zinc-400 uppercase tracking-wider flex items-center space-x-2">
            <span>Recommended Formats</span>
          </div>

          <Button
            variant="outline"
            size="sm"
            onClick={() => setAdvancedFormatModalOpen(true)}
            className="text-xs font-mono flex items-center space-x-1.5 h-7"
          >
            <Sliders className="w-3 h-3" />
            <span>Advanced Inspector</span>
          </Button>
        </div>

        <div className="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-3 gap-3">
          {curatedOptions.map((fmt) => {
            const isSelected = selectedFormat?.id === fmt.id;
            const sizeMb = fmt.filesize
              ? (fmt.filesize / (1024 * 1024)).toFixed(1) + " MB"
              : fmt.estimatedFilesize
              ? "~" + (fmt.estimatedFilesize / (1024 * 1024)).toFixed(1) + " MB"
              : "Dynamic Stream";

            return (
              <Card
                key={fmt.id}
                active={isSelected}
                onClick={() => selectFormat(fmt)}
                className="p-4 cursor-pointer relative space-y-2 hover:bg-zinc-900/40"
              >
                <div className="flex items-center justify-between">
                  <div className="flex items-center space-x-2">
                    <Tv className="w-4 h-4 text-zinc-400" />
                    <span className="text-sm font-bold font-mono text-zinc-100">{fmt.resolutionLabel}</span>
                  </div>
                  {isSelected && (
                    <div className="w-5 h-5 rounded-full bg-zinc-100 text-zinc-950 flex items-center justify-center">
                      <Check className="w-3 h-3 stroke-[3]" />
                    </div>
                  )}
                </div>

                <div className="text-xs font-mono text-zinc-400 flex justify-between">
                  <span>{fmt.container.toUpperCase()} • {fmt.fps || 30} FPS</span>
                  <span>{sizeMb}</span>
                </div>

                <div className="pt-2 flex items-center justify-between text-[10px] font-mono text-zinc-500 border-t border-zinc-900">
                  <span>Compatibility: {fmt.compatibilityScore}%</span>
                  <span>Score: {fmt.qualityScore}</span>
                </div>
              </Card>
            );
          })}

          {bestAudio && (
            <Card
              active={selectedFormat?.id === bestAudio.id}
              onClick={() => selectFormat(bestAudio)}
              className="p-4 cursor-pointer relative space-y-2 hover:bg-zinc-900/40"
            >
              <div className="flex items-center justify-between">
                <div className="flex items-center space-x-2">
                  <Volume2 className="w-4 h-4 text-zinc-400" />
                  <span className="text-sm font-bold font-mono text-zinc-100">Audio Stream</span>
                </div>
                {selectedFormat?.id === bestAudio.id && (
                  <div className="w-5 h-5 rounded-full bg-zinc-100 text-zinc-950 flex items-center justify-center">
                    <Check className="w-3 h-3 stroke-[3]" />
                  </div>
                )}
              </div>

              <div className="text-xs font-mono text-zinc-400 flex justify-between">
                <span>{bestAudio.container.toUpperCase()} • Pure Audio</span>
                <span>{bestAudio.audioBitrate ? `${Math.round(bestAudio.audioBitrate)} kbps` : "High Fidelity"}</span>
              </div>

              <div className="pt-2 flex items-center justify-between text-[10px] font-mono text-zinc-500 border-t border-zinc-900">
                <span>Direct Audio Track</span>
                <span>ID3 / Cover Art</span>
              </div>
            </Card>
          )}
        </div>
      </div>

      {/* Optional Subtitles & Chapters */}
      {metadata.availableSubtitles.length > 0 && (
        <div className="p-4 bg-zinc-950 border border-zinc-800 rounded-lg space-y-2">
          <div className="text-xs font-mono text-zinc-400 flex items-center justify-between">
            <span className="flex items-center space-x-2">
              <FileText className="w-3.5 h-3.5 text-zinc-500" />
              <span>Available Subtitles</span>
            </span>
            <select
              value={selectedSubtitle}
              onChange={(e) => setSelectedSubtitle(e.target.value)}
              className="bg-black border border-zinc-800 text-xs font-mono text-zinc-200 px-2 py-1 rounded"
            >
              <option value="none">No Subtitles</option>
              {metadata.availableSubtitles.map((s, idx) => (
                <option key={idx} value={s.languageCode}>
                  {s.language} ({s.ext.toUpperCase()})
                </option>
              ))}
            </select>
          </div>
        </div>
      )}

      {/* Action Footer */}
      <div className="p-4 bg-zinc-950 border border-zinc-800 rounded-lg flex flex-col sm:flex-row items-center justify-between gap-4">
        <div className="text-xs font-mono space-y-0.5">
          <div className="text-zinc-200 font-medium">
            Ready to download: {selectedFormat?.humanLabel || selectedFormat?.resolutionLabel || "Selected Stream"}
          </div>
          <div className="text-zinc-500">
            Automatic stream merging via FFmpeg & integrity verification via FFprobe
          </div>
        </div>

        <Button
          size="lg"
          variant="primary"
          onClick={startDownloadCurrent}
          className="w-full sm:w-auto px-8 font-mono flex items-center space-x-2 shrink-0 cursor-pointer"
        >
          <Download className="w-4 h-4" />
          <span>Start Download</span>
        </Button>
      </div>

      <AdvancedFormatModal />
    </div>
  );
};

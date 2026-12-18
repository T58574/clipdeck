import React, { useEffect } from "react";
import { ArrowRight, Shield, AlertTriangle, Play, Loader2 } from "lucide-react";
import { useAppStore } from "../store/useAppStore";
import { Input } from "../components/ui/Input";
import { Button } from "../components/ui/Button";
import { Badge } from "../components/ui/Badge";
import { Card } from "../components/ui/Card";
import { api } from "../lib/api";

export const HomeView: React.FC = () => {
  const {
    urlInput,
    setUrlInput,
    analyze,
    isAnalyzing,
    analysisError,
    presets,
    fetchPresets,
    activePresetId,
    setActivePresetId,
    libraryItems,
    fetchLibrary,
    setActiveTab,
  } = useAppStore();

  useEffect(() => {
    fetchPresets();
    fetchLibrary();
  }, [fetchPresets, fetchLibrary]);

  const handleSubmit = (e: React.FormEvent) => {
    e.preventDefault();
    if (urlInput.trim() && !isAnalyzing) {
      analyze();
    }
  };

  const handlePaste = async () => {
    try {
      const text = await navigator.clipboard.readText();
      if (text) {
        setUrlInput(text.trim());
      }
    } catch (_) {}
  };

  return (
    <div className="max-w-4xl mx-auto py-12 px-6 space-y-12">
      {/* Title section */}
      <div className="text-center space-y-3">
        <div className="inline-flex items-center space-x-2 px-3 py-1 rounded-full bg-zinc-950 border border-zinc-800 text-[11px] font-mono text-zinc-400">
          <span className="w-1.5 h-1.5 rounded-full bg-zinc-100" />
          <span>STARTUP-GRADE LOCAL MEDIA WORKSPACE</span>
        </div>
        <h1 className="text-3xl sm:text-4xl font-bold tracking-tight text-zinc-100 font-mono">
          Paste Media URL
        </h1>
        <p className="text-sm text-zinc-400 max-w-lg mx-auto font-sans leading-relaxed">
          Zero-bloat, lossless extraction with intelligent stream pairing, FFmpeg muxing, and strict hardware verification.
        </p>
      </div>

      {/* Main input card */}
      <Card className="p-6 bg-zinc-950 border-zinc-800 shadow-2xl relative">
        <form onSubmit={handleSubmit} className="space-y-4">
          <div className="flex flex-col sm:flex-row gap-3">
            <div className="relative flex-1">
              <Input
                type="text"
                placeholder="https://youtube.com/watch?v=... or https://soundcloud.com/..."
                value={urlInput}
                onChange={(e) => setUrlInput(e.target.value)}
                disabled={isAnalyzing}
                className="h-13 px-4 text-sm bg-black border-zinc-800 text-zinc-100 focus-visible:border-zinc-300 font-mono"
              />
              {!urlInput && (
                <button
                  type="button"
                  onClick={handlePaste}
                  className="absolute right-3 top-1/2 -translate-y-1/2 text-xs font-mono text-zinc-400 hover:text-zinc-200 px-2 py-1 bg-zinc-900 border border-zinc-800 rounded transition-colors cursor-pointer"
                >
                  Paste
                </button>
              )}
            </div>

            <Button
              type="submit"
              size="lg"
              disabled={isAnalyzing || !urlInput.trim()}
              className="h-13 px-6 text-sm font-mono flex items-center space-x-2 shrink-0 cursor-pointer"
            >
              {isAnalyzing ? (
                <>
                  <Loader2 className="w-4 h-4 animate-spin" />
                  <span>Analyzing...</span>
                </>
              ) : (
                <>
                  <span>Analyze</span>
                  <ArrowRight className="w-4 h-4" />
                </>
              )}
            </Button>
          </div>

          {/* Quick preset selector */}
          <div className="flex flex-wrap items-center gap-2 pt-2 border-t border-zinc-900">
            <span className="text-xs font-mono text-zinc-500 mr-2">Target Profile:</span>
            {presets.slice(0, 4).map((p) => {
              const isActive = activePresetId === p.id;
              return (
                <button
                  key={p.id}
                  type="button"
                  onClick={() => setActivePresetId(p.id)}
                  className={`text-xs font-mono px-2.5 py-1 rounded border transition-all cursor-pointer ${
                    isActive
                      ? "bg-zinc-100 text-zinc-950 border-zinc-100 font-semibold"
                      : "bg-zinc-900/50 text-zinc-400 border-zinc-800 hover:text-zinc-200 hover:border-zinc-700"
                  }`}
                >
                  {p.name}
                </button>
              );
            })}
          </div>
        </form>

        {analysisError && (
          <div className="mt-4 p-4 bg-zinc-950 border border-red-900/50 rounded-lg text-xs font-mono text-zinc-200 space-y-2.5 animate-in fade-in duration-150">
            <div className="flex items-center justify-between">
              <div className="font-semibold flex items-center space-x-2 text-red-400">
                <AlertTriangle className="w-4 h-4 text-red-400 shrink-0" />
                <span>Extraction Diagnostics</span>
              </div>
              {typeof analysisError === "object" && analysisError.category && (
                <Badge variant="outline" className="text-[10px] text-zinc-400 border-zinc-800 font-mono">
                  {analysisError.category}
                </Badge>
              )}
            </div>

            <div className="text-zinc-300 leading-relaxed">
              {typeof analysisError === "object" ? analysisError.userMessage : analysisError}
            </div>

            {typeof analysisError === "object" && analysisError.suggestedActions && analysisError.suggestedActions.length > 0 && (
              <div className="space-y-1 pt-1 border-t border-zinc-900">
                <div className="text-zinc-500 text-[11px] font-semibold">Suggested Remediation:</div>
                <ul className="list-disc list-inside text-zinc-400 space-y-0.5 text-[11px]">
                  {analysisError.suggestedActions.map((action, idx) => (
                    <li key={idx}>{action}</li>
                  ))}
                </ul>
              </div>
            )}

            <div className="flex flex-wrap items-center gap-2 pt-2 border-t border-zinc-900">
              <Button
                type="button"
                size="sm"
                variant="outline"
                onClick={() => setActiveTab("settings")}
                className="text-[11px] font-mono cursor-pointer"
              >
                Configure Authentication / Cookies →
              </Button>

              <Button
                type="button"
                size="sm"
                variant="outline"
                onClick={() => setActiveTab("logs")}
                className="text-[11px] font-mono cursor-pointer"
              >
                View System Logs
              </Button>

              {typeof analysisError === "object" && analysisError.technicalMessage && (
                <details className="w-full mt-2 text-[11px] text-zinc-500">
                  <summary className="cursor-pointer hover:text-zinc-300">Technical Details / Stderr</summary>
                  <pre className="mt-1 p-2 bg-black border border-zinc-900 rounded text-[10px] text-zinc-400 overflow-x-auto whitespace-pre-wrap font-mono">
                    {analysisError.technicalMessage}
                  </pre>
                </details>
              )}
            </div>
          </div>
        )}
      </Card>

      {/* Recent downloads */}
      {libraryItems.length > 0 && (
        <div className="space-y-3">
          <div className="flex items-center justify-between text-xs font-mono text-zinc-500 border-b border-zinc-900 pb-2">
            <span>RECENT DOWNLOADS IN LOCAL LIBRARY</span>
            <button
              onClick={() => setActiveTab("library")}
              className="hover:text-zinc-300 transition-colors cursor-pointer"
            >
              View all ({libraryItems.length}) →
            </button>
          </div>

          <div className="grid grid-cols-1 sm:grid-cols-2 gap-3">
            {libraryItems.slice(0, 4).map((item) => (
              <div
                key={item.id}
                onClick={() => api.openMediaFile(item.localPath)}
                className="p-3 bg-zinc-950 border border-zinc-900 rounded-lg hover:border-zinc-700 transition-colors flex items-center justify-between cursor-pointer group"
              >
                <div className="flex items-center space-x-3 overflow-hidden">
                  <div className="w-8 h-8 rounded bg-zinc-900 border border-zinc-800 flex items-center justify-center text-zinc-400 group-hover:text-zinc-100 shrink-0">
                    <Play className="w-3.5 h-3.5 fill-current" />
                  </div>
                  <div className="overflow-hidden">
                    <div className="text-xs font-mono text-zinc-200 truncate group-hover:text-white">
                      {item.title}
                    </div>
                    <div className="text-[11px] font-mono text-zinc-500">
                      {item.resolution || item.formatNote || item.container.toUpperCase()} • {(item.filesizeBytes / (1024 * 1024)).toFixed(1)} MB
                    </div>
                  </div>
                </div>
                <Badge variant="outline" className="text-[10px] text-zinc-500 shrink-0 ml-2">
                  {item.container.toUpperCase()}
                </Badge>
              </div>
            ))}
          </div>
        </div>
      )}

      {/* Legal & Product Safety Notice */}
      <div className="p-4 rounded-lg border border-zinc-900 bg-zinc-950/60 text-xs font-mono text-zinc-500 flex items-start space-x-3">
        <Shield className="w-4 h-4 text-zinc-400 shrink-0 mt-0.5" />
        <div className="space-y-1">
          <span className="font-semibold text-zinc-400">Product Safety & Compliance Notice:</span>
          <p className="text-[11px] leading-relaxed text-zinc-500">
            This tool processes publicly accessible media URLs where the user has the necessary rights or permission. Authentication tokens and browser cookies remain strictly local and are never transmitted to external servers.
          </p>
        </div>
      </div>
    </div>
  );
};

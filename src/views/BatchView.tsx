import React from "react";
import { Compass, Loader2, CheckCircle2, XCircle, ArrowRight, Layers } from "lucide-react";
import { useAppStore } from "../store/useAppStore";
import { Button } from "../components/ui/Button";
import { Badge } from "../components/ui/Badge";
import { Card } from "../components/ui/Card";

export const BatchView: React.FC = () => {
  const {
    batchInput,
    setBatchInput,
    isBatchAnalyzing,
    batchResult,
    analyzeBatch,
    queueAllBatchAvailable,
  } = useAppStore();

  const handleTextareaChange = (e: React.ChangeEvent<HTMLTextAreaElement>) => {
    setBatchInput(e.target.value);
  };

  return (
    <div className="max-w-4xl mx-auto py-8 px-6 space-y-6 select-none">
      <div className="border-b border-zinc-900 pb-4">
        <h1 className="text-xl font-bold font-mono text-zinc-100 flex items-center space-x-2">
          <Compass className="w-5 h-5 text-zinc-400" />
          <span>Batch & Playlist Importer</span>
        </h1>
        <p className="text-xs font-mono text-zinc-500 mt-0.5">
          Paste multiple media links (one per line) or import playlist URLs for batch resolution
        </p>
      </div>

      <Card className="p-4 space-y-3">
        <label className="text-xs font-mono text-zinc-400">Media URL List:</label>
        <textarea
          rows={6}
          placeholder="https://youtube.com/watch?v=...&#10;https://youtube.com/watch?v=...&#10;https://soundcloud.com/..."
          value={batchInput}
          onChange={handleTextareaChange}
          className="w-full bg-black border border-zinc-800 rounded-md p-3 text-xs font-mono text-zinc-200 placeholder:text-zinc-600 focus:outline-none focus:border-zinc-400"
        />

        <div className="flex justify-between items-center pt-2">
          <span className="text-xs font-mono text-zinc-500">
            {batchInput.split("\n").filter((l) => l.trim()).length} URLs detected
          </span>
          <Button
            size="sm"
            variant="primary"
            disabled={isBatchAnalyzing || !batchInput.trim()}
            onClick={analyzeBatch}
            className="text-xs font-mono flex items-center space-x-1.5 cursor-pointer"
          >
            {isBatchAnalyzing ? (
              <>
                <Loader2 className="w-3.5 h-3.5 animate-spin" />
                <span>Analyzing Batch...</span>
              </>
            ) : (
              <>
                <span>Analyze All URLs</span>
                <ArrowRight className="w-3.5 h-3.5" />
              </>
            )}
          </Button>
        </div>
      </Card>

      {/* Batch Analysis Summary */}
      {batchResult && (
        <Card className="p-5 space-y-4 animate-in fade-in duration-150">
          <div className="flex flex-col sm:flex-row sm:items-center justify-between gap-2 border-b border-zinc-900 pb-3">
            <div>
              <h3 className="text-sm font-bold font-mono text-zinc-100">Batch Inspection Summary</h3>
              <p className="text-xs font-mono text-zinc-500">
                Found {batchResult.total} items • Available: {batchResult.availableCount} • Unavailable: {batchResult.unavailableCount}
              </p>
            </div>

            <Button
              size="sm"
              variant="primary"
              disabled={batchResult.availableCount === 0}
              onClick={queueAllBatchAvailable}
              className="text-xs font-mono flex items-center space-x-1.5"
            >
              <Layers className="w-3.5 h-3.5" />
              <span>Queue All Available ({batchResult.availableCount})</span>
            </Button>
          </div>

          <div className="max-h-80 overflow-y-auto space-y-2">
            {batchResult.items.map((item, idx) => (
              <div
                key={item.id}
                className="p-3 bg-zinc-900/40 border border-zinc-800 rounded flex items-center justify-between text-xs font-mono"
              >
                <div className="flex items-center space-x-3 overflow-hidden">
                  <span className="text-zinc-600 font-bold w-5">{idx + 1}.</span>
                  <div className="overflow-hidden">
                    <div className="text-zinc-200 font-medium truncate">
                      {item.metadata ? item.metadata.title : item.url}
                    </div>
                    {item.metadata && (
                      <div className="text-[11px] text-zinc-500">{item.metadata.uploader}</div>
                    )}
                  </div>
                </div>

                <div className="shrink-0 ml-3">
                  {item.status === "AVAILABLE" ? (
                    <Badge variant="success" className="flex items-center space-x-1">
                      <CheckCircle2 className="w-3 h-3" />
                      <span>AVAILABLE</span>
                    </Badge>
                  ) : (
                    <Badge variant="error" className="flex items-center space-x-1">
                      <XCircle className="w-3 h-3" />
                      <span>{item.error ? item.error.category : "UNAVAILABLE"}</span>
                    </Badge>
                  )}
                </div>
              </div>
            ))}
          </div>
        </Card>
      )}
    </div>
  );
};

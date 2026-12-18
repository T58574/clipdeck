import React, { useEffect } from "react";
import {
  Layers,
  Pause,
  Play,
  RotateCcw,
  X,
  Trash2,
  AlertCircle,
  CheckCircle2,
  Clock,
  Loader2,
  FolderOpen,
} from "lucide-react";
import { useAppStore } from "../store/useAppStore";
import { Button } from "../components/ui/Button";
import { Badge } from "../components/ui/Badge";
import { ProgressBar } from "../components/ui/ProgressBar";
import { api } from "../lib/api";

export const QueueView: React.FC = () => {
  const {
    queue,
    queueStats,
    fetchQueue,
    cancelJob,
    pauseJob,
    resumeJob,
    retryJob,
    retryAllFailed,
    clearCompleted,
  } = useAppStore();

  useEffect(() => {
    fetchQueue();
    const interval = setInterval(fetchQueue, 1500);
    return () => clearInterval(interval);
  }, [fetchQueue]);

  const getStatusBadge = (status: string) => {
    switch (status) {
      case "DOWNLOADING":
        return (
          <Badge variant="active" className="flex items-center space-x-1">
            <Loader2 className="w-2.5 h-2.5 animate-spin" />
            <span>DOWNLOADING</span>
          </Badge>
        );
      case "PROCESSING":
        return (
          <Badge variant="default" className="flex items-center space-x-1">
            <Loader2 className="w-2.5 h-2.5 animate-spin text-zinc-400" />
            <span>PROCESSING</span>
          </Badge>
        );
      case "VERIFYING":
        return (
          <Badge variant="default" className="flex items-center space-x-1">
            <Loader2 className="w-2.5 h-2.5 animate-spin text-zinc-400" />
            <span>VERIFYING</span>
          </Badge>
        );
      case "COMPLETED":
        return (
          <Badge variant="success" className="flex items-center space-x-1">
            <CheckCircle2 className="w-2.5 h-2.5" />
            <span>COMPLETED</span>
          </Badge>
        );
      case "FAILED":
        return (
          <Badge variant="error" className="flex items-center space-x-1">
            <AlertCircle className="w-2.5 h-2.5" />
            <span>FAILED</span>
          </Badge>
        );
      case "PAUSED":
        return <Badge variant="outline">PAUSED</Badge>;
      default:
        return <Badge variant="outline">QUEUED</Badge>;
    }
  };

  return (
    <div className="max-w-5xl mx-auto py-8 px-6 space-y-6 select-none">
      {/* Top statistics header */}
      <div className="flex flex-col sm:flex-row sm:items-center justify-between gap-4 border-b border-zinc-900 pb-4">
        <div>
          <h1 className="text-xl font-bold font-mono text-zinc-100 flex items-center space-x-2">
            <Layers className="w-5 h-5 text-zinc-400" />
            <span>Download Queue</span>
          </h1>
          <p className="text-xs font-mono text-zinc-500 mt-0.5">
            {queueStats.activeCount} active • {queueStats.queuedCount} queued • {queueStats.completedCount} completed
          </p>
        </div>

        <div className="flex items-center space-x-2">
          {queueStats.failedCount > 0 && (
            <Button
              variant="outline"
              size="sm"
              onClick={retryAllFailed}
              className="text-xs font-mono flex items-center space-x-1.5"
            >
              <RotateCcw className="w-3.5 h-3.5" />
              <span>Retry Failed ({queueStats.failedCount})</span>
            </Button>
          )}

          {queueStats.completedCount > 0 && (
            <Button
              variant="ghost"
              size="sm"
              onClick={clearCompleted}
              className="text-xs font-mono text-zinc-400 hover:text-zinc-200 flex items-center space-x-1.5"
            >
              <Trash2 className="w-3.5 h-3.5" />
              <span>Clear Completed</span>
            </Button>
          )}
        </div>
      </div>

      {/* Queue items list */}
      {queue.length === 0 ? (
        <div className="py-16 text-center border border-dashed border-zinc-900 rounded-lg space-y-2">
          <Clock className="w-8 h-8 text-zinc-700 mx-auto" />
          <div className="text-sm font-mono text-zinc-400">Queue is currently empty</div>
          <p className="text-xs font-sans text-zinc-600">
            Paste a URL on the main screen to analyze and queue new downloads.
          </p>
        </div>
      ) : (
        <div className="space-y-3">
          {queue.map((job) => (
            <div
              key={job.id}
              className="p-4 bg-zinc-950 border border-zinc-800/80 rounded-lg space-y-3 shadow-sm hover:border-zinc-700 transition-colors"
            >
              <div className="flex flex-col sm:flex-row sm:items-center justify-between gap-2">
                <div className="flex items-center space-x-3 overflow-hidden">
                  <div className="w-10 h-10 rounded bg-zinc-900 border border-zinc-800 shrink-0 overflow-hidden">
                    {job.thumbnail ? (
                      <img src={job.thumbnail} alt={job.title} className="w-full h-full object-cover" />
                    ) : (
                      <div className="w-full h-full flex items-center justify-center text-zinc-600 font-mono text-xs">
                        {job.container.toUpperCase()}
                      </div>
                    )}
                  </div>

                  <div className="overflow-hidden">
                    <div className="text-xs font-mono font-medium text-zinc-100 truncate">{job.title}</div>
                    <div className="text-[11px] font-mono text-zinc-500 flex items-center space-x-2 mt-0.5">
                      <span>{job.resolutionLabel || job.container.toUpperCase()}</span>
                      <span>•</span>
                      <span>{job.correlationId}</span>
                      {job.retryCount > 0 && (
                        <>
                          <span>•</span>
                          <span className="text-zinc-400">Retry {job.retryCount}/{job.maxRetries}</span>
                        </>
                      )}
                    </div>
                  </div>
                </div>

                <div className="flex items-center space-x-3 shrink-0 self-end sm:self-auto">
                  {getStatusBadge(job.status)}

                  <div className="flex items-center space-x-1">
                    {job.status === "DOWNLOADING" && (
                      <Button variant="ghost" size="icon" onClick={() => pauseJob(job.id)} title="Pause">
                        <Pause className="w-3.5 h-3.5" />
                      </Button>
                    )}

                    {job.status === "PAUSED" && (
                      <Button variant="ghost" size="icon" onClick={() => resumeJob(job.id)} title="Resume">
                        <Play className="w-3.5 h-3.5" />
                      </Button>
                    )}

                    {(job.status === "FAILED" || job.status === "CANCELLED") && (
                      <Button variant="ghost" size="icon" onClick={() => retryJob(job.id)} title="Retry">
                        <RotateCcw className="w-3.5 h-3.5" />
                      </Button>
                    )}

                    {job.status === "COMPLETED" && job.finalPath && (
                      <Button
                        variant="ghost"
                        size="icon"
                        onClick={() => api.revealInFolder(job.finalPath!)}
                        title="Reveal in Folder"
                      >
                        <FolderOpen className="w-3.5 h-3.5" />
                      </Button>
                    )}

                    {job.status !== "COMPLETED" && (
                      <Button variant="ghost" size="icon" onClick={() => cancelJob(job.id)} title="Cancel">
                        <X className="w-3.5 h-3.5" />
                      </Button>
                    )}
                  </div>
                </div>
              </div>

              {/* Progress bar */}
              {(job.status === "DOWNLOADING" || job.status === "PROCESSING" || job.status === "VERIFYING") && (
                <div className="space-y-1 pt-1">
                  <ProgressBar percent={job.progress.percent} stage={job.progress.stage} />
                  <div className="text-[11px] font-mono text-zinc-500 flex justify-between">
                    <span>{job.progress.message}</span>
                  </div>
                </div>
              )}

              {/* Error message */}
              {job.error && (
                <div className="p-2.5 bg-zinc-900 border border-zinc-800 rounded text-xs font-mono text-zinc-300 space-y-1">
                  <div className="font-semibold text-zinc-200">{job.error.userMessage}</div>
                  <div className="text-zinc-500 text-[11px]">{job.error.technicalMessage}</div>
                  {job.error.suggestedActions.length > 0 && (
                    <div className="text-zinc-400 text-[11px] pt-1">
                      Action: {job.error.suggestedActions[0]}
                    </div>
                  )}
                </div>
              )}
            </div>
          ))}
        </div>
      )}
    </div>
  );
};

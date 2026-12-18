import React, { useEffect } from "react";
import { Terminal, RefreshCw, Copy, Check } from "lucide-react";
import { useAppStore } from "../store/useAppStore";
import { Button } from "../components/ui/Button";
import { Badge } from "../components/ui/Badge";

export const LogsView: React.FC = () => {
  const { logs, fetchLogs } = useAppStore();
  const [copied, setCopied] = React.useState(false);

  useEffect(() => {
    fetchLogs();
    const interval = setInterval(fetchLogs, 2000);
    return () => clearInterval(interval);
  }, [fetchLogs]);

  const handleCopyLogs = () => {
    const text = logs
      .map((l) => `[${l.timestamp}] [${l.level}] ${l.correlationId || "SYS"} ${l.message} ${l.technicalDetails || ""}`)
      .join("\n");
    navigator.clipboard.writeText(text);
    setCopied(true);
    setTimeout(() => setCopied(false), 2000);
  };

  return (
    <div className="max-w-5xl mx-auto py-8 px-6 space-y-6 select-none">
      <div className="flex items-center justify-between border-b border-zinc-900 pb-4">
        <div>
          <h1 className="text-xl font-bold font-mono text-zinc-100 flex items-center space-x-2">
            <Terminal className="w-5 h-5 text-zinc-400" />
            <span>System Telemetry & Logs</span>
          </h1>
          <p className="text-xs font-mono text-zinc-500 mt-0.5">
            Structured execution telemetry with sanitized paths and redacted secrets
          </p>
        </div>

        <div className="flex items-center space-x-2">
          <Button size="sm" variant="outline" onClick={handleCopyLogs} className="text-xs font-mono">
            {copied ? <Check className="w-3.5 h-3.5 mr-1" /> : <Copy className="w-3.5 h-3.5 mr-1" />}
            <span>{copied ? "Copied" : "Copy Logs"}</span>
          </Button>
          <Button size="sm" variant="ghost" onClick={fetchLogs} className="text-xs font-mono">
            <RefreshCw className="w-3.5 h-3.5" />
          </Button>
        </div>
      </div>

      <div className="bg-black border border-zinc-800 rounded-lg p-4 font-mono text-xs max-h-[70vh] overflow-y-auto space-y-2">
        {logs.length === 0 ? (
          <div className="text-zinc-600 py-8 text-center">No system errors or diagnostic logs recorded yet.</div>
        ) : (
          logs.map((log, idx) => (
            <div key={idx} className="space-y-0.5 border-b border-zinc-900 pb-2">
              <div className="flex items-center space-x-2 text-[11px]">
                <span className="text-zinc-600">{log.timestamp}</span>
                <Badge variant={log.level === "ERROR" ? "error" : "outline"} className="text-[9px] px-1 py-0">
                  {log.level}
                </Badge>
                {log.correlationId && <span className="text-zinc-500">{log.correlationId}</span>}
              </div>
              <div className="text-zinc-200">{log.message}</div>
              {log.technicalDetails && (
                <div className="text-zinc-500 text-[10px] pl-3 border-l border-zinc-800">
                  {log.technicalDetails}
                </div>
              )}
            </div>
          ))
        )}
      </div>
    </div>
  );
};

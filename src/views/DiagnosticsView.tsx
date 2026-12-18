import React, { useEffect, useState } from "react";
import { Activity, RefreshCw, Copy, Check, ShieldCheck, AlertTriangle, XCircle, ArrowUpCircle } from "lucide-react";
import { useAppStore } from "../store/useAppStore";
import { Button } from "../components/ui/Button";
import { Badge } from "../components/ui/Badge";
import { Card } from "../components/ui/Card";

export const DiagnosticsView: React.FC = () => {
  const {
    diagnostics,
    isRunningDiagnostics,
    runDiagnostics,
    engineStatus,
    fetchEngineStatus,
    updateEngine,
    exportReport,
  } = useAppStore();

  const [copied, setCopied] = useState(false);
  const [isUpdatingEngine, setIsUpdatingEngine] = useState(false);
  const [updateMsg, setUpdateMsg] = useState<string | null>(null);

  useEffect(() => {
    runDiagnostics();
    fetchEngineStatus();
  }, [runDiagnostics, fetchEngineStatus]);

  const handleCopyReport = async () => {
    try {
      const report = await exportReport();
      await navigator.clipboard.writeText(report);
      setCopied(true);
      setTimeout(() => setCopied(false), 2000);
    } catch (_) {}
  };

  const handleUpdateEngine = async () => {
    setIsUpdatingEngine(true);
    setUpdateMsg(null);
    try {
      const res = await updateEngine();
      setUpdateMsg(res || "yt-dlp is up to date.");
    } catch (err: unknown) {
      const msg = err && typeof err === "object" && "userMessage" in err ? (err as { userMessage: string }).userMessage : String(err);
      setUpdateMsg(`Update notice: ${msg}`);
    } finally {
      setIsUpdatingEngine(false);
    }
  };

  return (
    <div className="max-w-4xl mx-auto py-8 px-6 space-y-6 select-none">
      <div className="flex flex-col sm:flex-row sm:items-center justify-between gap-4 border-b border-zinc-900 pb-4">
        <div>
          <h1 className="text-xl font-bold font-mono text-zinc-100 flex items-center space-x-2">
            <Activity className="w-5 h-5 text-zinc-400" />
            <span>Diagnostics & Engine Center</span>
          </h1>
          <p className="text-xs font-mono text-zinc-500 mt-0.5">
            System component health, binary discovery, runtime validation, and engine updates
          </p>
        </div>

        <div className="flex items-center space-x-2">
          <Button
            size="sm"
            variant="outline"
            onClick={handleCopyReport}
            className="text-xs font-mono flex items-center space-x-1.5"
          >
            {copied ? <Check className="w-3.5 h-3.5" /> : <Copy className="w-3.5 h-3.5" />}
            <span>{copied ? "Copied Safe Report" : "Copy Diagnostic Report"}</span>
          </Button>

          <Button
            size="sm"
            variant="primary"
            disabled={isRunningDiagnostics}
            onClick={runDiagnostics}
            className="text-xs font-mono flex items-center space-x-1.5"
          >
            <RefreshCw className={`w-3.5 h-3.5 ${isRunningDiagnostics ? "animate-spin" : ""}`} />
            <span>Run Diagnostic</span>
          </Button>
        </div>
      </div>

      {/* Engine version card */}
      <Card className="p-4 bg-zinc-950 border-zinc-800 space-y-3">
        <div className="flex flex-col sm:flex-row sm:items-center justify-between gap-3">
          <div className="space-y-1">
            <div className="text-xs font-mono text-zinc-400 uppercase tracking-wider">Independent Downloader Engine</div>
            <div className="text-sm font-bold font-mono text-zinc-100">
              yt-dlp Core (Version: {engineStatus?.currentVersion || "Checking..."})
            </div>
            <div className="text-[11px] font-mono text-zinc-500">
              Updated separately from the main desktop app to maintain instant platform compatibility.
            </div>
          </div>

          <Button
            size="sm"
            variant="outline"
            disabled={isUpdatingEngine}
            onClick={handleUpdateEngine}
            className="text-xs font-mono flex items-center space-x-1.5 shrink-0"
          >
            <ArrowUpCircle className="w-3.5 h-3.5" />
            <span>{isUpdatingEngine ? "Checking Update..." : "Check Engine Update"}</span>
          </Button>
        </div>

        {updateMsg && (
          <div className="p-2.5 bg-zinc-900 border border-zinc-800 rounded text-xs font-mono text-zinc-300">
            {updateMsg}
          </div>
        )}
      </Card>

      {/* Health Grid */}
      {diagnostics && (
        <div className="space-y-3">
          <div className="flex items-center justify-between text-xs font-mono text-zinc-500">
            <span>SYSTEM HEALTH CHECKS</span>
            <span>{diagnostics.overallHealthy ? "[OK] ALL SYSTEMS OPERATIONAL" : "[!] ATTENTION REQUIRED"}</span>
          </div>

          <div className="space-y-2">
            {diagnostics.items.map((item, idx) => (
              <div
                key={idx}
                className="p-3.5 bg-zinc-950 border border-zinc-800/80 rounded-lg flex flex-col sm:flex-row sm:items-center justify-between gap-3 font-mono text-xs"
              >
                <div className="space-y-1">
                  <div className="flex items-center space-x-2">
                    <span className="font-bold text-zinc-200">{item.name}</span>
                    {item.version && <span className="text-zinc-500">v{item.version}</span>}
                  </div>
                  <div className="text-[11px] text-zinc-400">{item.message}</div>
                  {item.executablePath && (
                    <div className="text-[10px] text-zinc-600 truncate max-w-lg">
                      Path: {item.executablePath}
                    </div>
                  )}
                </div>

                <div className="shrink-0 self-end sm:self-auto">
                  {item.status === "ok" && (
                    <Badge variant="success" className="flex items-center space-x-1">
                      <ShieldCheck className="w-3 h-3" />
                      <span>HEALTHY</span>
                    </Badge>
                  )}
                  {item.status === "warning" && (
                    <Badge variant="warning" className="flex items-center space-x-1">
                      <AlertTriangle className="w-3 h-3" />
                      <span>WARNING</span>
                    </Badge>
                  )}
                  {(item.status === "error" || item.status === "missing") && (
                    <Badge variant="error" className="flex items-center space-x-1">
                      <XCircle className="w-3 h-3" />
                      <span>{item.status.toUpperCase()}</span>
                    </Badge>
                  )}
                </div>
              </div>
            ))}
          </div>
        </div>
      )}
    </div>
  );
};

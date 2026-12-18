import { create } from "zustand";
import {
  AppSettings,
  BatchAnalysisResult,
  DownloadJob,
  DownloadError,
  EngineVersion,
  LibraryItem,
  LogEntry,
  MediaFormat,
  MediaMetadata,
  PlaylistInfo,
  Preset,
  QueueStats,
  SystemDiagnostic,
} from "../types";
import { api } from "../lib/api";

export type ActiveTab =
  | "home"
  | "analyze"
  | "queue"
  | "library"
  | "presets"
  | "batch"
  | "diagnostics"
  | "settings"
  | "logs";

interface AppState {
  activeTab: ActiveTab;
  setActiveTab: (tab: ActiveTab) => void;

  // Analysis
  urlInput: string;
  setUrlInput: (url: string) => void;
  isAnalyzing: boolean;
  metadata: MediaMetadata | null;
  selectedFormat: MediaFormat | null;
  playlistInfo: PlaylistInfo | null;
  analysisError: DownloadError | string | null;
  analyze: (url?: string) => Promise<void>;
  resetAnalysis: () => void;
  selectFormat: (format: MediaFormat) => void;

  // Batch
  batchInput: string;
  setBatchInput: (val: string) => void;
  isBatchAnalyzing: boolean;
  batchResult: BatchAnalysisResult | null;
  analyzeBatch: () => Promise<void>;
  queueAllBatchAvailable: () => Promise<void>;

  // Queue
  queue: DownloadJob[];
  queueStats: QueueStats;
  fetchQueue: () => Promise<void>;
  startDownloadCurrent: () => Promise<void>;
  cancelJob: (jobId: string) => Promise<void>;
  pauseJob: (jobId: string) => Promise<void>;
  resumeJob: (jobId: string) => Promise<void>;
  retryJob: (jobId: string) => Promise<void>;
  retryAllFailed: () => Promise<void>;
  clearCompleted: () => Promise<void>;

  // Library
  libraryItems: LibraryItem[];
  librarySearch: string;
  libraryFilter: string;
  setLibrarySearch: (q: string) => void;
  setLibraryFilter: (f: string) => void;
  fetchLibrary: () => Promise<void>;
  deleteLibraryItem: (id: string, deleteFile: boolean) => Promise<void>;
  toggleFavorite: (id: string) => Promise<void>;

  // Duplicate warning modal
  duplicateItem: LibraryItem | null;
  setDuplicateItem: (item: LibraryItem | null) => void;

  // Presets
  presets: Preset[];
  activePresetId: string;
  fetchPresets: () => Promise<void>;
  setActivePresetId: (id: string) => void;
  savePreset: (preset: Preset) => Promise<void>;
  deletePreset: (id: string) => Promise<void>;

  // Settings
  settings: AppSettings | null;
  fetchSettings: () => Promise<void>;
  saveSettings: (settings: AppSettings) => Promise<void>;

  // Diagnostics
  diagnostics: SystemDiagnostic | null;
  isRunningDiagnostics: boolean;
  engineStatus: EngineVersion | null;
  logs: LogEntry[];
  runDiagnostics: () => Promise<void>;
  fetchEngineStatus: () => Promise<void>;
  updateEngine: () => Promise<string>;
  fetchLogs: () => Promise<void>;
  exportReport: () => Promise<string>;

  // UI Modals & Appearance
  commandPaletteOpen: boolean;
  setCommandPaletteOpen: (open: boolean) => void;
  advancedFormatModalOpen: boolean;
  setAdvancedFormatModalOpen: (open: boolean) => void;
  termsAccepted: boolean;
  setTermsAccepted: (acc: boolean) => void;
  theme: "oled" | "dark" | "light";
  setTheme: (t: "oled" | "dark" | "light") => void;
  uiScale: "normal" | "large" | "huge";
  setUiScale: (s: "normal" | "large" | "huge") => void;
}

export const useAppStore = create<AppState>((set, get) => ({
  activeTab: "home",
  setActiveTab: (activeTab) => set({ activeTab }),

  urlInput: "",
  setUrlInput: (urlInput) => set({ urlInput }),
  isAnalyzing: false,
  metadata: null,
  selectedFormat: null,
  playlistInfo: null,
  analysisError: null,

  analyze: async (explicitUrl) => {
    const targetUrl = explicitUrl || get().urlInput;
    if (!targetUrl.trim()) return;

    set({ isAnalyzing: true, analysisError: null, metadata: null, playlistInfo: null });
    try {
      // Check duplicate first
      const dup = await api.checkDuplicate(targetUrl);
      if (dup) {
        set({ duplicateItem: dup });
      }

      // Check if playlist
      if (targetUrl.includes("list=") && !targetUrl.includes("watch?v=")) {
        const pInfo = await api.extractPlaylist(targetUrl);
        set({ playlistInfo: pInfo, isAnalyzing: false, activeTab: "analyze" });
        return;
      }

      const meta = await api.analyzeUrl(targetUrl);
      const recommended =
        meta.formats.find((f) => f.id === meta.recommendedFormatId) ||
        meta.formats.find((f) => f.hasVideo) ||
        meta.formats[0];

      set({
        metadata: meta,
        selectedFormat: recommended || null,
        isAnalyzing: false,
        activeTab: "analyze",
      });
    } catch (err: unknown) {
      if (err && typeof err === "object" && "userMessage" in err) {
        set({ isAnalyzing: false, analysisError: err as DownloadError });
      } else {
        set({ isAnalyzing: false, analysisError: String(err) });
      }
    }
  },

  resetAnalysis: () => set({ metadata: null, selectedFormat: null, playlistInfo: null, analysisError: null }),

  selectFormat: (format) => set({ selectedFormat: format }),

  batchInput: "",
  setBatchInput: (batchInput) => set({ batchInput }),
  isBatchAnalyzing: false,
  batchResult: null,

  analyzeBatch: async () => {
    const urls = get()
      .batchInput.split("\n")
      .map((u) => u.trim())
      .filter(Boolean);
    if (urls.length === 0) return;

    set({ isBatchAnalyzing: true });
    try {
      const res = await api.analyzeBatch(urls);
      set({ batchResult: res, isBatchAnalyzing: false });
    } catch (err) {
      set({ isBatchAnalyzing: false });
    }
  },

  queueAllBatchAvailable: async () => {
    const res = get().batchResult;
    if (!res) return;

    for (const item of res.items) {
      if (item.metadata && item.status === "AVAILABLE") {
        const meta = item.metadata;
        const fmt = meta.formats.find((f) => f.id === meta.recommendedFormatId) || meta.formats[0];
        if (fmt) {
          await api.startDownload({
            url: item.url,
            title: meta.title,
            thumbnail: meta.thumbnailUrl,
            uploader: meta.uploader,
            durationSecs: meta.duration,
            formatId: fmt.id,
            videoFormatId: fmt.hasVideo ? fmt.id : undefined,
            audioFormatId: meta.bestAudioFormatId,
            container: fmt.container || "mp4",
            resolutionLabel: fmt.resolutionLabel || "Standard",
          });
        }
      }
    }

    await get().fetchQueue();
    set({ activeTab: "queue" });
  },

  queue: [],
  queueStats: {
    totalJobs: 0,
    queuedCount: 0,
    activeCount: 0,
    completedCount: 0,
    failedCount: 0,
    overallSpeedBytesPerSec: 0,
    totalDownloadedBytes: 0,
  },

  fetchQueue: async () => {
    try {
      const q = await api.getQueue();
      const stats = await api.getQueueStats();
      set({ queue: q, queueStats: stats });
    } catch (_) {}
  },

  startDownloadCurrent: async () => {
    const meta = get().metadata;
    const fmt = get().selectedFormat;
    if (!meta || !fmt) return;

    const isMuxed = fmt.hasVideo && fmt.hasAudio;
    const vidId = fmt.hasVideo ? fmt.id : undefined;
    const audId = isMuxed ? undefined : fmt.hasVideo ? meta.bestAudioFormatId : fmt.hasAudio ? fmt.id : undefined;

    let targetUrl = get().urlInput?.trim();
    if (!targetUrl || !targetUrl.startsWith("http")) {
      targetUrl = `https://www.youtube.com/watch?v=${meta.id}`;
    }

    await api.startDownload({
      url: targetUrl,
      title: meta.title,
      thumbnail: meta.thumbnailUrl,
      uploader: meta.uploader,
      durationSecs: meta.duration,
      formatId: fmt.id,
      videoFormatId: vidId,
      audioFormatId: audId,
      container: fmt.container || "mp4",
      resolutionLabel: fmt.resolutionLabel || fmt.humanLabel,
    });

    await get().fetchQueue();
    set({ activeTab: "queue" });
  },

  cancelJob: async (jobId) => {
    await api.cancelDownload(jobId);
    await get().fetchQueue();
  },

  pauseJob: async (jobId) => {
    await api.pauseDownload(jobId);
    await get().fetchQueue();
  },

  resumeJob: async (jobId) => {
    await api.resumeDownload(jobId);
    await get().fetchQueue();
  },

  retryJob: async (jobId) => {
    await api.retryDownload(jobId);
    await get().fetchQueue();
  },

  retryAllFailed: async () => {
    await api.retryAllFailed();
    await get().fetchQueue();
  },

  clearCompleted: async () => {
    await api.clearCompletedQueue();
    await get().fetchQueue();
  },

  libraryItems: [],
  librarySearch: "",
  libraryFilter: "all",
  setLibrarySearch: (librarySearch) => {
    set({ librarySearch });
    get().fetchLibrary();
  },
  setLibraryFilter: (libraryFilter) => {
    set({ libraryFilter });
    get().fetchLibrary();
  },

  fetchLibrary: async () => {
    try {
      const search = get().librarySearch || undefined;
      const filter = get().libraryFilter !== "all" ? get().libraryFilter : undefined;
      const items = await api.getLibrary(search, filter);
      set({ libraryItems: items });
    } catch (_) {}
  },

  deleteLibraryItem: async (id, deleteFile) => {
    await api.deleteLibraryItem(id, deleteFile);
    await get().fetchLibrary();
  },

  toggleFavorite: async (id) => {
    await api.toggleLibraryFavorite(id);
    await get().fetchLibrary();
  },

  duplicateItem: null,
  setDuplicateItem: (duplicateItem) => set({ duplicateItem }),

  presets: [],
  activePresetId: "preset-best",
  fetchPresets: async () => {
    try {
      const p = await api.getPresets();
      set({ presets: p });
    } catch (_) {}
  },
  setActivePresetId: (activePresetId) => set({ activePresetId }),
  savePreset: async (preset) => {
    await api.savePreset(preset);
    await get().fetchPresets();
  },
  deletePreset: async (id) => {
    await api.deletePreset(id);
    await get().fetchPresets();
  },

  settings: null,
  fetchSettings: async () => {
    try {
      const s = await api.getSettings();
      set({ settings: s });
    } catch (_) {}
  },
  saveSettings: async (settings) => {
    await api.saveSettings(settings);
    set({ settings });
  },

  diagnostics: null,
  isRunningDiagnostics: false,
  engineStatus: null,
  logs: [],

  runDiagnostics: async () => {
    set({ isRunningDiagnostics: true });
    try {
      const diag = await api.runDiagnostics();
      const status = await api.getEngineStatus();
      set({ diagnostics: diag, engineStatus: status, isRunningDiagnostics: false });
    } catch (_) {
      set({ isRunningDiagnostics: false });
    }
  },

  fetchEngineStatus: async () => {
    try {
      const s = await api.getEngineStatus();
      set({ engineStatus: s });
    } catch (_) {}
  },

  updateEngine: async () => {
    const res = await api.updateEngine();
    await get().fetchEngineStatus();
    return res;
  },

  fetchLogs: async () => {
    try {
      const l = await api.getDiagnosticLogs(150);
      set({ logs: l });
    } catch (_) {}
  },

  exportReport: async () => {
    return api.exportDiagnosticReport();
  },

  commandPaletteOpen: false,
  setCommandPaletteOpen: (commandPaletteOpen) => set({ commandPaletteOpen }),
  advancedFormatModalOpen: false,
  setAdvancedFormatModalOpen: (advancedFormatModalOpen) => set({ advancedFormatModalOpen }),
  termsAccepted: true,
  setTermsAccepted: (termsAccepted) => set({ termsAccepted }),
  theme: (localStorage.getItem("0xyt_theme") as "oled" | "dark" | "light") || "oled",
  setTheme: (theme) => {
    localStorage.setItem("0xyt_theme", theme);
    set({ theme });
  },
  uiScale: (localStorage.getItem("0xyt_scale") as "normal" | "large" | "huge") || "large",
  setUiScale: (uiScale) => {
    localStorage.setItem("0xyt_scale", uiScale);
    set({ uiScale });
  },
}));

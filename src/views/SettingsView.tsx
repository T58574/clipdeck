import React, { useEffect, useState } from "react";
import { Settings as SettingsIcon, Save, Cpu, HardDrive } from "lucide-react";
import { useAppStore } from "../store/useAppStore";
import { AppSettings } from "../types";
import { Button } from "../components/ui/Button";
import { Input } from "../components/ui/Input";
import { Card } from "../components/ui/Card";

export const SettingsView: React.FC = () => {
  const { settings, fetchSettings, saveSettings, theme, setTheme, uiScale, setUiScale } = useAppStore();
  const [formData, setFormData] = useState<AppSettings | null>(null);
  const [savedSuccess, setSavedSuccess] = useState(false);

  useEffect(() => {
    fetchSettings();
  }, [fetchSettings]);

  useEffect(() => {
    if (settings) {
      setFormData(settings);
    }
  }, [settings]);

  if (!formData) return null;

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    if (formData) {
      await saveSettings(formData);
      setSavedSuccess(true);
      setTimeout(() => setSavedSuccess(false), 2000);
    }
  };

  return (
    <div className="max-w-4xl mx-auto py-8 px-6 space-y-6 select-none">
      <div className="flex items-center justify-between border-b border-zinc-900 pb-4">
        <div>
          <h1 className="text-xl font-bold font-mono text-zinc-100 flex items-center space-x-2">
            <SettingsIcon className="w-5 h-5 text-zinc-400" />
            <span>Workspace Settings</span>
          </h1>
          <p className="text-xs font-mono text-zinc-500 mt-0.5">
            Configure destination folders, concurrency limits, fallback policies, and binary paths
          </p>
        </div>

        <Button
          size="sm"
          variant="primary"
          onClick={handleSubmit}
          className="text-xs font-mono flex items-center space-x-1.5 cursor-pointer"
        >
          <Save className="w-3.5 h-3.5" />
          <span>{savedSuccess ? "Saved Successfully" : "Save Changes"}</span>
        </Button>
      </div>

      <form onSubmit={handleSubmit} className="space-y-6 text-xs font-mono">
        {/* Section 1: Storage & Downloads */}
        <Card className="p-5 space-y-4">
          <div className="flex items-center space-x-2 text-zinc-200 font-bold border-b border-zinc-900 pb-2">
            <HardDrive className="w-4 h-4 text-zinc-400" />
            <span>Storage & Downloads</span>
          </div>

          <div className="space-y-3">
            <div>
              <label className="text-zinc-400">Download Destination Directory</label>
              <Input
                type="text"
                value={formData.downloadDir}
                onChange={(e) => setFormData({ ...formData, downloadDir: e.target.value })}
                className="mt-1 font-mono text-xs"
              />
            </div>

            <div className="grid grid-cols-1 sm:grid-cols-2 gap-4">
              <div>
                <label className="text-zinc-400">Concurrent Downloads Limit</label>
                <select
                  value={formData.concurrentDownloads}
                  onChange={(e) => setFormData({ ...formData, concurrentDownloads: parseInt(e.target.value, 10) })}
                  className="w-full mt-1 bg-zinc-950 border border-zinc-800 text-zinc-200 px-3 py-2 rounded font-mono text-xs"
                >
                  <option value={1}>1 (Sequential)</option>
                  <option value={2}>2 Concurrent</option>
                  <option value={3}>3 Concurrent (Recommended)</option>
                  <option value={5}>5 Concurrent</option>
                </select>
              </div>

              <div>
                <label className="text-zinc-400">Max Automatic Retries</label>
                <select
                  value={formData.maxRetries}
                  onChange={(e) => setFormData({ ...formData, maxRetries: parseInt(e.target.value, 10) })}
                  className="w-full mt-1 bg-zinc-950 border border-zinc-800 text-zinc-200 px-3 py-2 rounded font-mono text-xs"
                >
                  <option value={1}>1 Retry</option>
                  <option value={3}>3 Retries (Default)</option>
                  <option value={5}>5 Retries</option>
                </select>
              </div>
            </div>
          </div>
        </Card>

        {/* Section 2: Pipeline & Fallback Rules */}
        <Card className="p-5 space-y-4">
          <div className="flex items-center space-x-2 text-zinc-200 font-bold border-b border-zinc-900 pb-2">
            <Cpu className="w-4 h-4 text-zinc-400" />
            <span>Processing & Fallback Rules</span>
          </div>

          <div className="space-y-3">
            <div className="flex items-center space-x-2">
              <input
                type="checkbox"
                id="chk-fallback"
                checked={formData.autoFallback}
                onChange={(e) => setFormData({ ...formData, autoFallback: e.target.checked })}
                className="rounded border-zinc-800"
              />
              <label htmlFor="chk-fallback" className="text-zinc-300 cursor-pointer">
                Automatic Stream Fallback (Never fail download silently; pick next best compatible resolution)
              </label>
            </div>

            <div className="flex items-center space-x-2">
              <input
                type="checkbox"
                id="chk-meta"
                checked={formData.embedMetadata}
                onChange={(e) => setFormData({ ...formData, embedMetadata: e.target.checked })}
                className="rounded border-zinc-800"
              />
              <label htmlFor="chk-meta" className="text-zinc-300 cursor-pointer">
                Embed metadata tags (Title, Artist, Date) directly into media container
              </label>
            </div>

            <div className="flex items-center space-x-2">
              <input
                type="checkbox"
                id="chk-thumb"
                checked={formData.embedThumbnail}
                onChange={(e) => setFormData({ ...formData, embedThumbnail: e.target.checked })}
                className="rounded border-zinc-800"
              />
              <label htmlFor="chk-thumb" className="text-zinc-300 cursor-pointer">
                Embed high-resolution cover art into output file
              </label>
            </div>
          </div>
        </Card>

        {/* Section 0: Appearance & Display Scaling */}
        <Card className="p-5 space-y-4">
          <div className="flex items-center space-x-2 text-zinc-200 font-bold border-b border-zinc-900 pb-2">
            <span>Appearance & Display Scaling (2K / 4K Optimization)</span>
          </div>

          <div className="grid grid-cols-1 sm:grid-cols-2 gap-4">
            <div>
              <label className="text-zinc-400">UI & Font Size Scaling</label>
              <select
                value={uiScale}
                onChange={(e) => setUiScale(e.target.value as "normal" | "large" | "huge")}
                className="w-full mt-1 bg-zinc-950 border border-zinc-800 text-zinc-200 px-3 py-2 rounded font-mono text-xs cursor-pointer"
              >
                <option value="normal">Standard (100% - 1080p Displays)</option>
                <option value="large">Large (125% - 2K Displays / Recommended)</option>
                <option value="huge">Extra Large (150% - 4K Displays)</option>
              </select>
            </div>

            <div>
              <label className="text-zinc-400">Color Palette / Theme</label>
              <select
                value={theme}
                onChange={(e) => setTheme(e.target.value as "oled" | "dark" | "light")}
                className="w-full mt-1 bg-zinc-950 border border-zinc-800 text-zinc-200 px-3 py-2 rounded font-mono text-xs cursor-pointer"
              >
                <option value="oled">Monochrome OLED (Pitch Black #000000)</option>
                <option value="dark">Deep Charcoal Dark (#09090b)</option>
                <option value="light">Clean Studio Light (#f8fafc)</option>
              </select>
            </div>
          </div>
        </Card>

        {/* Section 3: Authentication & Cookies (.txt) */}
        <Card className="p-5 space-y-4">
          <div className="flex items-center space-x-2 text-zinc-200 font-bold border-b border-zinc-900 pb-2">
            <span>YouTube & Media Cookies Authentication (.txt)</span>
          </div>

          <p className="text-zinc-400 leading-relaxed">
            YouTube restricts high-resolution formats (1080p, 4K, audio streams) and enforces bot challenges for unauthenticated requests.
            Providing a local <code className="text-zinc-200 font-mono bg-zinc-900 px-1 py-0.5 rounded">cookies.txt</code> file unlocks all high-quality video and audio streams.
          </p>

          {/* Browser Extension Quick Recommendation Banner */}
          <div className="p-3.5 bg-zinc-900/50 border border-zinc-800 rounded-lg space-y-2">
            <div className="flex items-center justify-between">
              <span className="font-semibold text-zinc-200 text-xs">Recommended Browser Extension:</span>
              <a
                href="https://chromewebstore.google.com/detail/get-cookiestxt-locally/cclelndahbckbenkjhflpdbgdldlbecc"
                target="_blank"
                rel="noreferrer"
                className="text-xs font-mono text-cyan-400 hover:text-cyan-300 underline cursor-pointer"
              >
                Get cookies.txt locally (Chrome Web Store) ↗
              </a>
            </div>
            <ol className="list-decimal list-inside text-zinc-400 text-[11px] space-y-1">
              <li>Install the extension in Chrome, Edge, or Brave.</li>
              <li>Open YouTube (logged into your account) and click the extension icon.</li>
              <li>Click <strong>Export</strong> and save the file as <code className="text-zinc-200">www.youtube.com_cookies.txt</code> into the application root directory.</li>
            </ol>
          </div>

          <div className="space-y-3">
            <div>
              <label className="text-zinc-400">Cookies File Path (.txt)</label>
              <Input
                type="text"
                placeholder="/path/to/cookies.txt"
                value={formData.customCookiesFile || ""}
                onChange={(e) =>
                  setFormData({
                    ...formData,
                    customCookiesFile: e.target.value || undefined,
                  })
                }
                className="mt-1 font-mono text-xs"
              />
            </div>

            <div className="p-3 bg-zinc-950 border border-zinc-800 rounded text-zinc-300 text-[12px] space-y-1">
              <div className="font-semibold text-zinc-100">[Auto-Detection Active]</div>
              <div className="text-zinc-400">
                The engine automatically searches for <code className="text-zinc-200">www.youtube.com_cookies.txt</code> or <code className="text-zinc-200">cookies.txt</code> in the project directory and user download directory.
              </div>
            </div>
          </div>

          <div className="p-2.5 bg-zinc-950 border border-zinc-900 rounded text-zinc-500 text-[11px] leading-tight">
            <span className="text-zinc-400 font-semibold">[Privacy Guarantee]</span> Cookies are processed strictly locally by yt-dlp on your machine and are never uploaded or transmitted to external servers.
          </div>
        </Card>

        {/* Section 4: Custom Binary Executable Paths */}
        <Card className="p-5 space-y-4">
          <div className="flex items-center space-x-2 text-zinc-200 font-bold border-b border-zinc-900 pb-2">
            <span>Custom Binary Overrides (Advanced)</span>
          </div>

          <div className="space-y-3">
            <div>
              <label className="text-zinc-400">Custom yt-dlp Path (Leave blank for auto-discovery)</label>
              <Input
                type="text"
                placeholder="e.g. C:\Python314\Scripts\yt-dlp.exe"
                value={formData.customYtDlpPath || ""}
                onChange={(e) => setFormData({ ...formData, customYtDlpPath: e.target.value || undefined })}
                className="mt-1 font-mono text-xs"
              />
            </div>

            <div>
              <label className="text-zinc-400">Custom FFmpeg Path</label>
              <Input
                type="text"
                placeholder="e.g. C:\Program Files\ShareX\ffmpeg.exe"
                value={formData.customFfmpegPath || ""}
                onChange={(e) => setFormData({ ...formData, customFfmpegPath: e.target.value || undefined })}
                className="mt-1 font-mono text-xs"
              />
            </div>
          </div>
        </Card>
      </form>
    </div>
  );
};

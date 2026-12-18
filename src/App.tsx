import { useEffect } from "react";
import { useAppStore } from "./store/useAppStore";
import { Sidebar } from "./components/Sidebar";
import { Header } from "./components/Header";
import { CommandPaletteModal } from "./components/CommandPaletteModal";
import { DuplicateWarningModal } from "./components/DuplicateWarningModal";
import { HomeView } from "./views/HomeView";
import { MediaAnalysisView } from "./views/MediaAnalysisView";
import { QueueView } from "./views/QueueView";
import { LibraryView } from "./views/LibraryView";
import { PresetsView } from "./views/PresetsView";
import { BatchView } from "./views/BatchView";
import { DiagnosticsView } from "./views/DiagnosticsView";
import { SettingsView } from "./views/SettingsView";
import { LogsView } from "./views/LogsView";

export function App() {
  const {
    activeTab,
    setActiveTab,
    analyze,
    urlInput,
    theme,
    uiScale,
  } = useAppStore();

  useEffect(() => {
    // Apply UI scale
    document.documentElement.classList.remove("scale-normal", "scale-large", "scale-huge");
    document.documentElement.classList.add(`scale-${uiScale}`);

    // Apply theme
    document.body.classList.remove("theme-oled", "theme-dark", "theme-light");
    document.body.classList.add(`theme-${theme}`);
  }, [theme, uiScale]);

  useEffect(() => {
    const handleGlobalKeyDown = (e: KeyboardEvent) => {
      const isCmdOrCtrl = e.ctrlKey || e.metaKey;

      if (isCmdOrCtrl && e.key === "1") {
        e.preventDefault();
        setActiveTab("home");
      } else if (isCmdOrCtrl && (e.key === "2" || e.key.toLowerCase() === "j")) {
        e.preventDefault();
        setActiveTab("queue");
      } else if (isCmdOrCtrl && (e.key === "3" || e.key.toLowerCase() === "l")) {
        e.preventDefault();
        setActiveTab("library");
      } else if (isCmdOrCtrl && e.key === "4") {
        e.preventDefault();
        setActiveTab("batch");
      } else if (isCmdOrCtrl && e.key === "5") {
        e.preventDefault();
        setActiveTab("presets");
      } else if (isCmdOrCtrl && e.key === "6") {
        e.preventDefault();
        setActiveTab("diagnostics");
      } else if (isCmdOrCtrl && e.key === "7") {
        e.preventDefault();
        setActiveTab("settings");
      } else if (isCmdOrCtrl && e.key === "8") {
        e.preventDefault();
        setActiveTab("logs");
      } else if (isCmdOrCtrl && e.key === "Enter" && activeTab === "home" && urlInput.trim()) {
        e.preventDefault();
        analyze();
      }
    };

    window.addEventListener("keydown", handleGlobalKeyDown);
    return () => window.removeEventListener("keydown", handleGlobalKeyDown);
  }, [activeTab, setActiveTab, analyze, urlInput]);

  return (
    <div className="flex h-screen w-screen bg-black text-zinc-100 antialiased overflow-hidden select-none">
      {/* Sidebar */}
      <Sidebar />

      {/* Main Content Area */}
      <div className="flex-1 flex flex-col h-screen overflow-hidden bg-black">
        <Header />

        <main className="flex-1 overflow-y-auto bg-black pb-12">
          {activeTab === "home" && <HomeView />}
          {activeTab === "analyze" && <MediaAnalysisView />}
          {activeTab === "queue" && <QueueView />}
          {activeTab === "library" && <LibraryView />}
          {activeTab === "presets" && <PresetsView />}
          {activeTab === "batch" && <BatchView />}
          {activeTab === "diagnostics" && <DiagnosticsView />}
          {activeTab === "settings" && <SettingsView />}
          {activeTab === "logs" && <LogsView />}
        </main>
      </div>

      {/* Modals */}
      <CommandPaletteModal />
      <DuplicateWarningModal />
    </div>
  );
}

export default App;

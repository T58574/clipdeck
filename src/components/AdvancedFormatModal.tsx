import React from "react";
import { X, Check } from "lucide-react";
import { useAppStore } from "../store/useAppStore";
import { Button } from "./ui/Button";
import { Badge } from "./ui/Badge";

export const AdvancedFormatModal: React.FC = () => {
  const { advancedFormatModalOpen, setAdvancedFormatModalOpen, metadata, selectedFormat, selectFormat } = useAppStore();

  if (!advancedFormatModalOpen || !metadata) return null;

  return (
    <div className="fixed inset-0 z-50 bg-black/85 backdrop-blur-sm flex items-center justify-center p-4 select-none">
      <div className="w-full max-w-4xl max-h-[85vh] bg-zinc-950 border border-zinc-800 rounded-lg flex flex-col shadow-2xl overflow-hidden">
        <div className="p-4 border-b border-zinc-800 flex items-center justify-between">
          <div>
            <h3 className="text-sm font-semibold font-mono text-zinc-100">Advanced Format Inspector</h3>
            <p className="text-xs text-zinc-500 font-mono">Raw stream descriptors extracted from provider manifest</p>
          </div>
          <button
            onClick={() => setAdvancedFormatModalOpen(false)}
            className="text-zinc-500 hover:text-zinc-200 p-1 cursor-pointer"
          >
            <X className="w-5 h-5" />
          </button>
        </div>

        <div className="p-4 overflow-y-auto max-h-[60vh] space-y-2">
          <table className="w-full text-left text-xs font-mono border-collapse">
            <thead>
              <tr className="border-b border-zinc-800 text-zinc-500 uppercase tracking-wider">
                <th className="pb-2">ID</th>
                <th className="pb-2">Resolution / Type</th>
                <th className="pb-2">Container</th>
                <th className="pb-2">Video Codec</th>
                <th className="pb-2">Audio Codec</th>
                <th className="pb-2">Bitrate</th>
                <th className="pb-2">Size</th>
                <th className="pb-2">Action</th>
              </tr>
            </thead>
            <tbody className="divide-y divide-zinc-900">
              {metadata.formats.map((fmt) => {
                const isSelected = selectedFormat?.id === fmt.id;
                const sizeMb = fmt.filesize
                  ? (fmt.filesize / (1024 * 1024)).toFixed(1) + " MB"
                  : fmt.estimatedFilesize
                  ? "~" + (fmt.estimatedFilesize / (1024 * 1024)).toFixed(1) + " MB"
                  : "N/A";

                return (
                  <tr key={fmt.id} className={isSelected ? "bg-zinc-900/60" : "hover:bg-zinc-900/30"}>
                    <td className="py-2.5 font-bold text-zinc-300">{fmt.id}</td>
                    <td className="py-2.5 text-zinc-200">
                      <div className="flex items-center space-x-1.5">
                        <span>{fmt.resolutionLabel}</span>
                        {fmt.hdr && <Badge variant="outline" className="text-[9px]">HDR</Badge>}
                      </div>
                    </td>
                    <td className="py-2.5 text-zinc-400 uppercase">{fmt.container}</td>
                    <td className="py-2.5 text-zinc-400">{fmt.videoCodec || "None (Audio only)"}</td>
                    <td className="py-2.5 text-zinc-400">{fmt.audioCodec || "None (Video only)"}</td>
                    <td className="py-2.5 text-zinc-400">
                      {fmt.videoBitrate ? `${Math.round(fmt.videoBitrate)} kbps` : fmt.audioBitrate ? `${Math.round(fmt.audioBitrate)} kbps` : "-"}
                    </td>
                    <td className="py-2.5 text-zinc-400">{sizeMb}</td>
                    <td className="py-2.5">
                      <Button
                        size="sm"
                        variant={isSelected ? "primary" : "outline"}
                        onClick={() => {
                          selectFormat(fmt);
                          setAdvancedFormatModalOpen(false);
                        }}
                        className="text-xs h-7 px-2.5"
                      >
                        {isSelected ? <Check className="w-3 h-3 mr-1" /> : null}
                        {isSelected ? "Selected" : "Select"}
                      </Button>
                    </td>
                  </tr>
                );
              })}
            </tbody>
          </table>
        </div>

        <div className="p-3 border-t border-zinc-800 bg-zinc-950 flex justify-end">
          <Button variant="secondary" size="sm" onClick={() => setAdvancedFormatModalOpen(false)}>
            Close
          </Button>
        </div>
      </div>
    </div>
  );
};

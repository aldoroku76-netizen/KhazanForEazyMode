import { useState } from "react";
import type { ConnectionStatus } from "../types/trainer";

interface ArchitectureAnatomyProps {
  status: ConnectionStatus;
  activeCount: number;
}

type LayerKey = "presentation" | "core" | "integration";

const LAYER_INFO: Record<LayerKey, { title: string; detail: string }> = {
  presentation: {
    title: "Presentation Layer (React + TS + Lenis)",
    detail:
      "Menangani launcher utama & overlay bulat melayang. Otomatis membekukan animasi dan RAF loop saat jendela tidak aktif.",
  },
  core: {
    title: "Application Core (Rust State & Hotkey)",
    detail:
      "Mengelola adaptive process watcher (1.5s aktif / 4s standby), hotkey global F1–F5 & F9, dan rollback patch otomatis saat keluar.",
  },
  integration: {
    title: "Game Integration (Win32 Memory & AOB)",
    detail:
      "Scanner AOB 64KB chunk dengan boundary overlap dan pointer chain terisolasi agar mudah diperbarui saat game mendapat patch.",
  },
};

export function ArchitectureAnatomy({ status, activeCount }: ArchitectureAnatomyProps) {
  const [selectedLayer, setSelectedLayer] = useState<LayerKey>("core");
  const isAttached = status === "attached";

  return (
    <div className="anatomy-stack">
      <div className="anatomy-card">
        <div className="anatomy-card-head">
          <span className="anatomy-card-title">Anatomi Arsitektur 3-Lapis (Isometrik)</span>
          <span className="anatomy-card-note">
            {isAttached ? `TERHUBUNG · ${activeCount} MODUL AKTIF` : "SIAGA · LOW OVERHEAD"}
          </span>
        </div>

        {/* wheresryan22/anatomy: interactive isometric SVG stack with zero extra npm deps */}
        <svg
          viewBox="0 0 560 230"
          width="100%"
          height="210"
          role="img"
          aria-label="Diagram isometrik arsitektur tiga lapis KhazanForEazyMode"
        >
          <defs>
            <marker
              id="ipcArrow"
              viewBox="0 0 10 10"
              refX="6"
              refY="5"
              markerWidth="5"
              markerHeight="5"
              orient="auto"
            >
              <path d="M 0 1 L 8 5 L 0 9 z" fill="#D6B472" />
            </marker>
          </defs>

          {/* Bottom Isometric Layer: Game Integration */}
          <g
            onClick={() => setSelectedLayer("integration")}
            style={{ cursor: "pointer" }}
          >
            <polygon
              points="160,152 340,122 470,162 290,192"
              fill={selectedLayer === "integration" ? "#261618" : "#15151B"}
              stroke={isAttached ? "#22C55E" : "#B91C1C"}
              strokeWidth={selectedLayer === "integration" ? "1.8" : "1.1"}
            />
            <polygon
              points="160,152 290,192 290,204 160,164"
              fill="#0E0E13"
              stroke="rgba(235,228,220,0.12)"
              strokeWidth="0.8"
            />
            <polygon
              points="290,192 470,162 470,174 290,204"
              fill="#111117"
              stroke="rgba(235,228,220,0.12)"
              strokeWidth="0.8"
            />
            <text x="235" y="160" fill="#F3EFEA" fontSize="11" fontWeight="600">
              Game Integration
            </text>
            <text x="235" y="174" fill="#A8A29E" fontSize="9.5" fontFamily="Consolas, monospace">
              Win32 RPM/WPM + AOB Scanner
            </text>
          </g>

          {/* Middle Isometric Layer: Application Core */}
          <g
            onClick={() => setSelectedLayer("core")}
            style={{ cursor: "pointer" }}
          >
            <polygon
              points="160,96 340,66 470,106 290,136"
              fill={selectedLayer === "core" ? "#261618" : "#181820"}
              stroke={selectedLayer === "core" ? "#D6B472" : "rgba(235,228,220,0.22)"}
              strokeWidth={selectedLayer === "core" ? "1.8" : "1.1"}
            />
            <polygon
              points="160,96 290,136 290,148 160,108"
              fill="#101016"
              stroke="rgba(235,228,220,0.12)"
              strokeWidth="0.8"
            />
            <polygon
              points="290,136 470,106 470,118 290,148"
              fill="#13131A"
              stroke="rgba(235,228,220,0.12)"
              strokeWidth="0.8"
            />
            <text x="235" y="104" fill="#F3EFEA" fontSize="11" fontWeight="600">
              Application Core
            </text>
            <text x="235" y="118" fill="#A8A29E" fontSize="9.5" fontFamily="Consolas, monospace">
              Process Watcher + Global Hotkeys
            </text>
          </g>

          {/* Top Isometric Layer: Presentation */}
          <g
            onClick={() => setSelectedLayer("presentation")}
            style={{ cursor: "pointer" }}
          >
            <polygon
              points="160,40 340,10 470,50 290,80"
              fill={selectedLayer === "presentation" ? "#261618" : "#1D1D26"}
              stroke={selectedLayer === "presentation" ? "#D6B472" : "rgba(235,228,220,0.28)"}
              strokeWidth={selectedLayer === "presentation" ? "1.8" : "1.1"}
            />
            <polygon
              points="160,40 290,80 290,92 160,52"
              fill="#121218"
              stroke="rgba(235,228,220,0.12)"
              strokeWidth="0.8"
            />
            <polygon
              points="290,80 470,50 470,62 290,92"
              fill="#15151C"
              stroke="rgba(235,228,220,0.12)"
              strokeWidth="0.8"
            />
            <text x="235" y="48" fill="#F3EFEA" fontSize="11" fontWeight="600">
              Presentation Layer
            </text>
            <text x="235" y="62" fill="#A8A29E" fontSize="9.5" fontFamily="Consolas, monospace">
              Launcher + Floating Circular Overlay
            </text>
          </g>

          {/* Vertical IPC Connectors */}
          <line
            x1="125"
            y1="52"
            x2="125"
            y2="104"
            stroke="#D6B472"
            strokeWidth="1.4"
            strokeDasharray="3 3"
            markerEnd="url(#ipcArrow)"
          />
          <line
            x1="125"
            y1="112"
            x2="125"
            y2="162"
            stroke="#D6B472"
            strokeWidth="1.4"
            strokeDasharray="3 3"
            markerEnd="url(#ipcArrow)"
          />
          <text x="22" y="80" fill="#D6B472" fontSize="10" fontFamily="Consolas, monospace">
            Tauri IPC
          </text>
          <text x="22" y="138" fill="#D6B472" fontSize="10" fontFamily="Consolas, monospace">
            Win32 API
          </text>
        </svg>

        <div className="anatomy-legend">
          {(["presentation", "core", "integration"] as LayerKey[]).map((key) => (
            <button
              key={key}
              type="button"
              className={`anatomy-legend-item ${selectedLayer === key ? "active" : ""}`}
              onClick={() => setSelectedLayer(key)}
              style={{ textAlign: "left" }}
            >
              <strong>{LAYER_INFO[key].title.split(" (")[0]}</strong>
              <span>{LAYER_INFO[key].detail}</span>
            </button>
          ))}
        </div>
      </div>

      <div className="anatomy-card">
        <div className="anatomy-card-head">
          <span className="anatomy-card-title">Panduan Hotkey Cepat (Tanpa Alt-Tab)</span>
          <span className="anatomy-card-note">GLOBAL SHORTCUT</span>
        </div>
        <p style={{ margin: 0, fontSize: 12, color: "var(--text-secondary)", lineHeight: 1.55 }}>
          Tekan <span className="keycap">F1</span> sampai <span className="keycap">F5</span> langsung di dalam game untuk menyalakan atau mematikan modul. Tekan{" "}
          <span className="keycap">F9</span> kapan saja untuk beralih antara Launcher penuh dan Floating Circular Overlay.
        </p>
      </div>
    </div>
  );
}

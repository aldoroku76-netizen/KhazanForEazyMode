import { useState } from "react";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { GripHorizontal, Maximize2, PowerOff } from "lucide-react";
import appIcon from "../assets/app-icon.webp";
import type { TrainerSnapshot } from "../types/trainer";

interface OverlayViewProps {
  snapshot: TrainerSnapshot;
  isSuspended: boolean;
  onToggleModule: (moduleId: string, enabled?: boolean) => void;
  onDisableAll: () => void;
  onRestoreLauncher: () => void;
}

function isTauriRuntime(): boolean {
  return typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
}

export function OverlayView({
  snapshot,
  isSuspended,
  onToggleModule,
  onDisableAll,
  onRestoreLauncher,
}: OverlayViewProps) {
  const [expanded, setExpanded] = useState(true);
  const isAttached = snapshot.status === "attached";
  const activeCount = snapshot.modules.filter((m) => m.enabled).length;

  const handleStartDrag = () => {
    if (isTauriRuntime()) {
      void getCurrentWindow().startDragging();
    }
  };

  return (
    <div className={`overlay-root ${isSuspended ? "window-suspended" : ""}`}>
      <div className="overlay-orb-row">
        <button
          type="button"
          className={`overlay-orb ${isAttached ? "connected" : ""}`}
          onClick={() => setExpanded((prev) => !prev)}
          title="Buka atau tutup menu cepat overlay"
          aria-label="Toggle panel cepat overlay"
        >
          <img src={appIcon} alt="Khazan Overlay" />
          <span className="overlay-count">{activeCount}</span>
        </button>

        <div
          className="overlay-drag-pill"
          onMouseDown={handleStartDrag}
          title="Tahan & geser posisi overlay"
        >
          <GripHorizontal size={13} strokeWidth={1.5} />
          <span>{isAttached ? "TERHUBUNG" : "SIAGA"}</span>
        </div>
      </div>

      {expanded && (
        <div className="overlay-drawer" data-lenis-prevent>
          <div className="overlay-drawer-head">
            <span>Kontrol Cepat In-Game</span>
            <span className="keycap">F9</span>
          </div>

          {snapshot.modules.map((mod) => (
            <button
              key={mod.id}
              type="button"
              disabled={!isAttached}
              className={`overlay-module-btn ${mod.enabled ? "enabled" : ""}`}
              onClick={() => onToggleModule(mod.id, !mod.enabled)}
            >
              <span
                style={{
                  overflow: "hidden",
                  textOverflow: "ellipsis",
                  whiteSpace: "nowrap",
                }}
              >
                {mod.name}
              </span>
              <span className="keycap">{mod.hotkey}</span>
            </button>
          ))}

          <div className="overlay-drawer-footer">
            <button
              type="button"
              onClick={onDisableAll}
              disabled={!isAttached || activeCount === 0}
            >
              <PowerOff size={12} strokeWidth={1.5} />
              <span>Matikan</span>
            </button>
            <button type="button" onClick={onRestoreLauncher}>
              <Maximize2 size={12} strokeWidth={1.5} />
              <span>Buka Launcher</span>
            </button>
          </div>
        </div>
      )}
    </div>
  );
}

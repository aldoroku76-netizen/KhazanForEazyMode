import { useRef, useState } from "react";
import { getCurrentWindow } from "@tauri-apps/api/window";
import {
  Activity,
  Crosshair,
  FolderCog,
  HeartPulse,
  Layers,
  Minus,
  PackageCheck,
  PictureInPicture2,
  Play,
  Plug,
  ShieldAlert,
  Sparkles,
  Unplug,
  X,
  Zap,
} from "lucide-react";
import bgLauncher from "../assets/bg-launcher.webp";
import appIcon from "../assets/app-icon.webp";
import khazanLogo from "../assets/khazan-logo.webp";
import { useLenisContainer } from "../hooks/useLenisContainer";
import type { TrainerModuleInfo, TrainerSnapshot } from "../types/trainer";
import { ArchitectureAnatomy } from "./ArchitectureAnatomy";

interface LauncherViewProps {
  snapshot: TrainerSnapshot;
  errorBanner: string | null;
  isSuspended: boolean;
  onLaunchGame: () => void;
  onAttachGame: () => void;
  onDetachGame: () => void;
  onToggleModule: (moduleId: string, enabled?: boolean) => void;
  onDisableAll: () => void;
  onUpdateGamePath: (path: string) => void;
  onEnterOverlay: () => void;
}

const MODULE_ICONS: Record<string, typeof HeartPulse> = {
  god_mode: HeartPulse,
  unlimited_stamina: Zap,
  no_item_lost: PackageCheck,
  no_vengeance_lost: Sparkles,
  always_javelin: Crosshair,
};

function isTauriRuntime(): boolean {
  return typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
}

export function LauncherView({
  snapshot,
  errorBanner,
  isSuspended,
  onLaunchGame,
  onAttachGame,
  onDetachGame,
  onToggleModule,
  onDisableAll,
  onUpdateGamePath,
  onEnterOverlay,
}: LauncherViewProps) {
  const [activeTab, setActiveTab] = useState<"modules" | "anatomy">("modules");
  const [showPathEditor, setShowPathEditor] = useState(false);
  const [draftPath, setDraftPath] = useState(snapshot.game_path);

  const scrollWrapperRef = useRef<HTMLDivElement>(null);
  const scrollContentRef = useRef<HTMLDivElement>(null);

  useLenisContainer({
    wrapperRef: scrollWrapperRef,
    contentRef: scrollContentRef,
    suspended: isSuspended,
  });

  const isAttached = snapshot.status === "attached";
  const activeCount = snapshot.modules.filter((m) => m.enabled).length;

  const handleMinimize = () => {
    if (isTauriRuntime()) {
      void getCurrentWindow().minimize();
    }
  };

  const handleClose = () => {
    if (isTauriRuntime()) {
      void getCurrentWindow().close();
    }
  };

  const renderModuleRow = (mod: TrainerModuleInfo) => {
    const Icon = MODULE_ICONS[mod.id] ?? ShieldAlert;
    return (
      <div
        key={mod.id}
        className={`module-row ${mod.enabled ? "is-enabled" : ""}`}
      >
        <div className="module-icon-box" aria-hidden="true">
          <Icon size={16} strokeWidth={1.5} />
        </div>

        <div className="module-text">
          <span className="module-title">{mod.name}</span>
          <span className="module-desc">{mod.description}</span>
          {mod.last_error && <span className="module-error">{mod.last_error}</span>}
        </div>

        <span className="keycap" title={`Hotkey global ${mod.hotkey}`}>
          {mod.hotkey}
        </span>

        <button
          type="button"
          role="switch"
          aria-checked={mod.enabled}
          aria-label={`Toggle ${mod.name}`}
          className={`switch ${mod.enabled ? "checked" : ""}`}
          disabled={!isAttached}
          onClick={() => onToggleModule(mod.id, !mod.enabled)}
        >
          <span className="switch-knob" />
        </button>
      </div>
    );
  };

  return (
    <div className={`launcher-shell ${isSuspended ? "window-suspended" : ""}`}>
      <div className="launcher-backdrop" aria-hidden="true">
        <img src={bgLauncher} alt="" />
        <div className="launcher-backdrop-scrim" />
      </div>

      {/* Custom Frameless Titlebar */}
      <header className="titlebar" data-tauri-drag-region>
        <div className="titlebar-brand" data-tauri-drag-region>
          <img className="titlebar-icon" src={appIcon} alt="KhazanForEazyMode" />
          <span className="titlebar-name">KhazanForEazyMode</span>
          <span className="titlebar-tag">v1.0.0 · Single-Player</span>
        </div>

        <div className="titlebar-actions">
          <button
            type="button"
            className="pill-action-btn"
            onClick={onEnterOverlay}
            title="Ciutkan ke ikon overlay bulat melayang (F9)"
          >
            <PictureInPicture2 size={14} strokeWidth={1.5} />
            <span>Overlay Bulat (F9)</span>
          </button>

          <button
            type="button"
            className="icon-btn"
            onClick={handleMinimize}
            aria-label="Perkecil jendela"
            title="Perkecil"
          >
            <Minus size={15} strokeWidth={1.5} />
          </button>

          <button
            type="button"
            className="icon-btn danger"
            onClick={handleClose}
            aria-label="Tutup aplikasi"
            title="Tutup"
          >
            <X size={15} strokeWidth={1.5} />
          </button>
        </div>
      </header>

      {/* Main 2-Column Workspace */}
      <main className="launcher-grid">
        {/* Left Control Rail */}
        <aside className="control-rail">
          <div style={{ display: "flex", flexDirection: "column", gap: 16 }}>
            <div className="rail-header">
              <img
                className="rail-logo"
                src={khazanLogo}
                alt="The First Berserker: Khazan"
              />
              <p className="rail-subtitle">
                Accessibility trainer ringan untuk mode single-player. Fokus kontrol cepat tanpa Alt-Tab.
              </p>
            </div>

            <div className="status-panel">
              <div className="status-row">
                <span className="status-badge">
                  <span
                    className={`status-dot ${isAttached ? "connected" : "disconnected"}`}
                    aria-hidden="true"
                  />
                  <span>{isAttached ? "Terhubung ke Game" : "Menunggu Game"}</span>
                </span>
                <Activity
                  size={15}
                  strokeWidth={1.5}
                  color={isAttached ? "#22C55E" : "#78736D"}
                />
              </div>

              <div className="status-meta">
                <span>{snapshot.process_name}</span>
                <span>{snapshot.pid ? `PID ${snapshot.pid}` : "Siaga"}</span>
              </div>
            </div>

            <div className="rail-actions">
              <button type="button" className="btn-primary" onClick={onLaunchGame}>
                <Play size={15} strokeWidth={1.75} />
                <span>Buka Game</span>
              </button>

              {isAttached ? (
                <button type="button" className="btn-secondary" onClick={onDetachGame}>
                  <Unplug size={15} strokeWidth={1.5} />
                  <span>Putuskan Koneksi</span>
                </button>
              ) : (
                <button type="button" className="btn-secondary" onClick={onAttachGame}>
                  <Plug size={15} strokeWidth={1.5} />
                  <span>Sambung ke Game</span>
                </button>
              )}

              <button
                type="button"
                className="btn-secondary"
                onClick={() => {
                  setDraftPath(snapshot.game_path);
                  setShowPathEditor((v) => !v);
                }}
              >
                <FolderCog size={15} strokeWidth={1.5} />
                <span>{showPathEditor ? "Tutup Pengaturan Path" : "Atur Lokasi KZ.exe"}</span>
              </button>
            </div>

            {showPathEditor && (
              <div className="path-editor" data-lenis-prevent>
                <label htmlFor="game-exe-path">Lokasi Executable Game (KZ.exe)</label>
                <div className="path-input-row">
                  <input
                    id="game-exe-path"
                    className="path-input"
                    type="text"
                    value={draftPath}
                    onChange={(e) => setDraftPath(e.target.value)}
                  />
                  <button
                    type="button"
                    className="pill-action-btn"
                    onClick={() => {
                      onUpdateGamePath(draftPath);
                      setShowPathEditor(false);
                    }}
                  >
                    Simpan
                  </button>
                </div>
              </div>
            )}
          </div>

          <div className="rail-footer">
            <span>Timotius · BINUS Game App × CyberSec</span>
            <span>{isSuspended ? "Idle Paused" : "Active"}</span>
          </div>
        </aside>

        {/* Right Workspace Panel */}
        <section className="workspace-panel">
          <div className="workspace-header">
            <div className="tab-group" role="tablist" aria-label="Tampilan workspace">
              <button
                type="button"
                role="tab"
                aria-selected={activeTab === "modules"}
                className={`tab-btn ${activeTab === "modules" ? "active" : ""}`}
                onClick={() => setActiveTab("modules")}
              >
                <HeartPulse size={14} strokeWidth={1.5} />
                <span>Daftar Modul</span>
              </button>
              <button
                type="button"
                role="tab"
                aria-selected={activeTab === "anatomy"}
                className={`tab-btn ${activeTab === "anatomy" ? "active" : ""}`}
                onClick={() => setActiveTab("anatomy")}
              >
                <Layers size={14} strokeWidth={1.5} />
                <span>Arsitektur & Hotkey</span>
              </button>
            </div>

            <span className="active-counter">
              {activeCount} / {snapshot.modules.length} aktif
            </span>
          </div>

          <div className="workspace-scroll" ref={scrollWrapperRef}>
            <div ref={scrollContentRef}>
              {activeTab === "modules" ? (
                <div className="module-list">
                  {snapshot.modules.map(renderModuleRow)}
                </div>
              ) : (
                <ArchitectureAnatomy status={snapshot.status} activeCount={activeCount} />
              )}
            </div>
          </div>

          <footer className="workspace-footer">
            <span className={`footer-message ${errorBanner ? "error" : ""}`}>
              {errorBanner ?? snapshot.last_message ?? "Siap digunakan."}
            </span>

            <button
              type="button"
              className="btn-ghost-danger"
              disabled={!isAttached || activeCount === 0}
              onClick={onDisableAll}
            >
              Matikan Semua
            </button>
          </footer>
        </section>
      </main>
    </div>
  );
}

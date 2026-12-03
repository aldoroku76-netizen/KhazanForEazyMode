import { useCallback, useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import type { TrainerSnapshot } from "../types/trainer";

const FALLBACK_SNAPSHOT: TrainerSnapshot = {
  status: "disconnected",
  process_name: "BBQ-Win64-Shipping.exe",
  pid: null,
  game_path: "E:\\Games\\The First Berserker Khazan\\KZ.exe",
  window_suspended: false,
  overlay_active: false,
  last_message: "Mode pratinjau browser aktif. Jalankan via Tauri untuk akses memori Windows.",
  modules: [
    {
      id: "god_mode",
      name: "HP Penuh Otomatis",
      description: "Menjaga darah tetap penuh setiap saat saat bertarung.",
      hotkey: "F1",
      kind: "stat_loop",
      enabled: false,
      patch_ready: false,
      last_error: null,
    },
    {
      id: "unlimited_stamina",
      name: "Stamina Tanpa Batas",
      description: "Mengisi ulang stamina terus-menerus untuk serang dan menghindar.",
      hotkey: "F2",
      kind: "stat_loop",
      enabled: false,
      patch_ready: false,
      last_error: null,
    },
    {
      id: "no_item_lost",
      name: "Item Tidak Berkurang",
      description: "Menghentikan pengurangan consumable saat dipakai di arena.",
      hotkey: "F3",
      kind: "aob_patch",
      enabled: false,
      patch_ready: false,
      last_error: null,
    },
    {
      id: "no_vengeance_lost",
      name: "Vengeance Point Utuh",
      description: "Menahan Vengeance Point agar tidak berkurang saat digunakan.",
      hotkey: "F4",
      kind: "aob_patch",
      enabled: false,
      patch_ready: false,
      last_error: null,
    },
    {
      id: "always_javelin",
      name: "Javelin & Spirit Bebas Pakai",
      description: "Melewati batas konsumsi Spirit agar Javelin selalu siap lempar.",
      hotkey: "F5",
      kind: "aob_patch",
      enabled: false,
      patch_ready: false,
      last_error: null,
    },
  ],
};

function isTauriRuntime(): boolean {
  return typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
}

export function useTrainer() {
  const [snapshot, setSnapshot] = useState<TrainerSnapshot>(FALLBACK_SNAPSHOT);
  const [errorBanner, setErrorBanner] = useState<string | null>(null);
  const [isSuspended, setIsSuspended] = useState(false);

  useEffect(() => {
    const syncSuspend = (nextSuspended: boolean) => {
      setIsSuspended(nextSuspended);
      document.documentElement.classList.toggle("window-suspended", nextSuspended);
      if (isTauriRuntime()) {
        void invoke<TrainerSnapshot>("set_window_suspended", { suspended: nextSuspended }).catch(
          () => {}
        );
      }
    };

    const handleBlur = () => syncSuspend(true);
    const handleFocus = () => syncSuspend(false);
    const handleVisibility = () => syncSuspend(document.hidden);

    window.addEventListener("blur", handleBlur);
    window.addEventListener("focus", handleFocus);
    document.addEventListener("visibilitychange", handleVisibility);

    return () => {
      window.removeEventListener("blur", handleBlur);
      window.removeEventListener("focus", handleFocus);
      document.removeEventListener("visibilitychange", handleVisibility);
    };
  }, []);

  useEffect(() => {
    if (!isTauriRuntime()) {
      return;
    }

    let unlisten: (() => void) | undefined;

    void invoke<TrainerSnapshot>("get_trainer_state")
      .then((snap) => setSnapshot(snap))
      .catch(() => {});

    void listen<TrainerSnapshot>("trainer-state-changed", (event) => {
      setSnapshot(event.payload);
    }).then((fn) => {
      unlisten = fn;
    });

    return () => {
      if (unlisten) {
        unlisten();
      }
    };
  }, []);

  const attachGame = useCallback(async () => {
    setErrorBanner(null);
    if (!isTauriRuntime()) {
      setErrorBanner("Koneksi memori hanya tersedia pada aplikasi desktop Tauri.");
      return;
    }
    try {
      const next = await invoke<TrainerSnapshot>("attach_game");
      setSnapshot(next);
    } catch (err) {
      setErrorBanner(String(err));
    }
  }, []);

  const detachGame = useCallback(async () => {
    setErrorBanner(null);
    if (!isTauriRuntime()) {
      return;
    }
    const next = await invoke<TrainerSnapshot>("detach_game");
    setSnapshot(next);
  }, []);

  const launchGame = useCallback(async () => {
    setErrorBanner(null);
    if (!isTauriRuntime()) {
      setErrorBanner("Peluncuran executable hanya tersedia pada aplikasi desktop Tauri.");
      return;
    }
    try {
      const next = await invoke<TrainerSnapshot>("launch_game");
      setSnapshot(next);
    } catch (err) {
      setErrorBanner(String(err));
    }
  }, []);

  const toggleModule = useCallback(async (moduleId: string, enabled?: boolean) => {
    setErrorBanner(null);
    if (!isTauriRuntime()) {
      setSnapshot((prev) => ({
        ...prev,
        modules: prev.modules.map((m) =>
          m.id === moduleId ? { ...m, enabled: enabled ?? !m.enabled } : m
        ),
      }));
      return;
    }
    try {
      const next = await invoke<TrainerSnapshot>("toggle_module", {
        moduleId,
        enabled: enabled ?? null,
      });
      setSnapshot(next);
    } catch (err) {
      setErrorBanner(String(err));
    }
  }, []);

  const disableAllModules = useCallback(async () => {
    setErrorBanner(null);
    if (!isTauriRuntime()) {
      setSnapshot((prev) => ({
        ...prev,
        modules: prev.modules.map((m) => ({ ...m, enabled: false })),
      }));
      return;
    }
    const next = await invoke<TrainerSnapshot>("disable_all_modules");
    setSnapshot(next);
  }, []);

  const updateGamePath = useCallback(async (path: string) => {
    setErrorBanner(null);
    if (!isTauriRuntime()) {
      setSnapshot((prev) => ({ ...prev, game_path: path }));
      return;
    }
    const next = await invoke<TrainerSnapshot>("set_game_path", { path });
    setSnapshot(next);
  }, []);

  const setOverlayMode = useCallback(async (active: boolean) => {
    setErrorBanner(null);
    if (!isTauriRuntime()) {
      setSnapshot((prev) => ({ ...prev, overlay_active: active }));
      return;
    }
    const next = await invoke<TrainerSnapshot>("set_overlay_mode", { active });
    setSnapshot(next);
  }, []);

  return {
    snapshot,
    errorBanner,
    isSuspended,
    attachGame,
    detachGame,
    launchGame,
    toggleModule,
    disableAllModules,
    updateGamePath,
    setOverlayMode,
  };
}

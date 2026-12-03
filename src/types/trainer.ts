export type ConnectionStatus = "disconnected" | "attached";
export type ModuleKind = "stat_loop" | "aob_patch";

export interface TrainerModuleInfo {
  id: string;
  name: string;
  description: string;
  hotkey: string;
  kind: ModuleKind;
  enabled: boolean;
  patch_ready: boolean;
  last_error: string | null;
}

export interface TrainerSnapshot {
  status: ConnectionStatus;
  process_name: string;
  pid: number | null;
  game_path: string;
  window_suspended: boolean;
  overlay_active: boolean;
  modules: TrainerModuleInfo[];
  last_message: string | null;
}

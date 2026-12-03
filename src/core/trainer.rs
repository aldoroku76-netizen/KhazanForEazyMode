use std::collections::HashMap;
use std::path::Path;
use std::process::Command;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use crate::core::memory::{
    find_process_pid, GameProcess, AOB_ALWAYS_JAVELIN, AOB_NO_ITEM_LOST, AOB_NO_VENGEANCE_LOST,
    DEFAULT_LAUNCHER_PATH, GAME_EXE_NAME, OFFSET_CUR_HP, OFFSET_CUR_STAMINA, OFFSET_MAX_HP,
    OFFSET_MAX_STAMINA, PATCH_NOP_2,
};
use crate::core::models::{ConnectionStatus, ModuleKind, TrainerModuleInfo, TrainerSnapshot};

struct ModuleSpec {
    id: &'static str,
    name: &'static str,
    description: &'static str,
    hotkey: &'static str,
    kind: ModuleKind,
    aob: Option<&'static str>,
    patch: &'static [u8],
}

const MODULE_SPECS: &[ModuleSpec] = &[
    ModuleSpec {
        id: "god_mode",
        name: "HP Penuh Otomatis",
        description: "Menjaga darah tetap penuh setiap saat selama bertarung.",
        hotkey: "F1",
        kind: ModuleKind::StatLoop,
        aob: None,
        patch: &[],
    },
    ModuleSpec {
        id: "unlimited_stamina",
        name: "Stamina Tanpa Batas",
        description: "Mengisi ulang stamina terus-menerus untuk serang dan menghindar.",
        hotkey: "F2",
        kind: ModuleKind::StatLoop,
        aob: None,
        patch: &[],
    },
    ModuleSpec {
        id: "no_item_lost",
        name: "Item Tidak Berkurang",
        description: "Menahan stok item consumable agar tidak habis saat dipakai.",
        hotkey: "F3",
        kind: ModuleKind::AobPatch,
        aob: Some(AOB_NO_ITEM_LOST),
        patch: PATCH_NOP_2,
    },
    ModuleSpec {
        id: "no_vengeance_lost",
        name: "Vengeance Point Utuh",
        description: "Menjaga Vengeance Point agar tetap utuh saat digunakan.",
        hotkey: "F4",
        kind: ModuleKind::AobPatch,
        aob: Some(AOB_NO_VENGEANCE_LOST),
        patch: PATCH_NOP_2,
    },
    ModuleSpec {
        id: "always_javelin",
        name: "Javelin & Spirit Bebas Pakai",
        description: "Melewati batas konsumsi Spirit agar Javelin selalu siap lempar.",
        hotkey: "F5",
        kind: ModuleKind::AobPatch,
        aob: Some(AOB_ALWAYS_JAVELIN),
        patch: PATCH_NOP_2,
    },
];

struct PatchRecord {
    address: usize,
    original_bytes: Vec<u8>,
}

struct ModuleRuntime {
    enabled: bool,
    patch_ready: bool,
    last_error: Option<String>,
}

struct InnerState {
    process: Option<GameProcess>,
    game_path: String,
    window_suspended: bool,
    overlay_active: bool,
    cached_plstats: Option<usize>,
    modules: HashMap<String, ModuleRuntime>,
    original_patches: HashMap<String, PatchRecord>,
    last_message: Option<String>,
}

impl InnerState {
    fn new() -> Self {
        let mut modules = HashMap::new();
        for spec in MODULE_SPECS {
            modules.insert(
                spec.id.to_string(),
                ModuleRuntime {
                    enabled: false,
                    patch_ready: false,
                    last_error: None,
                },
            );
        }

        Self {
            process: None,
            game_path: DEFAULT_LAUNCHER_PATH.to_string(),
            window_suspended: false,
            overlay_active: false,
            cached_plstats: None,
            modules,
            original_patches: HashMap::new(),
            last_message: Some("Siaga menunggu proses game BBQ-Win64-Shipping.exe.".to_string()),
        }
    }

    fn snapshot(&self) -> TrainerSnapshot {
        let (status, pid) = match &self.process {
            Some(proc) => (ConnectionStatus::Attached, Some(proc.pid)),
            None => (ConnectionStatus::Disconnected, None),
        };

        let modules = MODULE_SPECS
            .iter()
            .map(|spec| {
                let rt = self.modules.get(spec.id);
                TrainerModuleInfo {
                    id: spec.id.to_string(),
                    name: spec.name.to_string(),
                    description: spec.description.to_string(),
                    hotkey: spec.hotkey.to_string(),
                    kind: spec.kind,
                    enabled: rt.map(|r| r.enabled).unwrap_or(false),
                    patch_ready: rt.map(|r| r.patch_ready).unwrap_or(false),
                    last_error: rt.and_then(|r| r.last_error.clone()),
                }
            })
            .collect();

        TrainerSnapshot {
            status,
            process_name: GAME_EXE_NAME.to_string(),
            pid,
            game_path: self.game_path.clone(),
            window_suspended: self.window_suspended,
            overlay_active: self.overlay_active,
            modules,
            last_message: self.last_message.clone(),
        }
    }
}

#[derive(Clone)]
pub struct TrainerEngine {
    inner: Arc<Mutex<InnerState>>,
}

impl TrainerEngine {
    pub fn new() -> Self {
        Self {
            inner: Arc::new(Mutex::new(InnerState::new())),
        }
    }

    pub fn snapshot(&self) -> TrainerSnapshot {
        self.inner.lock().unwrap().snapshot()
    }

    pub fn set_window_suspended(&self, suspended: bool) {
        let mut guard = self.inner.lock().unwrap();
        guard.window_suspended = suspended;
    }

    pub fn set_overlay_active(&self, active: bool) {
        let mut guard = self.inner.lock().unwrap();
        guard.overlay_active = active;
    }

    pub fn toggle_overlay(&self) -> bool {
        let mut guard = self.inner.lock().unwrap();
        guard.overlay_active = !guard.overlay_active;
        guard.overlay_active
    }

    pub fn set_game_path(&self, path: String) {
        let mut guard = self.inner.lock().unwrap();
        let trimmed = path.trim().to_string();
        if !trimmed.is_empty() {
            guard.game_path = trimmed;
            guard.last_message = Some("Lokasi executable KZ.exe diperbarui.".to_string());
        }
    }

    pub fn launch_game(&self) -> Result<(), String> {
        let game_path = {
            let guard = self.inner.lock().unwrap();
            guard.game_path.clone()
        };

        if !Path::new(&game_path).exists() {
            let err = format!("Executable game tidak ditemukan di: {game_path}");
            let mut guard = self.inner.lock().unwrap();
            guard.last_message = Some(err.clone());
            return Err(err);
        }

        Command::new(&game_path)
            .spawn()
            .map_err(|e| format!("Gagal menjalankan game: {e}"))?;

        let mut guard = self.inner.lock().unwrap();
        guard.last_message =
            Some("Game diluncurkan. Koneksi otomatis aktif saat proses game siap.".to_string());
        Ok(())
    }

    pub fn attach(&self) -> Result<(), String> {
        let proc = GameProcess::attach(GAME_EXE_NAME).map_err(|err| {
            let mut guard = self.inner.lock().unwrap();
            guard.last_message = Some(err.clone());
            err
        })?;
        let pid = proc.pid;

        let mut guard = self.inner.lock().unwrap();
        guard.process = Some(proc);
        guard.cached_plstats = None;
        guard.original_patches.clear();
        for rt in guard.modules.values_mut() {
            rt.patch_ready = true;
            rt.last_error = None;
        }
        guard.last_message = Some(format!("Terhubung ke {GAME_EXE_NAME} (PID {pid})."));
        Ok(())
    }

    pub fn detach(&self) {
        let mut guard = self.inner.lock().unwrap();
        Self::restore_all_patches_locked(&mut guard);
        guard.process = None;
        guard.cached_plstats = None;
        for rt in guard.modules.values_mut() {
            rt.enabled = false;
            rt.patch_ready = false;
            rt.last_error = None;
        }
        guard.last_message = Some("Koneksi diputus dan patch memori dikembalikan.".to_string());
    }

    pub fn disable_all(&self) {
        let mut guard = self.inner.lock().unwrap();
        Self::restore_all_patches_locked(&mut guard);
        for rt in guard.modules.values_mut() {
            rt.enabled = false;
            rt.last_error = None;
        }
        guard.last_message = Some("Semua modul trainer dinonaktifkan.".to_string());
    }

    pub fn toggle_module(&self, module_id: &str, requested: Option<bool>) -> Result<(), String> {
        let spec = MODULE_SPECS
            .iter()
            .find(|s| s.id == module_id)
            .ok_or_else(|| format!("Modul '{module_id}' tidak dikenal."))?;

        let mut guard = self.inner.lock().unwrap();
        let is_alive = match guard.process.as_ref() {
            Some(proc) => proc.is_alive(),
            None => {
                let msg = "Game belum terhubung. Jalankan game atau klik 'Sambung ke Game'.".to_string();
                guard.last_message = Some(msg.clone());
                return Err(msg);
            }
        };

        if !is_alive {
            Self::reset_disconnected_locked(&mut guard, "Proses game telah ditutup.");
            return Err("Proses game tidak lagi aktif.".to_string());
        }

        let current_enabled = guard
            .modules
            .get(module_id)
            .map(|m| m.enabled)
            .unwrap_or(false);
        let next_enabled = requested.unwrap_or(!current_enabled);

        let InnerState {
            process,
            modules,
            original_patches,
            last_message,
            ..
        } = &mut *guard;

        let proc = process
            .as_ref()
            .ok_or_else(|| "Proses game tidak tersedia.".to_string())?;

        match spec.kind {
            ModuleKind::StatLoop => {
                if let Some(rt) = modules.get_mut(module_id) {
                    rt.enabled = next_enabled;
                    rt.last_error = None;
                }
                *last_message = Some(format!(
                    "{} {}.",
                    spec.name,
                    if next_enabled { "diaktifkan" } else { "dimatikan" }
                ));
            }
            ModuleKind::AobPatch => {
                if next_enabled {
                    let existing_addr = original_patches.get(module_id).map(|p| p.address);
                    let target_addr = match existing_addr {
                        Some(addr) => addr,
                        None => {
                            let aob = spec.aob.unwrap_or_default();
                            match proc.scan_aob(aob) {
                                Ok(Some(addr)) => {
                                    let orig = proc.read_bytes(addr, spec.patch.len())?;
                                    original_patches.insert(
                                        module_id.to_string(),
                                        PatchRecord {
                                            address: addr,
                                            original_bytes: orig,
                                        },
                                    );
                                    addr
                                }
                                Ok(None) => {
                                    let msg = "Signature AOB tidak ditemukan (patch game mungkin berubah).".to_string();
                                    if let Some(rt) = modules.get_mut(module_id) {
                                        rt.enabled = false;
                                        rt.patch_ready = false;
                                        rt.last_error = Some(msg.clone());
                                    }
                                    *last_message = Some(msg.clone());
                                    return Err(msg);
                                }
                                Err(err) => {
                                    if let Some(rt) = modules.get_mut(module_id) {
                                        rt.enabled = false;
                                        rt.last_error = Some(err.clone());
                                    }
                                    *last_message = Some(err.clone());
                                    return Err(err);
                                }
                            }
                        }
                    };

                    proc.write_protected_bytes(target_addr, spec.patch)?;
                    if let Some(rt) = modules.get_mut(module_id) {
                        rt.enabled = true;
                        rt.patch_ready = true;
                        rt.last_error = None;
                    }
                    *last_message = Some(format!("{} diaktifkan.", spec.name));
                } else {
                    if let Some(rec) = original_patches.get(module_id) {
                        let _ = proc.write_protected_bytes(rec.address, &rec.original_bytes);
                    }
                    if let Some(rt) = modules.get_mut(module_id) {
                        rt.enabled = false;
                        rt.last_error = None;
                    }
                    *last_message = Some(format!("{} dimatikan.", spec.name));
                }
            }
        }

        Ok(())
    }

    pub fn start_background_workers<F>(&self, on_state_changed: F)
    where
        F: Fn() + Send + Sync + 'static,
    {
        let notifier = Arc::new(on_state_changed);

        // Adaptive process watcher thread (1.8s active/waiting, 4.0s suspended)
        let watcher_engine = self.clone();
        let watcher_notify = Arc::clone(&notifier);
        thread::spawn(move || loop {
            let (has_proc, suspended) = {
                let guard = watcher_engine.inner.lock().unwrap();
                (guard.process.is_some(), guard.window_suspended)
            };

            let mut changed = false;

            if has_proc {
                let mut guard = watcher_engine.inner.lock().unwrap();
                let alive = guard.process.as_ref().map(|p| p.is_alive()).unwrap_or(false);
                if !alive {
                    Self::reset_disconnected_locked(
                        &mut guard,
                        "Game ditutup. Trainer kembali ke mode siaga.",
                    );
                    changed = true;
                }
            } else if find_process_pid(GAME_EXE_NAME).is_some() {
                if watcher_engine.attach().is_ok() {
                    changed = true;
                }
            }

            if changed {
                watcher_notify();
            }

            let sleep_ms = if suspended { 4000 } else { 1800 };
            thread::sleep(Duration::from_millis(sleep_ms));
        });

        // Stat-loop refill thread (sleeps 250ms when idle, 60ms while refilling HP/Stamina)
        let loop_engine = self.clone();
        thread::spawn(move || loop {
            let sleep_ms = {
                let mut guard = loop_engine.inner.lock().unwrap();
                let god_on = guard
                    .modules
                    .get("god_mode")
                    .map(|m| m.enabled)
                    .unwrap_or(false);
                let stam_on = guard
                    .modules
                    .get("unlimited_stamina")
                    .map(|m| m.enabled)
                    .unwrap_or(false);

                if guard.process.is_none() || (!god_on && !stam_on) {
                    250
                } else {
                    let cached = guard.cached_plstats;
                    let resolved = if let Some(proc) = guard.process.as_ref() {
                        match cached {
                            Some(addr) => Some(addr),
                            None => proc.resolve_plstats_address().ok().flatten(),
                        }
                    } else {
                        None
                    };

                    if let Some(plstats) = resolved {
                        guard.cached_plstats = Some(plstats);
                        let mut read_failed = false;

                        if let Some(proc) = guard.process.as_ref() {
                            if god_on {
                                match proc.read_i32(plstats + OFFSET_MAX_HP) {
                                    Ok(max_hp) if max_hp > 0 => {
                                        let _ = proc.write_i32(plstats + OFFSET_CUR_HP, max_hp);
                                    }
                                    Ok(_) => {}
                                    Err(_) => read_failed = true,
                                }
                            }
                            if stam_on {
                                match proc.read_i32(plstats + OFFSET_MAX_STAMINA) {
                                    Ok(max_stam) if max_stam > 0 => {
                                        let _ = proc
                                            .write_i32(plstats + OFFSET_CUR_STAMINA, max_stam);
                                    }
                                    Ok(_) => {}
                                    Err(_) => read_failed = true,
                                }
                            }
                        }

                        if read_failed {
                            guard.cached_plstats = None;
                        }
                    }

                    60
                }
            };

            thread::sleep(Duration::from_millis(sleep_ms));
        });
    }

    fn restore_all_patches_locked(guard: &mut InnerState) {
        if let Some(proc) = guard.process.as_ref() {
            if proc.is_alive() {
                for rec in guard.original_patches.values() {
                    let _ = proc.write_protected_bytes(rec.address, &rec.original_bytes);
                }
            }
        }
        guard.original_patches.clear();
    }

    fn reset_disconnected_locked(guard: &mut InnerState, reason: &str) {
        guard.process = None;
        guard.cached_plstats = None;
        guard.original_patches.clear();
        for rt in guard.modules.values_mut() {
            rt.enabled = false;
            rt.patch_ready = false;
            rt.last_error = None;
        }
        guard.last_message = Some(reason.to_string());
    }
}

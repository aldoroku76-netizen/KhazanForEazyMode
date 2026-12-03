use tauri::{AppHandle, Emitter, Manager, State};

use crate::core::models::TrainerSnapshot;
use crate::core::trainer::TrainerEngine;

pub fn emit_state(app: &AppHandle, snapshot: &TrainerSnapshot) {
    let _ = app.emit("trainer-state-changed", snapshot);
}

pub fn switch_window_mode(app: &AppHandle, engine: &TrainerEngine, to_overlay: bool) -> TrainerSnapshot {
    let snap = engine.set_overlay_active(to_overlay);

    if let (Some(main_win), Some(overlay_win)) =
        (app.get_webview_window("main"), app.get_webview_window("overlay"))
    {
        if to_overlay {
            let _ = main_win.hide();
            let _ = overlay_win.show();
            let _ = overlay_win.set_focus();
        } else {
            let _ = overlay_win.hide();
            let _ = main_win.show();
            let _ = main_win.unminimize();
            let _ = main_win.set_focus();
        }
    }

    emit_state(app, &snap);
    snap
}

#[tauri::command]
pub fn get_trainer_state(engine: State<'_, TrainerEngine>) -> TrainerSnapshot {
    engine.snapshot()
}

#[tauri::command]
pub fn attach_game(app: AppHandle, engine: State<'_, TrainerEngine>) -> Result<TrainerSnapshot, String> {
    let snap = engine.attach()?;
    emit_state(&app, &snap);
    Ok(snap)
}

#[tauri::command]
pub fn detach_game(app: AppHandle, engine: State<'_, TrainerEngine>) -> TrainerSnapshot {
    let snap = engine.detach();
    emit_state(&app, &snap);
    snap
}

#[tauri::command]
pub fn toggle_module(
    app: AppHandle,
    engine: State<'_, TrainerEngine>,
    module_id: String,
    enabled: Option<bool>,
) -> Result<TrainerSnapshot, String> {
    let snap = engine.toggle_module(&module_id, enabled)?;
    emit_state(&app, &snap);
    Ok(snap)
}

#[tauri::command]
pub fn disable_all_modules(app: AppHandle, engine: State<'_, TrainerEngine>) -> TrainerSnapshot {
    let snap = engine.disable_all();
    emit_state(&app, &snap);
    snap
}

#[tauri::command]
pub fn launch_game(app: AppHandle, engine: State<'_, TrainerEngine>) -> Result<TrainerSnapshot, String> {
    let snap = engine.launch_game()?;
    emit_state(&app, &snap);
    Ok(snap)
}

#[tauri::command]
pub fn set_game_path(
    app: AppHandle,
    engine: State<'_, TrainerEngine>,
    path: String,
) -> TrainerSnapshot {
    let snap = engine.set_game_path(path);
    emit_state(&app, &snap);
    snap
}

#[tauri::command]
pub fn set_window_suspended(
    app: AppHandle,
    engine: State<'_, TrainerEngine>,
    suspended: bool,
) -> TrainerSnapshot {
    let snap = engine.set_window_suspended(suspended);
    emit_state(&app, &snap);
    snap
}

#[tauri::command]
pub fn set_overlay_mode(
    app: AppHandle,
    engine: State<'_, TrainerEngine>,
    active: bool,
) -> TrainerSnapshot {
    switch_window_mode(&app, &engine, active)
}

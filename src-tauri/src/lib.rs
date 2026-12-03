mod commands;
mod core;

use tauri::{Manager, WindowEvent};
use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, Modifiers, Shortcut, ShortcutState};

use crate::commands::{
    attach_game, detach_game, disable_all_modules, emit_state, get_trainer_state, launch_game,
    set_game_path, set_overlay_mode, set_window_suspended, switch_window_mode, toggle_module,
};
use crate::core::trainer::TrainerEngine;

fn register_hotkeys(app: &tauri::App, engine: TrainerEngine) {
    let f1 = Shortcut::new(None::<Modifiers>, Code::F1);
    let f2 = Shortcut::new(None::<Modifiers>, Code::F2);
    let f3 = Shortcut::new(None::<Modifiers>, Code::F3);
    let f4 = Shortcut::new(None::<Modifiers>, Code::F4);
    let f5 = Shortcut::new(None::<Modifiers>, Code::F5);
    let f9 = Shortcut::new(None::<Modifiers>, Code::F9);

    let handle_for_shortcuts = app.handle().clone();
    let _ = app.handle().plugin(
        tauri_plugin_global_shortcut::Builder::new()
            .with_handler(move |_app, shortcut, event| {
                if event.state() != ShortcutState::Pressed {
                    return;
                }

                let module_id = if shortcut == &f1 {
                    Some("god_mode")
                } else if shortcut == &f2 {
                    Some("unlimited_stamina")
                } else if shortcut == &f3 {
                    Some("no_item_lost")
                } else if shortcut == &f4 {
                    Some("no_vengeance_lost")
                } else if shortcut == &f5 {
                    Some("always_javelin")
                } else {
                    None
                };

                if let Some(id) = module_id {
                    if let Ok(snap) = engine.toggle_module(id, None) {
                        emit_state(&handle_for_shortcuts, &snap);
                    }
                    return;
                }

                if shortcut == &f9 {
                    let currently_overlay = engine.snapshot().overlay_active;
                    switch_window_mode(&handle_for_shortcuts, &engine, !currently_overlay);
                }
            })
            .build(),
    );

    let shortcuts = [f1, f2, f3, f4, f5, f9];
    for sc in shortcuts {
        let _ = app.global_shortcut().register(sc);
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let engine = TrainerEngine::new();
    let worker_engine = engine.clone();
    let shortcut_engine = engine.clone();
    let close_engine = engine.clone();

    tauri::Builder::default()
        .manage(engine)
        .setup(move |app| {
            let app_handle = app.handle().clone();
            worker_engine.start_background_workers(move |snapshot| {
                emit_state(&app_handle, &snapshot);
            });

            register_hotkeys(app, shortcut_engine);
            Ok(())
        })
        .on_window_event(move |window, event| {
            if window.label() == "main" {
                if let WindowEvent::CloseRequested { .. } = event {
                    close_engine.detach();
                    if let Some(overlay) = window.app_handle().get_webview_window("overlay") {
                        let _ = overlay.close();
                    }
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            get_trainer_state,
            attach_game,
            detach_game,
            toggle_module,
            disable_all_modules,
            launch_game,
            set_game_path,
            set_window_suspended,
            set_overlay_mode,
        ])
        .run(tauri::generate_context!())
        .expect("error while running KhazanForEazyMode");
}

use std::mem::zeroed;
use std::thread;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    RegisterHotKey, UnregisterHotKey, MOD_NOREPEAT, VK_F1, VK_F2, VK_F3, VK_F4, VK_F5, VK_F9,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{GetMessageW, MSG, WM_HOTKEY};

use crate::core::trainer::TrainerEngine;

const HK_F1: i32 = 1;
const HK_F2: i32 = 2;
const HK_F3: i32 = 3;
const HK_F4: i32 = 4;
const HK_F5: i32 = 5;
const HK_F9: i32 = 9;

/// Spawns a zero-polling Win32 message-loop thread for global hotkeys (F1-F5, F9).
pub fn spawn_global_hotkey_listener<F>(engine: TrainerEngine, on_trigger: F)
where
    F: Fn() + Send + Sync + 'static,
{
    thread::spawn(move || unsafe {
        let bindings = [
            (HK_F1, VK_F1 as u32),
            (HK_F2, VK_F2 as u32),
            (HK_F3, VK_F3 as u32),
            (HK_F4, VK_F4 as u32),
            (HK_F5, VK_F5 as u32),
            (HK_F9, VK_F9 as u32),
        ];

        for (id, vk) in bindings {
            let _ = RegisterHotKey(std::ptr::null_mut(), id, MOD_NOREPEAT, vk);
        }

        let mut msg: MSG = zeroed();
        while GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0 {
            if msg.message == WM_HOTKEY {
                let id = msg.wParam as i32;
                let module_id = match id {
                    HK_F1 => Some("god_mode"),
                    HK_F2 => Some("unlimited_stamina"),
                    HK_F3 => Some("no_item_lost"),
                    HK_F4 => Some("no_vengeance_lost"),
                    HK_F5 => Some("always_javelin"),
                    _ => None,
                };

                if let Some(mid) = module_id {
                    let _ = engine.toggle_module(mid, None);
                    on_trigger();
                } else if id == HK_F9 {
                    engine.toggle_overlay();
                    on_trigger();
                }
            }
        }

        for (id, _) in bindings {
            let _ = UnregisterHotKey(std::ptr::null_mut(), id);
        }
    });
}

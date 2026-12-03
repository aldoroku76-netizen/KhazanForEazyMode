#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod core;
mod ui;

use eframe::egui;

use crate::core::elevation;
use crate::core::hotkeys::spawn_global_hotkey_listener;
use crate::core::trainer::TrainerEngine;
use crate::ui::launcher::{render_launcher, LauncherUiState};
use crate::ui::overlay::{overlay_viewport_size, render_overlay, OverlayUiState};
use crate::ui::theme::configure_style;

const BG_BYTES: &[u8] = include_bytes!("../assets/bg-launcher.webp");
const ICON_BYTES: &[u8] = include_bytes!("../assets/app-icon.webp");
const LOGO_BYTES: &[u8] = include_bytes!("../assets/khazan-logo.webp");

const LAUNCHER_SIZE: egui::Vec2 = egui::Vec2::new(940.0, 580.0);

fn decode_rgba(bytes: &[u8]) -> (Vec<u8>, u32, u32) {
    let img = image::load_from_memory(bytes)
        .expect("embedded asset must decode")
        .to_rgba8();
    let (w, h) = img.dimensions();
    (img.into_raw(), w, h)
}

fn load_texture(ctx: &egui::Context, name: &str, bytes: &[u8]) -> egui::TextureHandle {
    let (rgba, w, h) = decode_rgba(bytes);
    let color_image = egui::ColorImage::from_rgba_unmultiplied([w as usize, h as usize], &rgba);
    ctx.load_texture(name, color_image, egui::TextureOptions::LINEAR)
}

struct KhazanNativeApp {
    engine: TrainerEngine,
    is_admin: bool,
    launcher_state: LauncherUiState,
    overlay_state: OverlayUiState,
    bg_tex: egui::TextureHandle,
    icon_tex: egui::TextureHandle,
    logo_tex: egui::TextureHandle,
    was_suspended: bool,
    last_overlay_mode: bool,
}

impl KhazanNativeApp {
    fn sync_window_mode(&mut self, ctx: &egui::Context, to_overlay: bool) {
        if to_overlay == self.last_overlay_mode {
            return;
        }
        self.last_overlay_mode = to_overlay;
        if to_overlay {
            let size = overlay_viewport_size(self.overlay_state.expanded);
            ctx.send_viewport_cmd(egui::ViewportCommand::Resizable(false));
            ctx.send_viewport_cmd(egui::ViewportCommand::WindowLevel(
                egui::WindowLevel::AlwaysOnTop,
            ));
            ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(size));
        } else {
            ctx.send_viewport_cmd(egui::ViewportCommand::WindowLevel(
                egui::WindowLevel::Normal,
            ));
            ctx.send_viewport_cmd(egui::ViewportCommand::Resizable(true));
            ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(LAUNCHER_SIZE));
        }
    }
}

impl eframe::App for KhazanNativeApp {
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        [0.0, 0.0, 0.0, 0.0]
    }

    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if ctx.input(|i| i.viewport().close_requested()) {
            self.engine.detach();
            return;
        }

        let snap = self.engine.snapshot();
        if snap.overlay_active != self.last_overlay_mode {
            self.sync_window_mode(ctx, snap.overlay_active);
        }

        // Pause motion & slow down background polling when launcher is unfocused or minimized
        let (focused, minimized) = ctx.input(|i| {
            (
                i.viewport().focused.unwrap_or(true),
                i.viewport().minimized.unwrap_or(false),
            )
        });
        let is_suspended = !snap.overlay_active && (!focused || minimized);
        if is_suspended != self.was_suspended {
            self.was_suspended = is_suspended;
            self.engine.set_window_suspended(is_suspended);
        }

        let mut enter_overlay = false;
        let mut restore_launcher = false;
        let mut resize_overlay = false;

        if snap.overlay_active {
            render_overlay(
                ctx,
                &self.engine,
                &snap,
                &mut self.overlay_state,
                &self.icon_tex,
                &mut restore_launcher,
                &mut resize_overlay,
            );
        } else {
            render_launcher(
                ctx,
                &self.engine,
                &snap,
                &mut self.launcher_state,
                self.is_admin,
                &self.bg_tex,
                &self.icon_tex,
                &self.logo_tex,
                !is_suspended,
                &mut enter_overlay,
            );
        }

        if enter_overlay {
            self.engine.set_overlay_active(true);
            self.sync_window_mode(ctx, true);
        } else if restore_launcher {
            self.engine.set_overlay_active(false);
            self.sync_window_mode(ctx, false);
        } else if resize_overlay {
            let size = overlay_viewport_size(self.overlay_state.expanded);
            ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(size));
        }
    }
}

fn main() -> eframe::Result<()> {
    let (icon_rgba, icon_w, icon_h) = decode_rgba(ICON_BYTES);
    let viewport = egui::ViewportBuilder::default()
        .with_title("KhazanForEazyMode")
        .with_inner_size(LAUNCHER_SIZE)
        .with_min_inner_size([840.0, 520.0])
        .with_decorations(false)
        .with_transparent(true)
        .with_resizable(true)
        .with_icon(egui::IconData {
            rgba: icon_rgba,
            width: icon_w,
            height: icon_h,
        });

    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    eframe::run_native(
        "KhazanForEazyMode",
        options,
        Box::new(|cc| {
            configure_style(&cc.egui_ctx);

            let bg_tex = load_texture(&cc.egui_ctx, "bg-launcher", BG_BYTES);
            let icon_tex = load_texture(&cc.egui_ctx, "app-icon", ICON_BYTES);
            let logo_tex = load_texture(&cc.egui_ctx, "khazan-logo", LOGO_BYTES);

            let engine = TrainerEngine::new();

            let wake_ctx = cc.egui_ctx.clone();
            engine.start_background_workers(move || {
                wake_ctx.request_repaint();
            });

            let hk_ctx = cc.egui_ctx.clone();
            spawn_global_hotkey_listener(engine.clone(), move || {
                hk_ctx.request_repaint();
            });

            let initial_path = engine.snapshot().game_path;
            Ok(Box::new(KhazanNativeApp {
                engine,
                is_admin: elevation::is_elevated(),
                launcher_state: LauncherUiState::new(initial_path),
                overlay_state: OverlayUiState::default(),
                bg_tex,
                icon_tex,
                logo_tex,
                was_suspended: false,
                last_overlay_mode: false,
            }))
        }),
    )
}

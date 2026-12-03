use eframe::egui::{self, Color32, CornerRadius, FontId, Pos2, Rect, Sense, Stroke, StrokeKind, Vec2};

use crate::core::elevation;
use crate::core::models::{ConnectionStatus, TrainerSnapshot};
use crate::core::trainer::TrainerEngine;
use crate::ui::anatomy::{render_anatomy_tab, ArchitectureLayer};
use crate::ui::theme::{
    draw_keycap, draw_status_dot, draw_toggle_switch, tactical_button, ACCENT_CRIMSON,
    ACCENT_GOLD, BG_CANVAS, BG_SURFACE, BG_SURFACE_ELEVATED, BG_SURFACE_HOVER, BORDER_CRIMSON,
    BORDER_STRONG, BORDER_SUBTLE, STATUS_CONNECTED, STATUS_ERROR, TEXT_MUTED, TEXT_PRIMARY,
    TEXT_SECONDARY,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorkspaceTab {
    Modules,
    Anatomy,
}

pub struct LauncherUiState {
    pub active_tab: WorkspaceTab,
    pub selected_layer: ArchitectureLayer,
    pub show_path_editor: bool,
    pub draft_game_path: String,
}

impl LauncherUiState {
    pub fn new(initial_path: String) -> Self {
        Self {
            active_tab: WorkspaceTab::Modules,
            selected_layer: ArchitectureLayer::Core,
            show_path_editor: false,
            draft_game_path: initial_path,
        }
    }
}

pub fn render_launcher(
    ctx: &egui::Context,
    engine: &TrainerEngine,
    snap: &TrainerSnapshot,
    ui_state: &mut LauncherUiState,
    is_admin: bool,
    bg_tex: &egui::TextureHandle,
    icon_tex: &egui::TextureHandle,
    logo_tex: &egui::TextureHandle,
    animate_motion: bool,
    on_enter_overlay: &mut bool,
) {
    let is_attached = snap.status == ConnectionStatus::Attached;
    let active_count = snap.modules.iter().filter(|m| m.enabled).count();

    egui::CentralPanel::default()
        .frame(egui::Frame::NONE)
        .show(ctx, |ui| {
            let full_rect = ui.max_rect();
            let painter = ui.painter().clone();

            painter.rect_filled(full_rect, CornerRadius::same(12), BG_CANVAS);

            painter.image(
                bg_tex.id(),
                full_rect,
                Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                Color32::from_rgba_unmultiplied(255, 255, 255, 86),
            );
            painter.rect_filled(
                full_rect,
                CornerRadius::same(12),
                Color32::from_rgba_premultiplied(10, 10, 14, 178),
            );

            // Frameless Titlebar (44px)
            let title_rect = Rect::from_min_size(full_rect.min, Vec2::new(full_rect.width(), 44.0));
            painter.rect_filled(
                title_rect,
                CornerRadius {
                    nw: 12,
                    ne: 12,
                    sw: 0,
                    se: 0,
                },
                Color32::from_rgba_premultiplied(11, 11, 14, 224),
            );
            painter.line_segment(
                [
                    Pos2::new(title_rect.left(), title_rect.bottom()),
                    Pos2::new(title_rect.right(), title_rect.bottom()),
                ],
                Stroke::new(1.0, BORDER_SUBTLE),
            );

            let drag_rect = Rect::from_min_size(
                title_rect.min,
                Vec2::new(title_rect.width() - 250.0, title_rect.height()),
            );
            let drag_resp = ui.interact(drag_rect, ui.id().with("title_drag"), Sense::drag());
            if drag_resp.drag_started() {
                ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
            }

            let icon_rect = Rect::from_min_size(
                Pos2::new(title_rect.left() + 14.0, title_rect.center().y - 11.0),
                Vec2::splat(22.0),
            );
            painter.image(
                icon_tex.id(),
                icon_rect,
                Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                Color32::WHITE,
            );
            painter.text(
                Pos2::new(icon_rect.right() + 10.0, title_rect.center().y),
                egui::Align2::LEFT_CENTER,
                "KhazanForEazyMode",
                FontId::proportional(13.5),
                TEXT_PRIMARY,
            );
            painter.text(
                Pos2::new(icon_rect.right() + 148.0, title_rect.center().y),
                egui::Align2::LEFT_CENTER,
                "v1.0.0 Native",
                FontId::monospace(10.5),
                TEXT_MUTED,
            );

            let right_rect = Rect::from_min_max(
                Pos2::new(title_rect.right() - 252.0, title_rect.top() + 8.0),
                Pos2::new(title_rect.right() - 10.0, title_rect.bottom() - 8.0),
            );
            ui.scope_builder(egui::UiBuilder::new().max_rect(right_rect), |u| {
                u.with_layout(egui::Layout::right_to_left(egui::Align::Center), |u| {
                    if title_icon_btn(u, "×", true).clicked() {
                        engine.detach();
                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                    if title_icon_btn(u, "–", false).clicked() {
                        ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true));
                    }
                    if tactical_button(u, "Overlay Bulat (F9)", false, true, 124.0, 28.0).clicked() {
                        *on_enter_overlay = true;
                    }
                    if !is_admin && tactical_button(u, "Admin", false, true, 54.0, 28.0).clicked() {
                        if elevation::relaunch_as_admin() {
                            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                        }
                    }
                });
            });

            // Main Workspace Area below Titlebar
            let body_rect = Rect::from_min_max(
                Pos2::new(full_rect.left() + 16.0, title_rect.bottom() + 16.0),
                Pos2::new(full_rect.right() - 16.0, full_rect.bottom() - 16.0),
            );

            let rail_w = 304.0;
            let gap = 14.0;
            let rail_rect = Rect::from_min_size(body_rect.min, Vec2::new(rail_w, body_rect.height()));
            let work_rect = Rect::from_min_max(
                Pos2::new(rail_rect.right() + gap, body_rect.top()),
                body_rect.max,
            );

            // Left Control Rail
            painter.rect_filled(
                rail_rect,
                CornerRadius::same(12),
                Color32::from_rgba_premultiplied(18, 18, 23, 232),
            );
            painter.rect_stroke(
                rail_rect,
                CornerRadius::same(12),
                Stroke::new(1.0, BORDER_SUBTLE),
                StrokeKind::Inside,
            );

            let rail_inner = rail_rect.shrink(18.0);
            ui.scope_builder(egui::UiBuilder::new().max_rect(rail_inner), |u| {
                let logo_w = 212.0;
                let logo_h = logo_w * (112.0 / 512.0);
                let (l_rect, _) = u.allocate_exact_size(Vec2::new(logo_w, logo_h), Sense::hover());
                u.painter().image(
                    logo_tex.id(),
                    l_rect,
                    Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                    Color32::WHITE,
                );
                u.add_space(6.0);
                u.label(
                    egui::RichText::new(
                        "Accessibility trainer ringan untuk mode single-player. Kontrol cepat tanpa Alt-Tab.",
                    )
                    .size(12.0)
                    .color(TEXT_SECONDARY),
                );
                u.add_space(12.0);

                egui::Frame::NONE
                    .fill(BG_SURFACE_ELEVATED)
                    .stroke(Stroke::new(1.0, BORDER_SUBTLE))
                    .corner_radius(CornerRadius::same(10))
                    .inner_margin(egui::Margin::same(12))
                    .show(u, |u| {
                        u.horizontal(|u| {
                            let (dot_rect, _) =
                                u.allocate_exact_size(Vec2::splat(12.0), Sense::hover());
                            draw_status_dot(u.painter(), dot_rect.center(), is_attached);
                            u.label(
                                egui::RichText::new(if is_attached {
                                    "Terhubung ke Game"
                                } else {
                                    "Menunggu Game"
                                })
                                .size(12.5)
                                .strong()
                                .color(TEXT_PRIMARY),
                            );
                        });
                        u.add_space(4.0);
                        u.horizontal(|u| {
                            u.label(
                                egui::RichText::new(&snap.process_name)
                                    .font(FontId::monospace(10.5))
                                    .color(TEXT_MUTED),
                            );
                            u.with_layout(egui::Layout::right_to_left(egui::Align::Center), |u| {
                                let pid_txt = match snap.pid {
                                    Some(pid) => format!("PID {pid}"),
                                    None => "Siaga".to_string(),
                                };
                                u.label(
                                    egui::RichText::new(pid_txt)
                                        .font(FontId::monospace(10.5))
                                        .color(if is_attached { STATUS_CONNECTED } else { TEXT_MUTED }),
                                );
                            });
                        });
                    });

                u.add_space(12.0);

                let btn_w = u.available_width();
                if tactical_button(u, "Buka Game", true, true, btn_w, 38.0).clicked() {
                    let _ = engine.launch_game();
                }
                u.add_space(4.0);
                if is_attached {
                    if tactical_button(u, "Putuskan Koneksi", false, true, btn_w, 36.0).clicked() {
                        engine.detach();
                    }
                } else if tactical_button(u, "Sambung ke Game", false, true, btn_w, 36.0).clicked() {
                    let _ = engine.attach();
                }
                u.add_space(4.0);

                let path_lbl = if ui_state.show_path_editor {
                    "Tutup Pengaturan Path"
                } else {
                    "Atur Lokasi KZ.exe"
                };
                if tactical_button(u, path_lbl, false, true, btn_w, 34.0).clicked() {
                    ui_state.draft_game_path = snap.game_path.clone();
                    ui_state.show_path_editor = !ui_state.show_path_editor;
                }

                if ui_state.show_path_editor {
                    u.add_space(6.0);
                    egui::Frame::NONE
                        .fill(BG_CANVAS)
                        .stroke(Stroke::new(1.0, BORDER_SUBTLE))
                        .corner_radius(CornerRadius::same(8))
                        .inner_margin(egui::Margin::same(8))
                        .show(u, |u| {
                            u.label(
                                egui::RichText::new("Path Executable Game")
                                    .size(11.0)
                                    .color(TEXT_SECONDARY),
                            );
                            u.horizontal(|u| {
                                u.add(
                                    egui::TextEdit::singleline(&mut ui_state.draft_game_path)
                                        .desired_width(u.available_width() - 62.0)
                                        .font(FontId::monospace(10.5)),
                                );
                                if tactical_button(u, "Simpan", false, true, 54.0, 24.0).clicked() {
                                    engine.set_game_path(ui_state.draft_game_path.clone());
                                    ui_state.show_path_editor = false;
                                }
                            });
                        });
                }

                u.with_layout(egui::Layout::bottom_up(egui::Align::Min), |u| {
                    u.horizontal(|u| {
                        u.label(
                            egui::RichText::new("Timotius · BINUS Game App x CyberSec")
                                .size(10.5)
                                .color(TEXT_MUTED),
                        );
                        u.with_layout(egui::Layout::right_to_left(egui::Align::Center), |u| {
                            let mode_badge = if is_admin { "Admin" } else { "Standard" };
                            u.label(
                                egui::RichText::new(mode_badge)
                                    .font(FontId::monospace(10.5))
                                    .color(if is_admin { ACCENT_GOLD } else { STATUS_ERROR }),
                            );
                        });
                    });
                });
            });

            // Right Workspace Panel
            painter.rect_filled(
                work_rect,
                CornerRadius::same(12),
                Color32::from_rgba_premultiplied(18, 18, 23, 232),
            );
            painter.rect_stroke(
                work_rect,
                CornerRadius::same(12),
                Stroke::new(1.0, BORDER_SUBTLE),
                StrokeKind::Inside,
            );

            let w_head = Rect::from_min_size(work_rect.min, Vec2::new(work_rect.width(), 50.0));
            painter.line_segment(
                [
                    Pos2::new(w_head.left(), w_head.bottom()),
                    Pos2::new(w_head.right(), w_head.bottom()),
                ],
                Stroke::new(1.0, BORDER_SUBTLE),
            );

            ui.scope_builder(egui::UiBuilder::new().max_rect(w_head.shrink2(Vec2::new(16.0, 10.0))), |u| {
                u.horizontal(|u| {
                    egui::Frame::NONE
                        .fill(BG_CANVAS)
                        .stroke(Stroke::new(1.0, BORDER_SUBTLE))
                        .corner_radius(CornerRadius::same(8))
                        .inner_margin(egui::Margin::same(3))
                        .show(u, |u| {
                            u.horizontal(|u| {
                                if tab_button(
                                    u,
                                    "Daftar Modul",
                                    ui_state.active_tab == WorkspaceTab::Modules,
                                )
                                .clicked()
                                {
                                    ui_state.active_tab = WorkspaceTab::Modules;
                                }
                                if tab_button(
                                    u,
                                    "Arsitektur & Hotkey",
                                    ui_state.active_tab == WorkspaceTab::Anatomy,
                                )
                                .clicked()
                                {
                                    ui_state.active_tab = WorkspaceTab::Anatomy;
                                }
                            });
                        });

                    u.with_layout(egui::Layout::right_to_left(egui::Align::Center), |u| {
                        u.label(
                            egui::RichText::new(format!(
                                "{active_count} / {} aktif",
                                snap.modules.len()
                            ))
                            .font(FontId::monospace(11.5))
                            .color(TEXT_SECONDARY),
                        );
                    });
                });
            });

            let w_foot = Rect::from_min_max(
                Pos2::new(work_rect.left(), work_rect.bottom() - 46.0),
                work_rect.max,
            );
            painter.rect_filled(
                w_foot,
                CornerRadius {
                    nw: 0,
                    ne: 0,
                    sw: 12,
                    se: 12,
                },
                Color32::from_rgba_premultiplied(11, 11, 14, 196),
            );
            painter.line_segment(
                [
                    Pos2::new(w_foot.left(), w_foot.top()),
                    Pos2::new(w_foot.right(), w_foot.top()),
                ],
                Stroke::new(1.0, BORDER_SUBTLE),
            );

            let foot_msg = snap
                .last_message
                .as_deref()
                .unwrap_or("Siaga.");
            let is_err_msg = foot_msg.starts_with("Gagal")
                || foot_msg.starts_with("Signature")
                || foot_msg.starts_with("Executable")
                || foot_msg.starts_with("Proses game tidak");

            ui.scope_builder(egui::UiBuilder::new().max_rect(w_foot.shrink2(Vec2::new(16.0, 9.0))), |u| {
                u.horizontal(|u| {
                    u.with_layout(egui::Layout::right_to_left(egui::Align::Center), |u| {
                        let can_disable = is_attached && active_count > 0;
                        if tactical_button(u, "Matikan Semua", false, can_disable, 112.0, 28.0)
                            .clicked()
                        {
                            engine.disable_all();
                        }
                        u.with_layout(egui::Layout::left_to_right(egui::Align::Center), |u| {
                            u.add(
                                egui::Label::new(
                                    egui::RichText::new(foot_msg)
                                        .size(11.5)
                                        .color(if is_err_msg {
                                            STATUS_ERROR
                                        } else {
                                            TEXT_SECONDARY
                                        }),
                                )
                                .truncate(),
                            );
                        });
                    });
                });
            });

            let w_body = Rect::from_min_max(
                Pos2::new(work_rect.left(), w_head.bottom()),
                Pos2::new(work_rect.right(), w_foot.top()),
            )
            .shrink2(Vec2::new(16.0, 12.0));

            ui.scope_builder(egui::UiBuilder::new().max_rect(w_body), |u| {
                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(u, |u| match ui_state.active_tab {
                        WorkspaceTab::Modules => {
                            for m in &snap.modules {
                                let row_fill = if m.enabled {
                                    Color32::from_rgb(33, 18, 22)
                                } else {
                                    BG_SURFACE_ELEVATED
                                };
                                let row_border = if m.enabled {
                                    BORDER_CRIMSON
                                } else {
                                    BORDER_SUBTLE
                                };

                                egui::Frame::NONE
                                    .fill(row_fill)
                                    .stroke(Stroke::new(1.0, row_border))
                                    .corner_radius(CornerRadius::same(10))
                                    .inner_margin(egui::Margin::symmetric(14, 10))
                                    .show(u, |u| {
                                        u.horizontal(|u| {
                                            u.vertical(|u| {
                                                u.set_max_width(u.available_width() - 96.0);
                                                u.label(
                                                    egui::RichText::new(&m.name)
                                                        .size(13.0)
                                                        .strong()
                                                        .color(TEXT_PRIMARY),
                                                );
                                                u.label(
                                                    egui::RichText::new(&m.description)
                                                        .size(11.5)
                                                        .color(TEXT_SECONDARY),
                                                );
                                                if let Some(err) = &m.last_error {
                                                    u.label(
                                                        egui::RichText::new(err)
                                                            .size(10.5)
                                                            .color(STATUS_ERROR),
                                                    );
                                                }
                                            });

                                            u.with_layout(
                                                egui::Layout::right_to_left(egui::Align::Center),
                                                |u| {
                                                    let resp = draw_toggle_switch(
                                                        u,
                                                        m.enabled,
                                                        is_attached,
                                                        animate_motion,
                                                    );
                                                    if resp.clicked() {
                                                        let _ = engine
                                                            .toggle_module(&m.id, Some(!m.enabled));
                                                    }
                                                    draw_keycap(u, &m.hotkey);
                                                },
                                            );
                                        });
                                    });
                                u.add_space(6.0);
                            }
                        }
                        WorkspaceTab::Anatomy => {
                            render_anatomy_tab(
                                u,
                                &mut ui_state.selected_layer,
                                snap.status,
                                active_count,
                            );
                        }
                    });
            });

            painter.rect_stroke(
                full_rect,
                CornerRadius::same(12),
                Stroke::new(1.0, BORDER_STRONG),
                StrokeKind::Inside,
            );
        });
}

fn tab_button(ui: &mut egui::Ui, label: &str, active: bool) -> egui::Response {
    let desired = Vec2::new(130.0, 26.0);
    let (rect, response) = ui.allocate_exact_size(desired, Sense::click());
    let bg = if active {
        BG_SURFACE_ELEVATED
    } else if response.hovered() {
        BG_SURFACE
    } else {
        Color32::TRANSPARENT
    };
    let fg = if active { TEXT_PRIMARY } else { TEXT_SECONDARY };
    ui.painter().rect_filled(rect, CornerRadius::same(6), bg);
    ui.painter().text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        label,
        FontId::proportional(12.0),
        fg,
    );
    if response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    response
}

fn title_icon_btn(ui: &mut egui::Ui, glyph: &str, danger: bool) -> egui::Response {
    let desired = Vec2::new(28.0, 28.0);
    let (rect, response) = ui.allocate_exact_size(desired, Sense::click());
    let bg = if response.hovered() {
        if danger {
            ACCENT_CRIMSON
        } else {
            BG_SURFACE_HOVER
        }
    } else {
        Color32::TRANSPARENT
    };
    let fg = if response.hovered() {
        Color32::WHITE
    } else {
        TEXT_SECONDARY
    };
    ui.painter().rect_filled(rect, CornerRadius::same(6), bg);
    ui.painter().text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        glyph,
        FontId::proportional(15.0),
        fg,
    );
    if response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    response
}

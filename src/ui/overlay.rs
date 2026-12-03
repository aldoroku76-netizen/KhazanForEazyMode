use eframe::egui::{self, Color32, CornerRadius, FontId, Pos2, Rect, Sense, Stroke, StrokeKind, Vec2};

use crate::core::models::{ConnectionStatus, TrainerSnapshot};
use crate::core::trainer::TrainerEngine;
use crate::ui::theme::{
    draw_keycap, tactical_button, ACCENT_CRIMSON, ACCENT_CRIMSON_SOFT, ACCENT_GOLD, BG_CANVAS,
    BG_SURFACE, BG_SURFACE_ELEVATED, BORDER_CRIMSON, BORDER_STRONG, BORDER_SUBTLE,
    STATUS_CONNECTED, TEXT_MUTED, TEXT_PRIMARY, TEXT_SECONDARY,
};

pub struct OverlayUiState {
    pub expanded: bool,
}

impl Default for OverlayUiState {
    fn default() -> Self {
        Self { expanded: true }
    }
}

pub fn overlay_viewport_size(expanded: bool) -> Vec2 {
    if expanded {
        Vec2::new(292.0, 356.0)
    } else {
        Vec2::new(152.0, 74.0)
    }
}

pub fn render_overlay(
    ctx: &egui::Context,
    engine: &TrainerEngine,
    snap: &TrainerSnapshot,
    overlay_state: &mut OverlayUiState,
    icon_tex: &egui::TextureHandle,
    on_restore_launcher: &mut bool,
    on_resize_overlay: &mut bool,
) {
    let is_attached = snap.status == ConnectionStatus::Attached;
    let active_count = snap.modules.iter().filter(|m| m.enabled).count();

    egui::CentralPanel::default()
        .frame(egui::Frame::NONE)
        .show(ctx, |ui| {
            let root = ui.max_rect().shrink(6.0);
            ui.scope_builder(egui::UiBuilder::new().max_rect(root), |u| {
                u.horizontal(|u| {
                    let orb_size = 58.0;
                    let (orb_rect, orb_resp) =
                        u.allocate_exact_size(Vec2::splat(orb_size), Sense::click());
                    {
                        let painter = u.painter();

                        let ring_color = if is_attached {
                            STATUS_CONNECTED
                        } else {
                            ACCENT_CRIMSON
                        };

                        painter.circle_filled(orb_rect.center(), orb_size * 0.5, BG_SURFACE);
                        painter.image(
                            icon_tex.id(),
                            orb_rect.shrink(4.0),
                            Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                            Color32::WHITE,
                        );
                        painter.circle_stroke(
                            orb_rect.center(),
                            orb_size * 0.5 - 1.0,
                            Stroke::new(2.2_f32, ring_color),
                        );

                        let badge_center =
                            Pos2::new(orb_rect.right() - 8.0, orb_rect.bottom() - 8.0);
                        painter.circle_filled(badge_center, 10.0, ACCENT_CRIMSON);
                        painter.circle_stroke(badge_center, 10.0, Stroke::new(1.5_f32, BG_CANVAS));
                        painter.text(
                            badge_center,
                            egui::Align2::CENTER_CENTER,
                            format!("{active_count}"),
                            FontId::monospace(10.0),
                            Color32::WHITE,
                        );
                    }

                    if orb_resp.hovered() {
                        u.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                    }
                    if orb_resp.clicked() {
                        overlay_state.expanded = !overlay_state.expanded;
                        *on_resize_overlay = true;
                    }

                    let (pill_rect, pill_resp) =
                        u.allocate_exact_size(Vec2::new(78.0, 26.0), Sense::drag());
                    {
                        let painter = u.painter();
                        painter.rect_filled(
                            pill_rect,
                            CornerRadius::same(13),
                            Color32::from_rgba_premultiplied(18, 18, 23, 236),
                        );
                        painter.rect_stroke(
                            pill_rect,
                            CornerRadius::same(13),
                            Stroke::new(1.0_f32, BORDER_STRONG),
                            StrokeKind::Inside,
                        );
                        painter.text(
                            pill_rect.center(),
                            egui::Align2::CENTER_CENTER,
                            if is_attached { ":: AKTIF" } else { ":: SIAGA" },
                            FontId::monospace(10.5),
                            if is_attached { STATUS_CONNECTED } else { TEXT_SECONDARY },
                        );
                    }
                    if pill_resp.hovered() {
                        u.ctx().set_cursor_icon(egui::CursorIcon::Grab);
                    }
                    if pill_resp.drag_started() {
                        ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
                    }
                });

                if overlay_state.expanded {
                    u.add_space(6.0);
                    egui::Frame::NONE
                        .fill(Color32::from_rgba_premultiplied(14, 14, 19, 244))
                        .stroke(Stroke::new(1.0, BORDER_STRONG))
                        .corner_radius(CornerRadius::same(10))
                        .inner_margin(egui::Margin::same(10))
                        .show(u, |u| {
                            u.set_width(u.available_width());
                            u.horizontal(|u| {
                                u.label(
                                    egui::RichText::new("Kontrol Cepat In-Game")
                                        .size(11.5)
                                        .strong()
                                        .color(TEXT_SECONDARY),
                                );
                                u.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |u| {
                                        draw_keycap(u, "F9");
                                    },
                                );
                            });
                            u.add_space(6.0);

                            for m in &snap.modules {
                                let row_w = u.available_width();
                                let sense = if is_attached {
                                    Sense::click()
                                } else {
                                    Sense::hover()
                                };
                                let (r_rect, r_resp) =
                                    u.allocate_exact_size(Vec2::new(row_w, 34.0), sense);
                                let bg = if m.enabled {
                                    ACCENT_CRIMSON_SOFT
                                } else if is_attached && r_resp.hovered() {
                                    Color32::from_rgb(30, 30, 38)
                                } else {
                                    BG_SURFACE_ELEVATED
                                };
                                let border = if m.enabled {
                                    BORDER_CRIMSON
                                } else {
                                    BORDER_SUBTLE
                                };
                                let painter = u.painter();
                                painter.rect_filled(r_rect, CornerRadius::same(6), bg);
                                painter.rect_stroke(
                                    r_rect,
                                    CornerRadius::same(6),
                                    Stroke::new(1.0, border),
                                    StrokeKind::Inside,
                                );
                                painter.text(
                                    Pos2::new(r_rect.left() + 10.0, r_rect.center().y),
                                    egui::Align2::LEFT_CENTER,
                                    &m.name,
                                    FontId::proportional(12.0),
                                    if is_attached { TEXT_PRIMARY } else { TEXT_MUTED },
                                );
                                painter.text(
                                    Pos2::new(r_rect.right() - 10.0, r_rect.center().y),
                                    egui::Align2::RIGHT_CENTER,
                                    &m.hotkey,
                                    FontId::monospace(11.0),
                                    ACCENT_GOLD,
                                );
                                if is_attached && r_resp.hovered() {
                                    u.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                                }
                                if r_resp.clicked() {
                                    let _ = engine.toggle_module(&m.id, Some(!m.enabled));
                                }
                                u.add_space(4.0);
                            }

                            u.add_space(4.0);
                            u.horizontal(|u| {
                                let half = (u.available_width() - 6.0) * 0.5;
                                if tactical_button(
                                    u,
                                    "Matikan",
                                    false,
                                    is_attached && active_count > 0,
                                    half,
                                    28.0,
                                )
                                .clicked()
                                {
                                    engine.disable_all();
                                }
                                if tactical_button(u, "Buka Launcher", false, true, half, 28.0)
                                    .clicked()
                                {
                                    *on_restore_launcher = true;
                                }
                            });
                        });
                }
            });
        });
}

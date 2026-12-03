use eframe::egui::{self, Color32, CornerRadius, FontId, Pos2, Sense, Stroke, Vec2};

use crate::core::models::ConnectionStatus;
use crate::ui::theme::{
    paint_card_frame, ACCENT_CRIMSON, ACCENT_GOLD, BG_CANVAS, BG_SURFACE_ELEVATED, BORDER_STRONG,
    BORDER_SUBTLE, STATUS_CONNECTED, TEXT_MUTED, TEXT_PRIMARY, TEXT_SECONDARY,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArchitectureLayer {
    Presentation,
    Core,
    Integration,
}

impl ArchitectureLayer {
    fn title(self) -> &'static str {
        match self {
            Self::Presentation => "Presentation Layer (Rust + egui)",
            Self::Core => "Application Core (Watcher + Hotkey)",
            Self::Integration => "Game Integration (Win32 + AOB)",
        }
    }

    fn detail(self) -> &'static str {
        match self {
            Self::Presentation => {
                "Launcher frameless dan overlay bulat always-on-top. Render loop otomatis idle saat window tidak fokus atau di-minimize."
            }
            Self::Core => {
                "Adaptive process watcher (1.8s aktif / 4s standby), global hotkey Win32 RegisterHotKey (0% idle CPU), dan auto-restore patch."
            }
            Self::Integration => {
                "Pembungkus Win32 OpenProcess, Read/WriteProcessMemory, VirtualProtectEx, serta AOB scanner 64KB dengan boundary overlap."
            }
        }
    }
}

pub fn render_anatomy_tab(
    ui: &mut egui::Ui,
    selected: &mut ArchitectureLayer,
    status: ConnectionStatus,
    active_count: usize,
) {
    let is_attached = status == ConnectionStatus::Attached;
    let avail_w = ui.available_width();

    egui::Frame::NONE
        .fill(BG_SURFACE_ELEVATED)
        .stroke(Stroke::new(1.0, BORDER_SUBTLE))
        .corner_radius(CornerRadius::same(10))
        .inner_margin(egui::Margin::same(14))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new("Anatomi Arsitektur 3-Lapis (Isometrik)")
                        .size(13.0)
                        .strong()
                        .color(TEXT_PRIMARY),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let badge = if is_attached {
                        format!("TERHUBUNG | {active_count} AKTIF")
                    } else {
                        "SIAGA | LOW OVERHEAD".to_string()
                    };
                    ui.label(
                        egui::RichText::new(badge)
                            .font(FontId::monospace(11.0))
                            .color(if is_attached { STATUS_CONNECTED } else { TEXT_MUTED }),
                    );
                });
            });

            ui.add_space(10.0);

            let canvas_h = 196.0;
            let (rect, response) =
                ui.allocate_exact_size(Vec2::new(avail_w - 28.0, canvas_h), Sense::click());
            let painter = ui.painter_at(rect);

            let cx = rect.center().x + 28.0;
            let layers = [
                (
                    ArchitectureLayer::Presentation,
                    rect.top() + 18.0,
                    "Presentation Layer",
                    "Launcher + Floating Circular Overlay",
                    Color32::from_rgb(28, 28, 37),
                ),
                (
                    ArchitectureLayer::Core,
                    rect.top() + 74.0,
                    "Application Core",
                    "Adaptive Watcher + Win32 RegisterHotKey",
                    Color32::from_rgb(23, 23, 30),
                ),
                (
                    ArchitectureLayer::Integration,
                    rect.top() + 130.0,
                    "Game Integration",
                    "Win32 RPM/WPM + 64KB AOB Scanner",
                    Color32::from_rgb(19, 19, 25),
                ),
            ];

            for (layer, top_y, title, sub, base_fill) in layers {
                let p0 = Pos2::new(cx - 125.0, top_y + 22.0);
                let p1 = Pos2::new(cx + 35.0, top_y);
                let p2 = Pos2::new(cx + 165.0, top_y + 28.0);
                let p3 = Pos2::new(cx + 5.0, top_y + 50.0);

                let hit_rect = egui::Rect::from_min_max(
                    Pos2::new(p0.x, top_y),
                    Pos2::new(p2.x, top_y + 58.0),
                );
                if response.clicked() {
                    if let Some(pos) = response.interact_pointer_pos() {
                        if hit_rect.contains(pos) {
                            *selected = layer;
                        }
                    }
                }

                let is_sel = *selected == layer;
                let fill = if is_sel {
                    Color32::from_rgb(40, 22, 25)
                } else {
                    base_fill
                };
                let stroke_col = if layer == ArchitectureLayer::Integration {
                    if is_attached {
                        STATUS_CONNECTED
                    } else {
                        ACCENT_CRIMSON
                    }
                } else if is_sel {
                    ACCENT_GOLD
                } else {
                    BORDER_STRONG
                };

                let depth = 10.0;
                painter.add(egui::Shape::convex_polygon(
                    vec![p0, p3, Pos2::new(p3.x, p3.y + depth), Pos2::new(p0.x, p0.y + depth)],
                    Color32::from_rgb(14, 14, 18),
                    Stroke::new(0.8, BORDER_SUBTLE),
                ));
                painter.add(egui::Shape::convex_polygon(
                    vec![p3, p2, Pos2::new(p2.x, p2.y + depth), Pos2::new(p3.x, p3.y + depth)],
                    Color32::from_rgb(17, 17, 22),
                    Stroke::new(0.8, BORDER_SUBTLE),
                ));
                painter.add(egui::Shape::convex_polygon(
                    vec![p0, p1, p2, p3],
                    fill,
                    Stroke::new(if is_sel { 1.6 } else { 1.1 }, stroke_col),
                ));

                painter.text(
                    Pos2::new(cx - 52.0, top_y + 20.0),
                    egui::Align2::LEFT_CENTER,
                    title,
                    FontId::proportional(11.5),
                    TEXT_PRIMARY,
                );
                painter.text(
                    Pos2::new(cx - 52.0, top_y + 34.0),
                    egui::Align2::LEFT_CENTER,
                    sub,
                    FontId::monospace(9.5),
                    TEXT_SECONDARY,
                );
            }

            let arrow_x = rect.left() + 86.0;
            for (y1, y2, label) in [
                (rect.top() + 44.0, rect.top() + 88.0, "Direct Call"),
                (rect.top() + 100.0, rect.top() + 144.0, "Win32 API"),
            ] {
                painter.line_segment(
                    [Pos2::new(arrow_x, y1), Pos2::new(arrow_x, y2)],
                    Stroke::new(1.4, ACCENT_GOLD),
                );
                painter.text(
                    Pos2::new(arrow_x - 8.0, (y1 + y2) * 0.5),
                    egui::Align2::RIGHT_CENTER,
                    label,
                    FontId::monospace(10.0),
                    ACCENT_GOLD,
                );
            }

            ui.add_space(10.0);

            ui.columns(3, |cols| {
                for (idx, layer) in [
                    ArchitectureLayer::Presentation,
                    ArchitectureLayer::Core,
                    ArchitectureLayer::Integration,
                ]
                .into_iter()
                .enumerate()
                {
                    let col_ui = &mut cols[idx];
                    let is_sel = *selected == layer;
                    let card_rect = col_ui.available_rect_before_wrap();
                    let min_rect = egui::Rect::from_min_size(
                        card_rect.min,
                        Vec2::new(col_ui.available_width(), 92.0),
                    );
                    let resp = col_ui.allocate_rect(min_rect, Sense::click());
                    if resp.clicked() {
                        *selected = layer;
                    }
                    if resp.hovered() {
                        col_ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                    }
                    paint_card_frame(
                        col_ui.painter(),
                        min_rect,
                        if is_sel { ACCENT_GOLD } else { BORDER_SUBTLE },
                        BG_CANVAS,
                    );

                    let text_rect = min_rect.shrink(8.0);
                    col_ui.scope_builder(egui::UiBuilder::new().max_rect(text_rect), |u| {
                        u.label(
                            egui::RichText::new(layer.title())
                                .size(11.0)
                                .strong()
                                .color(TEXT_PRIMARY),
                        );
                        u.add_space(3.0);
                        u.label(
                            egui::RichText::new(layer.detail())
                                .size(10.5)
                                .color(TEXT_SECONDARY),
                        );
                    });
                }
            });
        });

    ui.add_space(10.0);

    egui::Frame::NONE
        .fill(BG_SURFACE_ELEVATED)
        .stroke(Stroke::new(1.0, BORDER_SUBTLE))
        .corner_radius(CornerRadius::same(10))
        .inner_margin(egui::Margin::same(14))
        .show(ui, |ui| {
            ui.label(
                egui::RichText::new("Panduan Hotkey In-Game (Tanpa Alt-Tab)")
                    .size(13.0)
                    .strong()
                    .color(TEXT_PRIMARY),
            );
            ui.add_space(4.0);
            ui.label(
                egui::RichText::new(
                    "Tekan F1 sampai F5 langsung saat bermain untuk menyalakan atau mematikan modul. Tekan F9 kapan saja untuk beralih antara Launcher penuh dan Floating Circular Overlay. Pastikan game berjalan di mode Borderless Windowed agar overlay tetap tampil di atas game.",
                )
                .size(12.0)
                .color(TEXT_SECONDARY),
            );
        });
}

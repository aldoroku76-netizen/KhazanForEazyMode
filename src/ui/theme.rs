use eframe::egui::{self, Color32, CornerRadius, FontId, Pos2, Rect, Sense, Stroke, StrokeKind, Vec2};

// Obsidian & forged-iron palette derived from bg.jpg (zero AI slop gradients)
pub const BG_CANVAS: Color32 = Color32::from_rgb(11, 11, 14);
pub const BG_SURFACE: Color32 = Color32::from_rgb(18, 18, 23);
pub const BG_SURFACE_ELEVATED: Color32 = Color32::from_rgb(24, 24, 31);
pub const BG_SURFACE_HOVER: Color32 = Color32::from_rgb(33, 33, 42);

pub const BORDER_SUBTLE: Color32 = Color32::from_rgba_premultiplied(235, 228, 220, 22);
pub const BORDER_STRONG: Color32 = Color32::from_rgba_premultiplied(235, 228, 220, 44);
pub const BORDER_CRIMSON: Color32 = Color32::from_rgba_premultiplied(185, 28, 28, 140);

pub const TEXT_PRIMARY: Color32 = Color32::from_rgb(243, 239, 234);
pub const TEXT_SECONDARY: Color32 = Color32::from_rgb(168, 162, 158);
pub const TEXT_MUTED: Color32 = Color32::from_rgb(120, 115, 109);

pub const ACCENT_CRIMSON: Color32 = Color32::from_rgb(185, 28, 28);
pub const ACCENT_CRIMSON_HOVER: Color32 = Color32::from_rgb(220, 38, 38);
pub const ACCENT_CRIMSON_SOFT: Color32 = Color32::from_rgba_premultiplied(185, 28, 28, 36);
pub const ACCENT_GOLD: Color32 = Color32::from_rgb(214, 180, 114);

pub const STATUS_CONNECTED: Color32 = Color32::from_rgb(34, 197, 94);
pub const STATUS_ERROR: Color32 = Color32::from_rgb(239, 68, 68);

pub fn configure_style(ctx: &egui::Context) {
    let mut style = (*ctx.style()).clone();
    style.spacing.item_spacing = Vec2::new(8.0, 8.0);
    style.spacing.button_padding = Vec2::new(12.0, 8.0);
    style.spacing.window_margin = egui::Margin::same(0);

    style.visuals.dark_mode = true;
    style.visuals.panel_fill = Color32::TRANSPARENT;
    style.visuals.window_fill = BG_SURFACE;
    style.visuals.extreme_bg_color = BG_CANVAS;
    style.visuals.widgets.noninteractive.bg_fill = BG_SURFACE_ELEVATED;
    style.visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, TEXT_SECONDARY);
    style.visuals.widgets.inactive.bg_fill = BG_SURFACE_ELEVATED;
    style.visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, TEXT_PRIMARY);
    style.visuals.widgets.hovered.bg_fill = BG_SURFACE_HOVER;
    style.visuals.widgets.hovered.fg_stroke = Stroke::new(1.0, TEXT_PRIMARY);
    style.visuals.widgets.active.bg_fill = ACCENT_CRIMSON;
    style.visuals.widgets.active.fg_stroke = Stroke::new(1.0, Color32::WHITE);
    style.visuals.selection.bg_fill = ACCENT_CRIMSON_SOFT;
    style.visuals.selection.stroke = Stroke::new(1.0, ACCENT_GOLD);

    ctx.set_style(style);
}

pub fn draw_keycap(ui: &mut egui::Ui, label: &str) {
    let desired = Vec2::new(34.0, 24.0);
    let (rect, _) = ui.allocate_exact_size(desired, Sense::hover());
    let painter = ui.painter();
    painter.rect_filled(rect, CornerRadius::same(5), BG_CANVAS);
    painter.rect_stroke(
        rect,
        CornerRadius::same(5),
        Stroke::new(1.0, BORDER_STRONG),
        StrokeKind::Inside,
    );
    painter.text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        label,
        FontId::monospace(11.0),
        ACCENT_GOLD,
    );
}

pub fn draw_toggle_switch(
    ui: &mut egui::Ui,
    checked: bool,
    enabled: bool,
    animate_motion: bool,
) -> egui::Response {
    let desired = Vec2::new(44.0, 24.0);
    let sense = if enabled { Sense::click() } else { Sense::hover() };
    let (rect, response) = ui.allocate_exact_size(desired, sense);

    let t = if animate_motion {
        ui.ctx().animate_bool(response.id, checked)
    } else if checked {
        1.0
    } else {
        0.0
    };

    let track_bg = if !enabled {
        Color32::from_rgb(20, 20, 26)
    } else if checked {
        ACCENT_CRIMSON
    } else {
        BG_CANVAS
    };

    let track_border = if !enabled {
        BORDER_SUBTLE
    } else if checked {
        ACCENT_CRIMSON_HOVER
    } else {
        BORDER_STRONG
    };

    let knob_color = if !enabled {
        TEXT_MUTED
    } else if checked {
        Color32::WHITE
    } else {
        TEXT_SECONDARY
    };

    let painter = ui.painter();
    painter.rect_filled(rect, CornerRadius::same(12), track_bg);
    painter.rect_stroke(
        rect,
        CornerRadius::same(12),
        Stroke::new(1.0, track_border),
        StrokeKind::Inside,
    );

    let radius = 8.5;
    let x = egui::lerp((rect.left() + 12.0)..=(rect.right() - 12.0), t);
    painter.circle_filled(Pos2::new(x, rect.center().y), radius, knob_color);

    if enabled && response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }

    response
}

pub fn tactical_button(
    ui: &mut egui::Ui,
    label: &str,
    primary: bool,
    enabled: bool,
    width: f32,
    height: f32,
) -> egui::Response {
    let sense = if enabled { Sense::click() } else { Sense::hover() };
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, height), sense);

    let bg = if !enabled {
        Color32::from_rgb(22, 22, 28)
    } else if primary {
        if response.hovered() {
            ACCENT_CRIMSON_HOVER
        } else {
            ACCENT_CRIMSON
        }
    } else if response.hovered() {
        BG_SURFACE_HOVER
    } else {
        BG_SURFACE_ELEVATED
    };

    let border = if !enabled {
        BORDER_SUBTLE
    } else if primary {
        Color32::from_rgba_premultiplied(255, 255, 255, 36)
    } else if response.hovered() {
        BORDER_STRONG
    } else {
        BORDER_SUBTLE
    };

    let fg = if !enabled {
        TEXT_MUTED
    } else if primary {
        Color32::WHITE
    } else {
        TEXT_PRIMARY
    };

    let painter = ui.painter();
    painter.rect_filled(rect, CornerRadius::same(8), bg);
    painter.rect_stroke(
        rect,
        CornerRadius::same(8),
        Stroke::new(1.0, border),
        StrokeKind::Inside,
    );
    painter.text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        label,
        FontId::proportional(13.0),
        fg,
    );

    if enabled && response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }

    response
}

pub fn draw_status_dot(painter: &egui::Painter, center: Pos2, connected: bool) {
    let color = if connected {
        STATUS_CONNECTED
    } else {
        ACCENT_CRIMSON
    };
    painter.circle_filled(center, 4.5, color);
}

pub fn paint_card_frame(painter: &egui::Painter, rect: Rect, border: Color32, fill: Color32) {
    painter.rect_filled(rect, CornerRadius::same(10), fill);
    painter.rect_stroke(
        rect,
        CornerRadius::same(10),
        Stroke::new(1.0, border),
        StrokeKind::Inside,
    );
}

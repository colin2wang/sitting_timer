use eframe::egui;

use crate::core::settings::ThemeMode;

pub fn apply_theme(ctx: &egui::Context, mode: ThemeMode) {
    let mut style = (*ctx.style()).clone();
    let mut visuals = match mode {
        ThemeMode::Dark => egui::Visuals::dark(),
        ThemeMode::Light => egui::Visuals::light(),
    };

    match mode {
        ThemeMode::Dark => {
            visuals.override_text_color = Some(egui::Color32::from_rgb(200, 200, 210));
            visuals.widgets.noninteractive.bg_fill = egui::Color32::from_rgb(30, 32, 44);
            visuals.widgets.inactive.bg_fill = egui::Color32::from_rgb(40, 42, 58);
            visuals.widgets.hovered.bg_fill = egui::Color32::from_rgb(55, 58, 78);
            visuals.widgets.active.bg_fill = egui::Color32::from_rgb(70, 73, 98);
            visuals.widgets.noninteractive.bg_stroke =
                egui::Stroke::new(1.0, egui::Color32::from_rgb(55, 58, 78));
            visuals.widgets.inactive.bg_stroke =
                egui::Stroke::new(1.0, egui::Color32::from_rgb(60, 63, 83));
            visuals.widgets.noninteractive.fg_stroke =
                egui::Stroke::new(1.0, egui::Color32::from_rgb(160, 162, 175));
            visuals.widgets.inactive.fg_stroke =
                egui::Stroke::new(1.0, egui::Color32::from_rgb(180, 182, 195));
            visuals.window_fill = egui::Color32::from_rgb(25, 27, 37);
            visuals.window_stroke = egui::Stroke::new(1.0, egui::Color32::from_rgb(50, 52, 68));
            visuals.extreme_bg_color = egui::Color32::from_rgb(18, 20, 30);
            visuals.faint_bg_color = egui::Color32::from_rgb(35, 37, 50);
            visuals.selection.bg_fill = egui::Color32::from_rgb(60, 100, 160);
            visuals.selection.stroke =
                egui::Stroke::new(1.0, egui::Color32::from_rgb(100, 150, 220));
        }
        ThemeMode::Light => {
            visuals.override_text_color = Some(egui::Color32::from_rgb(30, 30, 35));
            visuals.widgets.noninteractive.bg_fill = egui::Color32::from_rgb(245, 245, 248);
            visuals.widgets.inactive.bg_fill = egui::Color32::from_rgb(235, 235, 240);
            visuals.widgets.hovered.bg_fill = egui::Color32::from_rgb(220, 220, 228);
            visuals.widgets.active.bg_fill = egui::Color32::from_rgb(200, 200, 210);
            visuals.widgets.noninteractive.bg_stroke =
                egui::Stroke::new(1.0, egui::Color32::from_rgb(210, 210, 218));
            visuals.widgets.inactive.bg_stroke =
                egui::Stroke::new(1.0, egui::Color32::from_rgb(200, 200, 210));
            visuals.widgets.noninteractive.fg_stroke =
                egui::Stroke::new(1.0, egui::Color32::from_rgb(80, 82, 90));
            visuals.widgets.inactive.fg_stroke =
                egui::Stroke::new(1.0, egui::Color32::from_rgb(50, 52, 60));
            visuals.window_fill = egui::Color32::from_rgb(250, 250, 253);
            visuals.window_stroke = egui::Stroke::new(1.0, egui::Color32::from_rgb(200, 200, 210));
            visuals.extreme_bg_color = egui::Color32::from_rgb(255, 255, 255);
            visuals.faint_bg_color = egui::Color32::from_rgb(240, 240, 245);
            visuals.selection.bg_fill = egui::Color32::from_rgb(80, 140, 200);
            visuals.selection.stroke =
                egui::Stroke::new(1.0, egui::Color32::from_rgb(50, 110, 180));
        }
    }

    visuals.striped = false;
    visuals.slider_trailing_fill = true;
    style.visuals = visuals;
    style.spacing.item_spacing = egui::vec2(8.0, 6.0);
    style.spacing.button_padding = egui::vec2(12.0, 6.0);
    ctx.set_style(style);
}

// --- Theme-aware color helpers ---

pub fn ring_bg(mode: ThemeMode) -> egui::Color32 {
    match mode {
        ThemeMode::Dark => egui::Color32::from_rgb(50, 52, 68),
        ThemeMode::Light => egui::Color32::from_rgb(210, 212, 220),
    }
}

pub fn ring_text(mode: ThemeMode) -> egui::Color32 {
    match mode {
        ThemeMode::Dark => egui::Color32::from_rgb(230, 232, 240),
        ThemeMode::Light => egui::Color32::from_rgb(20, 22, 30),
    }
}

pub fn text_dim(mode: ThemeMode) -> egui::Color32 {
    match mode {
        ThemeMode::Dark => egui::Color32::from_rgb(130, 132, 145),
        ThemeMode::Light => egui::Color32::from_rgb(100, 102, 115),
    }
}

pub const SIT_COLOR: egui::Color32 = egui::Color32::from_rgb(0, 180, 180);
pub const STAND_COLOR: egui::Color32 = egui::Color32::from_rgb(60, 160, 80);

// Custom toggle switch widget
pub fn switch(ui: &mut egui::Ui, on: &mut bool, mode: ThemeMode) -> egui::Response {
    let desired_size = egui::vec2(40.0, 20.0);
    let (rect, response) = ui.allocate_exact_size(desired_size, egui::Sense::click());

    if response.clicked() {
        *on = !*on;
    }

    if ui.is_rect_visible(rect) {
        let rounding = 10.0;

        // Track background
        let track_color = if *on {
            egui::Color32::from_rgb(0, 160, 160)
        } else {
            match mode {
                ThemeMode::Dark => egui::Color32::from_rgb(60, 62, 75),
                ThemeMode::Light => egui::Color32::from_rgb(180, 182, 192),
            }
        };

        ui.painter().rect_filled(rect, rounding, track_color);

        // Knob
        let knob_radius = 8.0;
        let knob_center = if *on {
            egui::pos2(rect.right() - knob_radius - 2.0, rect.center().y)
        } else {
            egui::pos2(rect.left() + knob_radius + 2.0, rect.center().y)
        };

        let knob_color = egui::Color32::WHITE;
        ui.painter()
            .circle_filled(knob_center, knob_radius, knob_color);
    }

    response
}

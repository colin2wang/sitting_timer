use eframe::egui;

use crate::core::settings::{Phase, ThemeMode};
use crate::core::timer::{Timer, TimerState};
use crate::i18n;
use crate::theme;

pub fn show(
    ui: &mut egui::Ui,
    timer: &mut Timer,
    adjust_amount: &mut u32,
    mode: ThemeMode,
) -> TimerAction {
    let mut action = TimerAction::None;

    ui.add_space(4.0);

    ui.vertical_centered(|ui| {
        ui.add_space(8.0);

        // Circular progress ring
        let available_width = ui.available_width();
        let radius = 120.0_f32.min(available_width * 0.35);

        let (response, painter) = ui.allocate_painter(
            egui::vec2(available_width, radius * 2.0 + 20.0),
            egui::Sense::hover(),
        );

        let center = response.rect.center();

        // Draw circular progress ring
        let progress = if timer.state == TimerState::Idle {
            0.0
        } else {
            1.0 - timer.progress()
        };
        draw_progress_ring(&painter, center, radius, progress, timer.phase, mode);

        // Timer text inside ring
        let time_text = timer.format_remaining();
        let phase_text = match timer.state {
            TimerState::Idle => match timer.phase {
                Phase::Sit => i18n::t("ready_to_sit"),
                Phase::Stand => i18n::t("ready_to_stand"),
            },
            TimerState::Running => match timer.phase {
                Phase::Sit => i18n::t("currently_sitting"),
                Phase::Stand => i18n::t("currently_standing"),
            },
            TimerState::Paused => i18n::t("paused"),
        };

        painter.text(
            center + egui::vec2(0.0, -12.0),
            egui::Align2::CENTER_CENTER,
            time_text,
            egui::FontId::proportional(36.0),
            theme::ring_text(mode),
        );
        painter.text(
            center + egui::vec2(0.0, 28.0),
            egui::Align2::CENTER_CENTER,
            &phase_text,
            egui::FontId::proportional(14.0),
            theme::text_dim(mode),
        );

        ui.add_space(16.0);

        // Control buttons
        let btn_width = (available_width - 40.0).min(280.0) / 3.0 - 6.0;
        let btn_height = 36.0;

        ui.horizontal(|ui| {
            let total_w = btn_width * 3.0 + 12.0;
            let left_pad = ((available_width - total_w) / 2.0).max(0.0);
            ui.add_space(left_pad);

            let (pause_text, skip_text) = match timer.state {
                TimerState::Running => match timer.phase {
                    Phase::Sit => (i18n::t("pause"), i18n::t("skip_sitting")),
                    Phase::Stand => (i18n::t("pause"), i18n::t("skip_standing")),
                },
                TimerState::Paused => (i18n::t("resume"), i18n::t("skip_sitting")),
                TimerState::Idle => (i18n::t("start"), i18n::t("skip_sitting")),
            };

            let pause_btn = egui::Button::new(egui::RichText::new(&pause_text).size(14.0))
                .min_size(egui::vec2(btn_width, btn_height));
            if ui.add(pause_btn).clicked() {
                action = match timer.state {
                    TimerState::Running => TimerAction::Pause,
                    TimerState::Paused => TimerAction::Resume,
                    TimerState::Idle => TimerAction::Start,
                };
            }

            let skip_btn = egui::Button::new(egui::RichText::new(&skip_text).size(14.0))
                .min_size(egui::vec2(btn_width, btn_height));
            if ui.add(skip_btn).clicked() {
                action = TimerAction::Skip;
            }

            let reset_btn =
                egui::Button::new(egui::RichText::new(i18n::t("reset")).size(14.0))
                    .min_size(egui::vec2(btn_width, btn_height));
            if ui.add(reset_btn).clicked() {
                action = TimerAction::Reset;
            }
        });

        ui.add_space(12.0);

        // Adjust minutes row
        if timer.state != TimerState::Idle {
            ui.horizontal(|ui| {
                let total_w = 200.0;
                let left_pad = ((available_width - total_w) / 2.0).max(0.0);
                ui.add_space(left_pad);

                ui.label(
                    egui::RichText::new(i18n::t("adjust_minutes"))
                        .size(12.0)
                        .color(theme::text_dim(mode)),
                );

                ui.add(
                    egui::DragValue::new(adjust_amount)
                        .speed(1)
                        .range(1..=30)
                        .suffix(format!(" {}", i18n::t("min"))),
                );

                let minus_btn = egui::Button::new(egui::RichText::new("-").size(16.0))
                    .min_size(egui::vec2(28.0, 26.0));
                if ui.add(minus_btn).clicked() {
                    action = TimerAction::Adjust(-(*adjust_amount as i64) * 60);
                }

                let plus_btn = egui::Button::new(egui::RichText::new("+").size(16.0))
                    .min_size(egui::vec2(28.0, 26.0));
                if ui.add(plus_btn).clicked() {
                    action = TimerAction::Adjust(*adjust_amount as i64 * 60);
                }
            });
        }

        ui.add_space(8.0);

        // Subtitle
        ui.label(
            egui::RichText::new(i18n::t("sit_stand_hint"))
                .size(11.0)
                .color(theme::text_dim(mode)),
        );

        ui.add_space(4.0);
    });

    action
}

pub enum TimerAction {
    None,
    Start,
    Pause,
    Resume,
    Skip,
    Reset,
    Adjust(i64),
}

fn draw_progress_ring(
    painter: &egui::Painter,
    center: egui::Pos2,
    radius: f32,
    progress: f32,
    phase: Phase,
    mode: ThemeMode,
) {
    let ring_width = 8.0;
    let num_segments = 120;

    // Background ring
    let bg_color = theme::ring_bg(mode);
    for i in 0..num_segments {
        let angle1 = (i as f32 / num_segments as f32) * std::f32::consts::TAU
            - std::f32::consts::FRAC_PI_2;
        let angle2 = ((i + 1) as f32 / num_segments as f32) * std::f32::consts::TAU
            - std::f32::consts::FRAC_PI_2;
        let p1 = center + egui::vec2(angle1.cos(), angle1.sin()) * radius;
        let p2 = center + egui::vec2(angle2.cos(), angle2.sin()) * radius;
        painter.line_segment([p1, p2], egui::Stroke::new(ring_width, bg_color));
    }

    // Progress arc
    let color = match phase {
        Phase::Sit => theme::SIT_COLOR,
        Phase::Stand => theme::STAND_COLOR,
    };
    let progress_segments = (progress * num_segments as f32) as usize;
    for i in 0..progress_segments {
        let angle1 = (i as f32 / num_segments as f32) * std::f32::consts::TAU
            - std::f32::consts::FRAC_PI_2;
        let angle2 = ((i + 1) as f32 / num_segments as f32) * std::f32::consts::TAU
            - std::f32::consts::FRAC_PI_2;
        let p1 = center + egui::vec2(angle1.cos(), angle1.sin()) * radius;
        let p2 = center + egui::vec2(angle2.cos(), angle2.sin()) * radius;
        painter.line_segment([p1, p2], egui::Stroke::new(ring_width, color));
    }

    // Glow effect on the leading edge
    if progress > 0.0 && progress < 1.0 {
        let angle = progress * std::f32::consts::TAU - std::f32::consts::FRAC_PI_2;
        let tip = center + egui::vec2(angle.cos(), angle.sin()) * radius;
        painter.circle_filled(tip, ring_width * 0.8, color);
    }
}

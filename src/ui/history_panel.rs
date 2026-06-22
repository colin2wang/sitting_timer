use eframe::egui;

use crate::core::history::History;
use crate::core::settings::ThemeMode;
use crate::i18n;
use crate::theme;

pub fn show_popup(ctx: &egui::Context, history: &mut History, mode: ThemeMode, open: &mut bool) {
    if !*open {
        return;
    }

    egui::Window::new(i18n::t("history"))
        .open(open)
        .resizable(true)
        .default_width(420.0)
        .default_height(320.0)
        .collapsible(false)
        .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
        .show(ctx, |ui| {
            ui.add_space(4.0);

            // Header with clear button
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new(i18n::t("history_48h"))
                        .size(11.0)
                        .color(theme::text_dim(mode)),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button(i18n::t("clear_all")).clicked() {
                        history.clear();
                        history.save();
                    }
                });
            });

            ui.add_space(4.0);
            ui.separator();
            ui.add_space(4.0);

            // History entries - scrollable, latest on top
            egui::ScrollArea::vertical()
                .max_height(240.0)
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    if history.entries.is_empty() {
                        ui.vertical_centered(|ui| {
                            ui.add_space(40.0);
                            ui.label(
                                egui::RichText::new(i18n::t("no_history"))
                                    .size(13.0)
                                    .color(theme::text_dim(mode)),
                            );
                        });
                    } else {
                        for entry in history.entries.iter().rev() {
                            ui.group(|ui| {
                                ui.set_min_width(ui.available_width());
                                ui.horizontal(|ui| {
                                    ui.label(
                                        egui::RichText::new(entry.event.label()).size(13.0),
                                    );
                                    ui.with_layout(
                                        egui::Layout::right_to_left(egui::Align::Center),
                                        |ui| {
                                            ui.label(
                                                egui::RichText::new(
                                                    entry
                                                        .timestamp
                                                        .format("%Y-%m-%d %H:%M:%S")
                                                        .to_string(),
                                                )
                                                .size(11.0)
                                                .color(theme::text_dim(mode)),
                                            );
                                        },
                                    );
                                });
                            });
                            ui.add_space(2.0);
                        }
                    }
                });
        });
}

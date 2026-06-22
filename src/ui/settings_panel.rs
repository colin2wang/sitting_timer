use eframe::egui;

use crate::core::settings::{Phase, Settings, ThemeMode};
use crate::i18n;
use crate::theme;

pub struct SettingsPanelState {
    pub expanded: bool,
    pub lang: crate::i18n::Language,
}

impl Default for SettingsPanelState {
    fn default() -> Self {
        Self {
            expanded: true,
            lang: crate::i18n::Language::En,
        }
    }
}

pub fn show(
    ui: &mut egui::Ui,
    settings: &mut Settings,
    state: &mut SettingsPanelState,
) -> SettingsAction {
    let mut action = SettingsAction::None;
    let mode = settings.theme_mode;

    ui.add_space(4.0);

    // Header with collapse toggle
    ui.horizontal(|ui| {
        ui.heading(
            egui::RichText::new(i18n::t("settings_history"))
                .size(16.0)
                .color(egui::Color32::WHITE),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let arrow = if state.expanded { "\u{25B2}" } else { "\u{25BC}" };
            if ui
                .small_button(arrow)
                .on_hover_text(i18n::t("click_collapse"))
                .clicked()
            {
                state.expanded = !state.expanded;
            }
            ui.label(
                egui::RichText::new(i18n::t("click_collapse"))
                    .size(11.0)
                    .color(theme::text_dim(mode)),
            );
        });
    });

    if !state.expanded {
        return action;
    }

    ui.add_space(8.0);

    // SETTINGS section
    ui.label(
        egui::RichText::new(i18n::t("settings"))
            .size(11.0)
            .color(theme::text_dim(mode)),
    );
    ui.add_space(4.0);

    // Row 1: Sit duration, Stand duration, Starting phase
    ui.columns(3, |cols| {
        cols[0].group(|ui| {
            ui.label(i18n::t("sit_duration"));
            ui.add(
                egui::DragValue::new(&mut settings.sit_duration_min)
                    .speed(1)
                    .range(1..=180)
                    .suffix(format!(" {}", i18n::t("min"))),
            );
        });

        cols[1].group(|ui| {
            ui.label(i18n::t("stand_duration"));
            ui.add(
                egui::DragValue::new(&mut settings.stand_duration_min)
                    .speed(1)
                    .range(1..=180)
                    .suffix(format!(" {}", i18n::t("min"))),
            );
        });

        cols[2].group(|ui| {
            ui.label(i18n::t("starting_phase"));
            let prev = settings.starting_phase;
            egui::ComboBox::from_id_salt("starting_phase")
                .selected_text(settings.starting_phase.label())
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut settings.starting_phase, Phase::Sit, "Sit");
                    ui.selectable_value(&mut settings.starting_phase, Phase::Stand, "Stand");
                });
            if settings.starting_phase != prev {
                action = SettingsAction::PhaseChanged;
            }
        });
    });

    ui.add_space(8.0);

    // Row 2: Theme, Sound volume, Sound toggle
    ui.columns(3, |cols| {
        cols[0].group(|ui| {
            ui.label(i18n::t("theme"));
            let prev_theme = settings.theme_mode;
            egui::ComboBox::from_id_salt("theme_selector")
                .selected_text(match settings.theme_mode {
                    ThemeMode::Light => i18n::t("theme_light"),
                    ThemeMode::Dark => i18n::t("theme_dark"),
                })
                .show_ui(ui, |ui| {
                    ui.selectable_value(
                        &mut settings.theme_mode,
                        ThemeMode::Light,
                        i18n::t("theme_light"),
                    );
                    ui.selectable_value(
                        &mut settings.theme_mode,
                        ThemeMode::Dark,
                        i18n::t("theme_dark"),
                    );
                });
            if settings.theme_mode != prev_theme {
                action = SettingsAction::ThemeChanged(settings.theme_mode);
            }
        });

        cols[1].group(|ui| {
            ui.label(i18n::t("sound_volume"));
            ui.add(
                egui::Slider::new(&mut settings.sound_volume, 0.0..=1.0).show_value(false),
            );
            ui.label(format!("{:.0}%", settings.sound_volume * 100.0));
        });

        cols[2].group(|ui| {
            ui.label(i18n::t("sound"));
            theme::switch(ui, &mut settings.sound_enabled, mode);
            ui.label(
                egui::RichText::new(i18n::t("sound_desc"))
                    .size(11.0)
                    .color(theme::text_dim(mode)),
            );
        });
    });

    ui.add_space(8.0);

    // Row 3: Auto start, Record history, Recovery mode
    ui.columns(3, |cols| {
        cols[0].group(|ui| {
            ui.label(i18n::t("auto_start"));
            theme::switch(ui, &mut settings.auto_start, mode);
            ui.label(
                egui::RichText::new(i18n::t("auto_start_desc"))
                    .size(11.0)
                    .color(theme::text_dim(mode)),
            );
        });

        cols[1].group(|ui| {
            ui.label(i18n::t("record_history"));
            theme::switch(ui, &mut settings.record_history, mode);
            ui.label(
                egui::RichText::new(i18n::t("record_history_desc"))
                    .size(11.0)
                    .color(theme::text_dim(mode)),
            );
        });

        cols[2].group(|ui| {
            ui.label(i18n::t("recovery_mode"));
            theme::switch(ui, &mut settings.recovery_mode, mode);
            ui.label(
                egui::RichText::new(i18n::t("recovery_mode_desc"))
                    .size(11.0)
                    .color(theme::text_dim(mode)),
            );
        });
    });

    ui.add_space(8.0);

    // Row 4: Recovery window
    ui.columns(3, |cols| {
        cols[0].group(|ui| {
            ui.label(i18n::t("recovery_window"));
            ui.add(
                egui::DragValue::new(&mut settings.recovery_window_min)
                    .speed(1)
                    .range(1..=60)
                    .suffix(format!(" {}", i18n::t("min"))),
            );
            ui.label(
                egui::RichText::new(i18n::t("recovery_window_desc"))
                    .size(11.0)
                    .color(theme::text_dim(mode)),
            );
        });
    });

    ui.add_space(12.0);

    // Language selector + History button
    ui.horizontal(|ui| {
        ui.label(
            egui::RichText::new(i18n::t("language"))
                .size(12.0)
                .color(theme::text_dim(mode)),
        );
        let prev_lang = state.lang;
        egui::ComboBox::from_id_salt("lang_selector")
            .selected_text(match state.lang {
                crate::i18n::Language::En => "English",
                crate::i18n::Language::Zh => "\u{4E2D}\u{6587}",
            })
            .show_ui(ui, |ui| {
                ui.selectable_value(&mut state.lang, crate::i18n::Language::En, "English");
                ui.selectable_value(
                    &mut state.lang,
                    crate::i18n::Language::Zh,
                    "\u{4E2D}\u{6587}",
                );
            });
        if state.lang != prev_lang {
            action = SettingsAction::LanguageChanged(state.lang);
        }

        ui.separator();

        if ui.button(i18n::t("test_sound")).clicked() {
            action = SettingsAction::TestSound;
        }

        if ui.button(i18n::t("view_history")).clicked() {
            action = SettingsAction::ShowHistory;
        }
    });

    action
}

pub enum SettingsAction {
    None,
    PhaseChanged,
    ThemeChanged(ThemeMode),
    LanguageChanged(crate::i18n::Language),
    TestSound,
    ShowHistory,
}

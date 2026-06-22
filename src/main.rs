#![windows_subsystem = "windows"]

mod core;
mod theme;
mod ui;
mod i18n;
mod font;

use eframe::egui::{self, ViewportCommand};
use std::time::Duration;

use core::history::{History, HistoryEvent};
use core::settings::{Phase, Settings};
use core::timer::{Timer, TimerState};
use ui::settings_panel::{SettingsAction, SettingsPanelState};
use ui::timer_panel::TimerAction;

fn load_icon() -> egui::IconData {
    let icon_bytes = include_bytes!("..\\resources\\sitting_timer.ico");
    let image = image::load(std::io::Cursor::new(icon_bytes), image::ImageFormat::Ico)
        .expect("Failed to load icon")
        .into_rgba8();
    let (width, height) = image.dimensions();
    egui::IconData {
        width,
        height,
        rgba: image.into_raw(),
    }
}

fn main() -> Result<(), eframe::Error> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([780.0, 850.0])
            .with_min_inner_size([600.0, 450.0])
            .with_resizable(true)
            .with_icon(load_icon()),
        ..Default::default()
    };

    eframe::run_native(
        "Sitting Timer",
        options,
        Box::new(|cc| {
            font::load_fonts(&cc.egui_ctx);
            let settings = Settings::load();
            theme::apply_theme(&cc.egui_ctx, settings.theme_mode);
            Ok(Box::new(TimerApp::new(&cc.egui_ctx, settings)))
        }),
    )
}

struct TimerApp {
    settings: Settings,
    timer: Timer,
    history: History,
    settings_panel: SettingsPanelState,
    adjust_amount: u32,
    show_history: bool,
    prev_expanded: bool,
}

impl TimerApp {
    fn new(ctx: &egui::Context, settings: Settings) -> Self {
        let mut history = History::load();
        history.prune_48h();

        let timer = Timer::default();

        ctx.request_repaint();

        Self {
            settings,
            timer,
            history,
            settings_panel: SettingsPanelState::default(),
            adjust_amount: 5,
            show_history: false,
            prev_expanded: true,
        }
    }

    fn start_phase(&mut self, phase: Phase) {
        let duration = match phase {
            Phase::Sit => Duration::from_secs(self.settings.sit_duration_min as u64 * 60),
            Phase::Stand => Duration::from_secs(self.settings.stand_duration_min as u64 * 60),
        };
        if duration.is_zero() {
            return;
        }
        self.timer.start(phase, duration);

        if self.settings.record_history {
            self.history.add(HistoryEvent::SessionStarted);
            self.history.save();
        }
    }
}

impl eframe::App for TimerApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Update timer
        if self.timer.state == TimerState::Running {
            if let Some(completed_phase) = self.timer.update() {
                if self.settings.record_history {
                    self.history
                        .add(HistoryEvent::PhaseCompleted { phase: completed_phase });
                    let _ = self.history.save();
                }

                if self.settings.auto_start {
                    let next_phase = completed_phase.opposite();
                    self.start_phase(next_phase);
                }
            }
            ctx.request_repaint();
        }

        let current_theme = self.settings.theme_mode;

        // Check if settings panel expanded state changed and request resize
        let expanded = self.settings_panel.expanded;
        if expanded != self.prev_expanded {
            self.prev_expanded = expanded;
            // Use fixed heights: timer panel ~350, collapsed header ~60, expanded ~500
            let height = if expanded { 820.0 } else { 440.0 };
            let current_width = ctx.content_rect().width().max(600.0);
            ctx.send_viewport_cmd(ViewportCommand::InnerSize(egui::vec2(
                current_width,
                height,
            )));
        }

        // Main panel
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.set_min_width(ui.available_width());

            // Timer panel
            let timer_action =
                ui::timer_panel::show(ui, &mut self.timer, &mut self.adjust_amount, current_theme);
            match timer_action {
                TimerAction::Start => {
                    self.start_phase(self.timer.phase);
                }
                TimerAction::Pause => {
                    self.timer.pause();
                }
                TimerAction::Resume => {
                    self.timer.resume();
                }
                TimerAction::Skip => {
                    let phase = self.timer.phase;
                    self.timer.skip();
                    if self.settings.record_history {
                        self.history.add(HistoryEvent::PhaseSkipped { phase });
                        self.history.save();
                    }
                    if self.settings.auto_start {
                        self.start_phase(phase.opposite());
                    } else {
                        self.timer.phase = phase.opposite();
                    }
                }
                TimerAction::Reset => {
                    self.timer.reset();
                }
                TimerAction::Adjust(delta) => {
                    self.timer.adjust(delta);
                }
                TimerAction::None => {}
            }

            ui.separator();

            // Settings panel
            let settings_action =
                ui::settings_panel::show(ui, &mut self.settings, &mut self.settings_panel);
            match settings_action {
                SettingsAction::PhaseChanged => {
                    if self.timer.state == TimerState::Idle {
                        self.timer.phase = self.settings.starting_phase;
                    }
                }
                SettingsAction::ThemeChanged(mode) => {
                    theme::apply_theme(ctx, mode);
                }
                SettingsAction::LanguageChanged(lang) => {
                    i18n::set_language(lang);
                }
                SettingsAction::TestSound => {
                    std::thread::spawn(|| {
                        use std::os::windows::process::CommandExt;
                        const CREATE_NO_WINDOW: u32 = 0x08000000;
                        let _ = std::process::Command::new("powershell")
                            .args(["-Command", "[console]::beep(800,200); [console]::beep(1000,300)"])
                            .creation_flags(CREATE_NO_WINDOW)
                            .output();
                    });
                }
                SettingsAction::ShowHistory => {
                    self.show_history = true;
                }
                SettingsAction::None => {}
            }

            self.settings.save();
        });

        // History popup window
        ui::history_panel::show_popup(ctx, &mut self.history, current_theme, &mut self.show_history);
    }
}

use eframe::egui;
use std::time::{Duration, Instant};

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
            .with_inner_size([420.0, 380.0])
            .with_min_inner_size([360.0, 320.0])
            .with_resizable(true)
            .with_icon(load_icon()),
        ..Default::default()
    };

    eframe::run_native(
        "Sitting Timer",
        options,
        Box::new(|_cc| Ok(Box::new(TimerApp::default()))),
    )
}

struct TimerApp {
    minutes: u32,
    seconds: u32,
    is_loop: bool,

    is_running: bool,
    start_time: Option<Instant>,
    total_duration: Duration,
    elapsed: Duration,

    show_alert: bool,
}

impl Default for TimerApp {
    fn default() -> Self {
        Self {
            minutes: 25,
            seconds: 0,
            is_loop: true,
            is_running: false,
            start_time: None,
            total_duration: Duration::from_secs(25 * 60),
            elapsed: Duration::ZERO,
            show_alert: false,
        }
    }
}

impl TimerApp {
    fn start_timer(&mut self) {
        self.total_duration = Duration::from_secs(self.minutes as u64 * 60 + self.seconds as u64);
        self.start_time = Some(Instant::now());
        self.elapsed = Duration::ZERO;
        self.is_running = true;
        self.show_alert = false;
    }

    fn stop_timer(&mut self) {
        self.is_running = false;
        self.start_time = None;
    }

    fn reset_timer(&mut self) {
        self.stop_timer();
        self.elapsed = Duration::ZERO;
        self.show_alert = false;
    }

    fn update_elapsed(&mut self) {
        if let Some(start) = self.start_time {
            self.elapsed = start.elapsed();
            if self.elapsed >= self.total_duration {
                self.is_running = false;
                self.show_alert = true;
                self.start_time = None;
            }
        }
    }

    fn format_time(&self, duration: Duration) -> String {
        let total_secs = duration.as_secs();
        let mins = total_secs / 60;
        let secs = total_secs % 60;
        format!("{:02}:{:02}", mins, secs)
    }

    fn remaining_time(&self) -> Duration {
        if self.elapsed >= self.total_duration {
            Duration::ZERO
        } else {
            self.total_duration - self.elapsed
        }
    }
}

impl eframe::App for TimerApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if self.is_running {
            self.update_elapsed();
            ctx.request_repaint();
        }

        if self.show_alert {
            egui::Window::new("Time's Up!")
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
                .show(ctx, |ui| {
                    ui.vertical_centered(|ui| {
                        ui.add_space(8.0);
                        ui.heading("Time to get up and move!");
                        ui.add_space(12.0);
                        ui.label("Sitting for too long is bad for your health.");
                        ui.label("Stand up, walk around, and stretch!");
                        ui.add_space(16.0);
                        if ui.button("Got it").clicked() {
                            self.show_alert = false;
                            if self.is_loop {
                                self.start_timer();
                            }
                        }
                    });
                });
        }

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.vertical_centered(|ui| {
                ui.add_space(12.0);
                ui.heading("Sitting Timer");
                ui.add_space(16.0);

                egui::Frame::group(ui.style()).show(ui, |ui| {
                    ui.set_min_width(ui.available_width());
                    ui.add_enabled_ui(!self.is_running, |ui| {
                        ui.horizontal(|ui| {
                            ui.label("Countdown:");
                            ui.add(egui::DragValue::new(&mut self.minutes)
                                .speed(1)
                                .range(0..=180)
                                .suffix(" min"));
                            ui.add(egui::DragValue::new(&mut self.seconds)
                                .speed(1)
                                .range(0..=59)
                                .suffix(" sec"));
                        });
                        ui.horizontal(|ui| {
                            ui.label("Mode:");
                            ui.radio_value(&mut self.is_loop, true, "Loop");
                            ui.radio_value(&mut self.is_loop, false, "Once");
                        });
                    });
                });

                ui.add_space(12.0);

                egui::Frame::group(ui.style()).show(ui, |ui| {
                    ui.set_min_width(ui.available_width());
                    ui.vertical_centered(|ui| {
                        ui.add_space(8.0);
                        if self.is_running {
                            ui.small("Remaining");
                            let remaining = self.format_time(self.remaining_time());
                            ui.heading(
                                egui::RichText::new(remaining)
                                    .size(48.0)
                                    .color(egui::Color32::from_rgb(70, 130, 180)),
                            );
                        } else {
                            ui.small("Set time");
                            let total = self.format_time(Duration::from_secs(
                                self.minutes as u64 * 60 + self.seconds as u64,
                            ));
                            ui.heading(
                                egui::RichText::new(total)
                                    .size(48.0)
                                    .color(egui::Color32::GRAY),
                            );
                        }
                        ui.add_space(4.0);
                    });
                });

                ui.add_space(16.0);

                ui.horizontal(|ui| {
                    let available = ui.available_width();
                    let btn_width = 100.0;
                    let total = btn_width * 2.0 + 16.0;
                    let left_pad = ((available - total) / 2.0).max(0.0);
                    ui.add_space(left_pad);

                    if !self.is_running {
                        if ui.add_sized(
                            egui::vec2(btn_width, 36.0),
                            egui::Button::new(egui::RichText::new("Start").size(16.0)),
                        ).clicked() {
                            self.start_timer();
                        }
                    } else {
                        if ui.add_sized(
                            egui::vec2(btn_width, 36.0),
                            egui::Button::new(egui::RichText::new("Pause").size(16.0)),
                        ).clicked() {
                            self.stop_timer();
                        }
                    }

                    ui.add_space(16.0);

                    if ui.add_sized(
                        egui::vec2(btn_width, 36.0),
                        egui::Button::new(egui::RichText::new("Reset").size(16.0)),
                    ).clicked() {
                        self.reset_timer();
                    }
                });
            });
        });
    }
}

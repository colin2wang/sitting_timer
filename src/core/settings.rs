use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Phase {
    Sit,
    Stand,
}

impl Phase {
    pub fn label(&self) -> &'static str {
        match self {
            Phase::Sit => "Sit",
            Phase::Stand => "Stand",
        }
    }

    pub fn opposite(&self) -> Phase {
        match self {
            Phase::Sit => Phase::Stand,
            Phase::Stand => Phase::Sit,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ThemeMode {
    Light,
    Dark,
}

impl Default for ThemeMode {
    fn default() -> Self {
        ThemeMode::Light
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Settings {
    pub sit_duration_min: u32,
    pub stand_duration_min: u32,
    pub starting_phase: Phase,
    pub theme_mode: ThemeMode,
    pub sound_volume: f32,
    pub sound_enabled: bool,
    pub auto_start: bool,
    pub record_history: bool,
    pub recovery_mode: bool,
    pub recovery_window_min: u32,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            sit_duration_min: 45,
            stand_duration_min: 30,
            starting_phase: Phase::Sit,
            theme_mode: ThemeMode::Light,
            sound_volume: 1.0,
            sound_enabled: true,
            auto_start: false,
            record_history: true,
            recovery_mode: true,
            recovery_window_min: 5,
        }
    }
}

fn data_dir() -> PathBuf {
    directories::ProjectDirs::from("com", "SitTimer", "sitting_timer")
        .map(|d| d.data_dir().to_path_buf())
        .unwrap_or_else(|| PathBuf::from("."))
}

fn settings_path() -> PathBuf {
    data_dir().join("settings.json")
}

impl Settings {
    pub fn load() -> Self {
        let path = settings_path();
        fs::read_to_string(&path)
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default()
    }

    pub fn save(&self) {
        let path = settings_path();
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        if let Ok(json) = serde_json::to_string_pretty(self) {
            let _ = fs::write(path, json);
        }
    }
}

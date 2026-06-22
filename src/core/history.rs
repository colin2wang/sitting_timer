use chrono::{DateTime, Local, Duration as ChronoDuration};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

use super::settings::Phase;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HistoryEntry {
    pub timestamp: DateTime<Local>,
    pub event: HistoryEvent,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum HistoryEvent {
    SessionStarted,
    PhaseCompleted { phase: Phase },
    PhaseSkipped { phase: Phase },
}

impl HistoryEvent {
    pub fn label(&self) -> String {
        match self {
            HistoryEvent::SessionStarted => "Session started".to_string(),
            HistoryEvent::PhaseCompleted { phase } => {
                format!("{} completed", phase.label())
            }
            HistoryEvent::PhaseSkipped { phase } => {
                format!("{} skipped", phase.label())
            }
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct History {
    pub entries: Vec<HistoryEntry>,
}

impl Default for History {
    fn default() -> Self {
        Self {
            entries: Vec::new(),
        }
    }
}

fn data_dir() -> PathBuf {
    directories::ProjectDirs::from("com", "SitTimer", "sitting_timer")
        .map(|d| d.data_dir().to_path_buf())
        .unwrap_or_else(|| PathBuf::from("."))
}

fn history_path() -> PathBuf {
    data_dir().join("history.json")
}

impl History {
    pub fn load() -> Self {
        let path = history_path();
        fs::read_to_string(&path)
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default()
    }

    pub fn save(&self) {
        let path = history_path();
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        if let Ok(json) = serde_json::to_string_pretty(self) {
            let _ = fs::write(path, json);
        }
    }

    pub fn add(&mut self, event: HistoryEvent) {
        self.entries.push(HistoryEntry {
            timestamp: Local::now(),
            event,
        });
    }

    pub fn prune_48h(&mut self) {
        let cutoff = Local::now() - ChronoDuration::hours(48);
        self.entries.retain(|e| e.timestamp > cutoff);
    }

    pub fn clear(&mut self) {
        self.entries.clear();
    }
}

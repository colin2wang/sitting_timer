use std::time::{Duration, Instant};

use super::settings::Phase;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimerState {
    Idle,
    Running,
    Paused,
}

pub struct Timer {
    pub state: TimerState,
    pub phase: Phase,
    pub total_duration: Duration,
    pub remaining: Duration,
    start_time: Option<Instant>,
    paused_remaining: Duration,
}

impl Default for Timer {
    fn default() -> Self {
        Self {
            state: TimerState::Idle,
            phase: Phase::Sit,
            total_duration: Duration::from_secs(45 * 60),
            remaining: Duration::from_secs(45 * 60),
            start_time: None,
            paused_remaining: Duration::ZERO,
        }
    }
}

impl Timer {
    pub fn start(&mut self, phase: Phase, duration: Duration) {
        if duration.is_zero() {
            return;
        }
        self.phase = phase;
        self.total_duration = duration;
        self.remaining = duration;
        self.state = TimerState::Running;
        self.start_time = Some(Instant::now());
        self.paused_remaining = duration;
    }

    pub fn pause(&mut self) {
        if self.state == TimerState::Running {
            self.paused_remaining = self.remaining;
            self.state = TimerState::Paused;
            self.start_time = None;
        }
    }

    pub fn resume(&mut self) {
        if self.state == TimerState::Paused && !self.total_duration.is_zero() {
            self.state = TimerState::Running;
            let elapsed = self.total_duration.saturating_sub(self.paused_remaining);
            self.start_time = Some(Instant::now() - elapsed);
        }
    }

    pub fn reset(&mut self) {
        self.state = TimerState::Idle;
        self.remaining = self.total_duration;
        self.start_time = None;
        self.paused_remaining = self.total_duration;
    }

    pub fn skip(&mut self) -> Duration {
        let elapsed = self.total_duration.saturating_sub(self.remaining);
        self.state = TimerState::Idle;
        self.start_time = None;
        elapsed
    }

    pub fn adjust(&mut self, delta_secs: i64) {
        let cur_secs = self.remaining.as_secs() as i64;
        let new_secs = (cur_secs + delta_secs).max(1) as u64;
        let new_duration = Duration::from_secs(new_secs);
        self.remaining = new_duration;
        self.total_duration = new_duration;
        self.paused_remaining = new_duration;
        if self.state == TimerState::Running {
            self.start_time = Some(Instant::now());
        }
    }

    pub fn update(&mut self) -> Option<Phase> {
        if self.state != TimerState::Running {
            return None;
        }
        if self.total_duration.is_zero() {
            self.state = TimerState::Idle;
            let phase = self.phase;
            self.start_time = None;
            return Some(phase);
        }
        if let Some(start) = self.start_time {
            let elapsed = start.elapsed();
            self.remaining = self.total_duration.saturating_sub(elapsed);
            if self.remaining.is_zero() {
                self.state = TimerState::Idle;
                self.start_time = None;
                return Some(self.phase);
            }
        }
        None
    }

    pub fn progress(&self) -> f32 {
        let total = self.total_duration.as_secs();
        if total == 0 {
            return 1.0;
        }
        let remaining = self.remaining.as_secs();
        if remaining >= total {
            0.0
        } else {
            (total - remaining) as f32 / total as f32
        }
    }

    pub fn format_remaining(&self) -> String {
        let total_secs = self.remaining.as_secs();
        let hours = total_secs / 3600;
        let mins = (total_secs % 3600) / 60;
        let secs = total_secs % 60;
        if hours > 0 {
            format!("{:02}:{:02}:{:02}", hours, mins, secs)
        } else {
            format!("{:02}:{:02}", mins, secs)
        }
    }
}

use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Language {
    En,
    Zh,
}

pub struct I18n {
    strings: HashMap<&'static str, &'static str>,
}

impl I18n {
    pub fn new(lang: Language) -> Self {
        let strings = match lang {
            Language::En => Self::en_strings(),
            Language::Zh => Self::zh_strings(),
        };
        Self { strings }
    }

    pub fn t(&self, key: &str) -> String {
        self.strings.get(key).unwrap_or(&key).to_string()
    }

    fn en_strings() -> HashMap<&'static str, &'static str> {
        let mut m = HashMap::new();
        // Timer panel
        m.insert("app_title", "SitTimer.com");
        m.insert("ready_to_sit", "Ready to Sit");
        m.insert("ready_to_stand", "Ready to Stand");
        m.insert("currently_sitting", "Currently Sitting");
        m.insert("currently_standing", "Currently Standing");
        m.insert("paused", "Paused");
        m.insert("start", "Start");
        m.insert("pause", "Pause");
        m.insert("resume", "Resume");
        m.insert("skip_sitting", "Skip sitting");
        m.insert("skip_standing", "Skip standing");
        m.insert("reset", "Reset");
        m.insert("adjust_minutes", "Adjust minutes");
        m.insert("min", "min");
        m.insert("sit_stand_hint", "A sit/stand timer for healthier desk time.");
        // Settings panel
        m.insert("settings_history", "Settings & history");
        m.insert("click_collapse", "Click to collapse/expand");
        m.insert("settings", "SETTINGS");
        m.insert("sit_duration", "Sit duration (minutes)");
        m.insert("stand_duration", "Stand duration (minutes)");
        m.insert("starting_phase", "Starting phase");
        m.insert("sound_volume", "Sound volume");
        m.insert("sound", "Sound");
        m.insert("sound_desc", "Plays when the timer switches phases.");
        m.insert("auto_start", "Start timer automatically");
        m.insert("auto_start_desc", "Scheduling is only applied when this is enabled. When disabled, nothing auto-starts and you press Play manually.");
        m.insert("record_history", "Record history");
        m.insert("record_history_desc", "Stores the last 48 hours locally.");
        m.insert("recovery_mode", "Recovery mode");
        m.insert("recovery_mode_desc", "Restores the last timer if you reopen soon after leaving.");
        m.insert("recovery_window", "Recovery window (minutes)");
        m.insert("recovery_window_desc", "Reopen within this many minutes to recover.");
        m.insert("language", "Language");
        m.insert("theme", "Theme");
        m.insert("theme_light", "Light");
        m.insert("theme_dark", "Dark");
        m.insert("view_history", "View History");
        m.insert("test_sound", "Test Sound");
        m.insert("history", "History");
        // History panel
        m.insert("history_48h", "48 HOUR HISTORY");
        m.insert("clear_all", "Clear all");
        m.insert("no_history", "No history yet.");
        m.insert("session_started", "Session started");
        m.insert("phase_completed", "{} completed");
        m.insert("phase_skipped", "{} skipped");
        m.insert("audio_hint", "Some browsers block audio until the first user interaction. If needed, click \"Test sound\" once.");
        m
    }

    fn zh_strings() -> HashMap<&'static str, &'static str> {
        let mut m = HashMap::new();
        // Timer panel
        m.insert("app_title", "SitTimer.com");
        m.insert("ready_to_sit", "准备就坐");
        m.insert("ready_to_stand", "准备站立");
        m.insert("currently_sitting", "当前正在就坐");
        m.insert("currently_standing", "当前正在站立");
        m.insert("paused", "已暂停");
        m.insert("start", "开始");
        m.insert("pause", "暂停");
        m.insert("resume", "继续");
        m.insert("skip_sitting", "跳过就坐");
        m.insert("skip_standing", "跳过站立");
        m.insert("reset", "重置");
        m.insert("adjust_minutes", "调整分钟数");
        m.insert("min", "分钟");
        m.insert("sit_stand_hint", "坐站计时器，让桌面时间更健康。");
        // Settings panel
        m.insert("settings_history", "设置与历史");
        m.insert("click_collapse", "点击展开/折叠");
        m.insert("settings", "设置");
        m.insert("sit_duration", "就坐时长（分钟）");
        m.insert("stand_duration", "站立时长（分钟）");
        m.insert("starting_phase", "初始阶段");
        m.insert("sound_volume", "音量");
        m.insert("sound", "声音");
        m.insert("sound_desc", "切换阶段时播放提示音。");
        m.insert("auto_start", "自动开始计时");
        m.insert("auto_start_desc", "仅启用时自动调度。禁用时不会自动启动，需手动点击播放。");
        m.insert("record_history", "记录历史");
        m.insert("record_history_desc", "本地存储最近 48 小时记录。");
        m.insert("recovery_mode", "恢复模式");
        m.insert("recovery_mode_desc", "关闭后短时间内重新打开可恢复上次计时。");
        m.insert("recovery_window", "恢复窗口（分钟）");
        m.insert("recovery_window_desc", "在此时间内重新打开可恢复。");
        m.insert("language", "语言");
        m.insert("theme", "主题");
        m.insert("theme_light", "浅色");
        m.insert("theme_dark", "深色");
        m.insert("view_history", "查看历史");
        m.insert("test_sound", "测试声音");
        m.insert("history", "历史");
        // History panel
        m.insert("history_48h", "48 小时历史");
        m.insert("clear_all", "清除全部");
        m.insert("no_history", "暂无历史记录。");
        m.insert("session_started", "会话开始");
        m.insert("phase_completed", "{} 已完成");
        m.insert("phase_skipped", "{} 已跳过");
        m.insert("audio_hint", "部分浏览器在用户首次交互前会阻止音频播放。如有需要，请点击一次\"测试声音\"。");
        m
    }
}

use std::sync::{Mutex, OnceLock};

static I18N: OnceLock<Mutex<I18n>> = OnceLock::new();

fn with_i18n<R>(f: impl FnOnce(&I18n) -> R) -> R {
    let mutex = I18N.get_or_init(|| Mutex::new(I18n::new(Language::En)));
    let guard = mutex.lock().unwrap();
    f(&guard)
}

pub fn set_language(lang: Language) {
    let new_i18n = I18n::new(lang);
    let mutex = I18N.get_or_init(|| Mutex::new(I18n::new(Language::En)));
    *mutex.lock().unwrap() = new_i18n;
}

pub fn t(key: &str) -> String {
    with_i18n(|i18n| i18n.t(key))
}

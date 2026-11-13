use serde::{Deserialize, Serialize};
use std::{fs, path::PathBuf};

/// Teams shows Away after 5 minutes without input, and lock policies are
/// rarely shorter, so every interval stays below that.
pub const MAX_INTERVAL_SECS: u32 = 290;
pub const MIN_INTERVAL_SECS: u32 = 30;
pub const MINUTES_PER_DAY: u16 = 24 * 60;

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    Scheduled,
    Always,
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
#[serde(rename_all = "lowercase")]
pub enum Pace {
    Steady,
    Random,
}

/// A daily time range in minutes since midnight, `start < end <= 1440`.
#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug)]
pub struct Block {
    pub start: u16,
    pub end: u16,
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
#[serde(default)]
pub struct Schedule {
    /// Monday to Friday.
    pub weekdays: Vec<Block>,
    /// Saturday and Sunday.
    pub weekend: Vec<Block>,
}

impl Default for Schedule {
    fn default() -> Self {
        Self { weekdays: vec![Block { start: 9 * 60, end: 18 * 60 }], weekend: vec![] }
    }
}

impl Schedule {
    /// Blocks for a weekday index where 0 is Monday.
    pub fn for_day(&self, weekday: usize) -> &[Block] {
        if weekday < 5 { &self.weekdays } else { &self.weekend }
    }
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    /// Stay Active on/off; `mode` is kept while off so the tray click restores it.
    pub enabled: bool,
    pub mode: Mode,
    pub schedule: Schedule,
    pub pace: Pace,
    pub steady_secs: u32,
    pub random_min_secs: u32,
    pub random_max_secs: u32,
    pub launch_at_login: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            enabled: false,
            mode: Mode::Always,
            schedule: Schedule::default(),
            pace: Pace::Steady,
            steady_secs: 60,
            random_min_secs: 45,
            random_max_secs: 120,
            launch_at_login: true,
        }
    }
}

impl Settings {
    pub fn sanitize(mut self) -> Self {
        let clamp = |v: u32| v.clamp(MIN_INTERVAL_SECS, MAX_INTERVAL_SECS);
        self.steady_secs = clamp(self.steady_secs);
        self.random_min_secs = clamp(self.random_min_secs);
        self.random_max_secs = clamp(self.random_max_secs).max(self.random_min_secs);
        for day in [&mut self.schedule.weekdays, &mut self.schedule.weekend] {
            day.retain(|b| b.start < b.end && b.end <= MINUTES_PER_DAY);
            day.sort_by_key(|b| b.start);
        }
        self
    }

    pub fn load(path: &PathBuf) -> Self {
        fs::read_to_string(path)
            .ok()
            .and_then(|s| serde_json::from_str::<Settings>(&s).ok())
            .unwrap_or_default()
            .sanitize()
    }

    pub fn save(&self, path: &PathBuf) {
        if let Some(dir) = path.parent() {
            let _ = fs::create_dir_all(dir);
        }
        if let Ok(json) = serde_json::to_string_pretty(self) {
            let _ = fs::write(path, json);
        }
    }
}

use chrono::{Duration, Local, NaiveDate};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, fs, path::PathBuf};

const RETAIN_DAYS: i64 = 7;
const MAX_LOG_ENTRIES: usize = 2000;

#[derive(Serialize, Deserialize, Clone, Default, Debug)]
#[serde(rename_all = "camelCase")]
pub struct DayStats {
    /// Seconds with Keep Awake switched on.
    pub awake_secs: f64,
    /// Seconds Teams was held online while you were away.
    pub online_secs: f64,
    pub nudges: u32,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct LogEntry {
    /// RFC 3339 local timestamp.
    pub at: String,
    pub kind: LogKind,
    pub message: String,
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug)]
#[serde(rename_all = "lowercase")]
pub enum LogKind {
    App,
    Awake,
    Teams,
    Schedule,
    Presence,
}

#[derive(Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Activity {
    days: BTreeMap<NaiveDate, DayStats>,
    log: Vec<LogEntry>,
    #[serde(skip)]
    dirty: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DaySummary {
    pub date: NaiveDate,
    #[serde(flatten)]
    pub stats: DayStats,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ActivityReport {
    /// Oldest first, always `RETAIN_DAYS` entries ending today.
    pub days: Vec<DaySummary>,
    /// Newest first.
    pub log: Vec<LogEntry>,
}

impl Activity {
    pub fn load(path: &PathBuf) -> Self {
        let mut activity: Self = fs::read_to_string(path)
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default();
        activity.prune();
        activity
    }

    pub fn save_if_dirty(&mut self, path: &PathBuf) {
        if !self.dirty {
            return;
        }
        if let Some(dir) = path.parent() {
            let _ = fs::create_dir_all(dir);
        }
        if let Ok(json) = serde_json::to_string(self) {
            let _ = fs::write(path, json);
            self.dirty = false;
        }
    }

    fn prune(&mut self) {
        let cutoff = Local::now() - Duration::days(RETAIN_DAYS);
        self.days.retain(|d, _| *d > cutoff.date_naive());
        let cutoff = cutoff.to_rfc3339();
        self.log.retain(|e| e.at > cutoff);
        if self.log.len() > MAX_LOG_ENTRIES {
            self.log.drain(..self.log.len() - MAX_LOG_ENTRIES);
        }
    }

    pub fn today(&mut self) -> &mut DayStats {
        self.dirty = true;
        self.days.entry(Local::now().date_naive()).or_default()
    }

    pub fn log(&mut self, kind: LogKind, message: impl Into<String>) {
        self.log.push(LogEntry { at: Local::now().to_rfc3339(), kind, message: message.into() });
        self.dirty = true;
        if self.log.len() > MAX_LOG_ENTRIES + 100 {
            self.prune();
        }
    }

    pub fn report(&self) -> ActivityReport {
        let today = Local::now().date_naive();
        let days = (0..RETAIN_DAYS)
            .rev()
            .map(|back| {
                let date = today - Duration::days(back);
                DaySummary { date, stats: self.days.get(&date).cloned().unwrap_or_default() }
            })
            .collect();
        let log = self.log.iter().rev().take(200).cloned().collect();
        ActivityReport { days, log }
    }
}

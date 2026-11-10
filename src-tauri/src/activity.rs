use chrono::{Duration, Local, NaiveDate};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, fs, path::PathBuf};

const RETAIN_DAYS: i64 = 7;

#[derive(Serialize, Deserialize, Clone, Default, Debug)]
#[serde(rename_all = "camelCase")]
pub struct DayStats {
    /// Seconds with Keep Awake switched on.
    pub awake_secs: f64,
    /// Seconds Teams was held online while you were away.
    pub online_secs: f64,
    pub nudges: u32,
}

/// Per-day totals, persisted as JSON.
#[derive(Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Activity {
    days: BTreeMap<NaiveDate, DayStats>,
    #[serde(skip)]
    dirty: bool,
}

impl Activity {
    pub fn load(path: &PathBuf) -> Self {
        let mut activity: Self = fs::read_to_string(path)
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default();
        let cutoff = Local::now().date_naive() - Duration::days(RETAIN_DAYS);
        activity.days.retain(|d, _| *d > cutoff);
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

    pub fn today_mut(&mut self) -> &mut DayStats {
        self.dirty = true;
        self.days.entry(Local::now().date_naive()).or_default()
    }

    pub fn today(&self) -> DayStats {
        self.days.get(&Local::now().date_naive()).cloned().unwrap_or_default()
    }
}

use crate::settings::{Mode, Settings};
use chrono::{DateTime, Datelike, Duration, Local, Timelike};

#[derive(Clone, PartialEq, Debug)]
pub struct ActiveWindow {
    /// "HH:MM" end of the current block; `None` in Always mode.
    pub ends_at: Option<String>,
}

fn weekday_index(now: &DateTime<Local>) -> usize {
    now.weekday().num_days_from_monday() as usize
}

fn minute_of_day(now: &DateTime<Local>) -> u16 {
    (now.hour() * 60 + now.minute()) as u16
}

pub fn hhmm(minutes: u16) -> String {
    format!("{:02}:{:02}", minutes / 60 % 24, minutes % 60)
}

/// The window Stay Active is currently on in, if any.
pub fn active_window(settings: &Settings, now: &DateTime<Local>) -> Option<ActiveWindow> {
    if !settings.enabled {
        return None;
    }
    match settings.mode {
        Mode::Always => Some(ActiveWindow { ends_at: None }),
        Mode::Scheduled => {
            let minute = minute_of_day(now);
            settings
                .schedule
                .for_day(weekday_index(now))
                .iter()
                .find(|b| b.start <= minute && minute < b.end)
                .map(|b| ActiveWindow { ends_at: Some(hhmm(b.end)) })
        }
    }
}

/// Human-readable start of the next scheduled block, e.g. "Today 13:30" or "Mon 09:00".
pub fn next_start(settings: &Settings, now: &DateTime<Local>) -> Option<String> {
    if !settings.enabled || settings.mode != Mode::Scheduled {
        return None;
    }
    let minute = minute_of_day(now);
    (0..=7i64).find_map(|offset| {
        let day = *now + Duration::days(offset);
        let block = settings.schedule.for_day(weekday_index(&day)).iter().find(|b| offset > 0 || b.start > minute)?;
        let label = match offset {
            0 => "Today".to_string(),
            1 => "Tomorrow".to_string(),
            _ => day.format("%a").to_string(),
        };
        Some(format!("{label} {}", hhmm(block.start)))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::Block;
    use chrono::TimeZone;

    fn at(y: i32, m: u32, d: u32, h: u32, min: u32) -> DateTime<Local> {
        Local.with_ymd_and_hms(y, m, d, h, min, 0).unwrap()
    }

    fn scheduled() -> Settings {
        let mut s = Settings { enabled: true, mode: Mode::Scheduled, ..Default::default() };
        s.schedule.weekdays =
            vec![Block { start: 9 * 60, end: 12 * 60 }, Block { start: 13 * 60 + 30, end: 18 * 60 }];
        s.schedule.weekend = vec![Block { start: 10 * 60, end: 11 * 60 }];
        s
    }

    #[test]
    fn inside_and_outside_blocks() {
        let s = scheduled();
        // 2026-11-09 is a Monday.
        assert_eq!(active_window(&s, &at(2026, 11, 9, 10, 0)).unwrap().ends_at.as_deref(), Some("12:00"));
        assert!(active_window(&s, &at(2026, 11, 9, 12, 0)).is_none());
        assert!(active_window(&s, &at(2026, 11, 9, 14, 0)).is_some());
        assert_eq!(next_start(&s, &at(2026, 11, 9, 12, 15)).as_deref(), Some("Today 13:30"));
        assert_eq!(next_start(&s, &at(2026, 11, 9, 19, 0)).as_deref(), Some("Tomorrow 09:00"));
    }

    #[test]
    fn weekend_uses_its_own_blocks() {
        let s = scheduled();
        // 2026-11-14 is a Saturday, 2026-11-13 a Friday.
        assert!(active_window(&s, &at(2026, 11, 14, 9, 30)).is_none());
        assert!(active_window(&s, &at(2026, 11, 14, 10, 30)).is_some());
        assert_eq!(next_start(&s, &at(2026, 11, 13, 19, 0)).as_deref(), Some("Tomorrow 10:00"));
        assert_eq!(next_start(&s, &at(2026, 11, 15, 12, 0)).as_deref(), Some("Tomorrow 09:00"));
    }

    #[test]
    fn disabled_or_always() {
        let mut s = scheduled();
        s.enabled = false;
        assert!(active_window(&s, &at(2026, 11, 9, 10, 0)).is_none());
        s.enabled = true;
        s.mode = Mode::Always;
        assert!(active_window(&s, &at(2026, 11, 8, 3, 0)).is_some());
        assert!(next_start(&s, &at(2026, 11, 8, 3, 0)).is_none());
    }
}

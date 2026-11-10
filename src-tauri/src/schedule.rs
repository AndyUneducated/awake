use crate::settings::{Block, TeamsMode, TeamsSettings};
use chrono::{DateTime, Datelike, Duration, Local, Timelike};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Pace {
    Steady,
    Random,
}

#[derive(Clone, PartialEq, Debug)]
pub struct ActiveWindow {
    pub pace: Pace,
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

fn find_block<'a>(teams: &'a TeamsSettings, now: &DateTime<Local>) -> Option<&'a Block> {
    let minute = minute_of_day(now);
    teams.schedule.for_day(weekday_index(now)).iter().find(|b| b.start <= minute && minute < b.end)
}

/// The window Teams should currently be kept online in, if any.
pub fn active_window(teams: &TeamsSettings, now: &DateTime<Local>) -> Option<ActiveWindow> {
    if !teams.enabled {
        return None;
    }
    match teams.mode {
        TeamsMode::Always => Some(ActiveWindow { pace: Pace::Steady, ends_at: None }),
        TeamsMode::Schedule => find_block(teams, now).map(|b| ActiveWindow {
            pace: if b.random { Pace::Random } else { Pace::Steady },
            ends_at: Some(hhmm(b.end)),
        }),
    }
}

/// Human-readable start of the next scheduled block, e.g. "Today 13:30" or "Mon 09:00".
pub fn next_start(teams: &TeamsSettings, now: &DateTime<Local>) -> Option<String> {
    if !teams.enabled || teams.mode != TeamsMode::Schedule {
        return None;
    }
    let minute = minute_of_day(now);
    for offset in 0..=7i64 {
        let day = *now + Duration::days(offset);
        let next = teams
            .schedule
            .for_day(weekday_index(&day))
            .iter()
            .find(|b| offset > 0 || b.start > minute);
        if let Some(b) = next {
            let label = match offset {
                0 => "Today".to_string(),
                1 => "Tomorrow".to_string(),
                _ => day.format("%a").to_string(),
            };
            return Some(format!("{label} {}", hhmm(b.start)));
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    fn at(y: i32, m: u32, d: u32, h: u32, min: u32) -> DateTime<Local> {
        Local.with_ymd_and_hms(y, m, d, h, min, 0).unwrap()
    }

    fn teams() -> TeamsSettings {
        let mut t = TeamsSettings { enabled: true, ..Default::default() };
        t.schedule.weekdays = vec![
            Block { start: 9 * 60, end: 12 * 60, random: false },
            Block { start: 13 * 60 + 30, end: 18 * 60, random: true },
        ];
        t.schedule.weekend = vec![Block { start: 10 * 60, end: 11 * 60, random: false }];
        t
    }

    #[test]
    fn inside_and_outside_blocks() {
        let t = teams();
        // 2026-11-09 is a Monday.
        let w = active_window(&t, &at(2026, 11, 9, 10, 0)).unwrap();
        assert_eq!(w.pace, Pace::Steady);
        assert_eq!(w.ends_at.as_deref(), Some("12:00"));
        assert!(active_window(&t, &at(2026, 11, 9, 12, 0)).is_none());
        assert_eq!(active_window(&t, &at(2026, 11, 9, 14, 0)).unwrap().pace, Pace::Random);
        assert_eq!(next_start(&t, &at(2026, 11, 9, 12, 15)).as_deref(), Some("Today 13:30"));
        assert_eq!(next_start(&t, &at(2026, 11, 9, 19, 0)).as_deref(), Some("Tomorrow 09:00"));
    }

    #[test]
    fn weekend_uses_its_own_blocks() {
        let t = teams();
        // 2026-11-14 is a Saturday, 2026-11-13 a Friday.
        assert!(active_window(&t, &at(2026, 11, 14, 9, 30)).is_none());
        assert!(active_window(&t, &at(2026, 11, 14, 10, 30)).is_some());
        assert_eq!(next_start(&t, &at(2026, 11, 13, 19, 0)).as_deref(), Some("Tomorrow 10:00"));
        assert_eq!(next_start(&t, &at(2026, 11, 15, 12, 0)).as_deref(), Some("Tomorrow 09:00"));
    }

    #[test]
    fn disabled_or_always() {
        let mut t = teams();
        t.enabled = false;
        assert!(active_window(&t, &at(2026, 11, 9, 10, 0)).is_none());
        t.enabled = true;
        t.mode = TeamsMode::Always;
        assert!(active_window(&t, &at(2026, 11, 8, 3, 0)).is_some());
        assert!(next_start(&t, &at(2026, 11, 8, 3, 0)).is_none());
    }
}

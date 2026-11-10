use crate::{
    activity::{Activity, DayStats},
    platform::{self, PowerGuard},
    schedule::{self, ActiveWindow, Pace},
    settings::Settings,
};
use chrono::Local;
use serde::Serialize;
use std::{
    hash::{BuildHasher, RandomState},
    path::PathBuf,
    sync::{Arc, Condvar, Mutex, MutexGuard},
    thread,
    time::{Duration, Instant},
};

const TICK: Duration = Duration::from_secs(1);
/// Same cadence as Caffeine for Windows.
const KEEP_AWAKE_INTERVAL_SECS: f64 = 59.0;
/// An idle reset this close to our own nudge is attributed to the nudge.
const NUDGE_ECHO_SECS: f64 = 1.5;
/// Gaps longer than this between ticks mean the machine slept.
const MAX_COUNTED_TICK_SECS: f64 = 10.0;
const SAVE_EVERY_SECS: f64 = 60.0;
const ENV_POLL_SECS: f64 = 5.0;

#[derive(Serialize, Clone, Copy, PartialEq, Eq, Debug)]
#[serde(rename_all = "lowercase")]
pub enum TeamsState {
    /// Keep Teams Online is switched off.
    Off,
    /// Outside every scheduled block.
    Waiting,
    /// Inside a block (or Always): Teams is kept online.
    Online,
}

#[derive(Serialize, Clone, PartialEq, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Status {
    pub keep_awake: bool,
    pub teams: TeamsState,
    /// You're away and Awake is actively nudging on your behalf.
    pub engaged: bool,
    pub window_ends_at: Option<String>,
    pub next_start: Option<String>,
    pub dark_tray: bool,
    /// `None` on platforms where no permission is needed.
    pub accessibility: Option<bool>,
}

pub struct Paths {
    pub settings: PathBuf,
    pub activity: PathBuf,
}

struct Inner {
    settings: Settings,
    status: Status,
    activity: Activity,
    poked: bool,
    quit: bool,
}

pub struct Engine {
    inner: Mutex<Inner>,
    signal: Condvar,
    paths: Paths,
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Cadence {
    KeepAwake,
    Steady(u32),
    Random(u32, u32),
}

impl Cadence {
    fn pick(settings: &Settings, window: Option<&ActiveWindow>) -> Option<Self> {
        if settings.keep_awake {
            return Some(Self::KeepAwake);
        }
        let t = &settings.teams;
        window.map(|w| match w.pace {
            Pace::Steady => Self::Steady(t.steady_secs),
            Pace::Random => Self::Random(t.random_min_secs, t.random_max_secs),
        })
    }

    fn draw(self) -> f64 {
        match self {
            Self::KeepAwake => KEEP_AWAKE_INTERVAL_SECS,
            Self::Steady(s) => s as f64,
            Self::Random(lo, hi) => {
                // SipHash with fresh random keys is plenty for jittering an interval.
                let span = u64::from(hi - lo) + 1;
                (u64::from(lo) + RandomState::new().hash_one(()) % span) as f64
            }
        }
    }
}

impl Engine {
    pub fn new(paths: Paths) -> Arc<Self> {
        let settings = Settings::load(&paths.settings);
        let activity = Activity::load(&paths.activity);
        let status = Status {
            keep_awake: settings.keep_awake,
            teams: TeamsState::Off,
            engaged: false,
            window_ends_at: None,
            next_start: None,
            dark_tray: platform::dark_tray(),
            accessibility: platform::accessibility_trusted(),
        };
        Arc::new(Self {
            inner: Mutex::new(Inner { settings, status, activity, poked: false, quit: false }),
            signal: Condvar::new(),
            paths,
        })
    }

    fn lock(&self) -> MutexGuard<'_, Inner> {
        self.inner.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn poke(&self, inner: &mut Inner) {
        inner.poked = true;
        self.signal.notify_all();
    }

    pub fn settings(&self) -> Settings {
        self.lock().settings.clone()
    }

    pub fn status(&self) -> Status {
        self.lock().status.clone()
    }

    pub fn today(&self) -> DayStats {
        self.lock().activity.today()
    }

    pub fn set_keep_awake(&self, on: bool) -> Settings {
        let mut settings = self.settings();
        settings.keep_awake = on;
        self.update_settings(settings)
    }

    pub fn update_settings(&self, next: Settings) -> Settings {
        let next = next.sanitize();
        next.save(&self.paths.settings);
        let mut inner = self.lock();
        inner.settings = next.clone();
        self.poke(&mut inner);
        next
    }

    pub fn shutdown(&self) {
        let mut inner = self.lock();
        inner.activity.save_if_dirty(&self.paths.activity);
        inner.quit = true;
        self.signal.notify_all();
    }

    /// Runs the control loop on a dedicated thread; `on_change` fires whenever
    /// the public status changes.
    pub fn start(self: &Arc<Self>, on_change: impl Fn(&Status) + Send + 'static) {
        let engine = Arc::clone(self);
        thread::Builder::new()
            .name("awake-engine".into())
            .spawn(move || engine.run(on_change))
            .expect("spawn engine thread");
    }

    fn run(&self, on_change: impl Fn(&Status)) {
        let mut power = PowerGuard::default();
        let clock = Instant::now();
        let mut last_tick = 0.0;
        let mut last_save = 0.0;
        let mut last_env_poll = f64::NEG_INFINITY;
        let mut dark_tray = platform::dark_tray();
        let mut accessibility = platform::accessibility_trusted();
        let mut last_nudge: Option<f64> = None;
        let mut last_real_input = -platform::idle_secs();
        let mut cadence: Option<Cadence> = None;
        let mut interval = f64::INFINITY;
        let mut first = true;

        loop {
            let settings = {
                let inner = self.lock();
                let (mut inner, _) = self
                    .signal
                    .wait_timeout_while(inner, if first { Duration::ZERO } else { TICK }, |i| !i.poked && !i.quit)
                    .unwrap_or_else(|e| e.into_inner());
                if inner.quit {
                    break;
                }
                inner.poked = false;
                inner.settings.clone()
            };
            first = false;

            let t = clock.elapsed().as_secs_f64();
            let dt = t - last_tick;
            last_tick = t;
            let now = Local::now();

            if t - last_env_poll >= ENV_POLL_SECS {
                last_env_poll = t;
                dark_tray = platform::dark_tray();
                accessibility = platform::accessibility_trusted();
            }

            // Separate real input from the echo of our own nudges.
            let idle = platform::idle_secs();
            let input_at = t - idle;
            let is_echo = last_nudge.is_some_and(|n| (input_at - n).abs() < NUDGE_ECHO_SECS);
            if !is_echo && input_at > last_real_input + 0.5 {
                last_real_input = input_at;
            }

            let window = schedule::active_window(&settings.teams, &now);
            let active = settings.keep_awake || window.is_some();
            power.set(active);

            let next_cadence = Cadence::pick(&settings, window.as_ref());
            if next_cadence != cadence {
                cadence = next_cadence;
                interval = cadence.map_or(f64::INFINITY, Cadence::draw);
            }

            // Our nudge may not reset the counter we read on every OS, so also
            // measure from the last nudge.
            let since_nudge = last_nudge.map_or(f64::INFINITY, |n| t - n);
            let mut nudged = false;
            if active && idle.min(since_nudge) >= interval {
                platform::nudge();
                last_nudge = Some(t);
                nudged = true;
                interval = cadence.map_or(f64::INFINITY, Cadence::draw);
            }
            let present = last_nudge.is_none_or(|n| last_real_input > n);
            let in_window = window.is_some();

            let status = Status {
                keep_awake: settings.keep_awake,
                teams: match (&window, settings.teams.enabled) {
                    (_, false) => TeamsState::Off,
                    (None, true) => TeamsState::Waiting,
                    (Some(_), true) => TeamsState::Online,
                },
                engaged: active && !present,
                window_ends_at: window.as_ref().and_then(|w| w.ends_at.clone()),
                next_start: if in_window { None } else { schedule::next_start(&settings.teams, &now) },
                dark_tray,
                accessibility,
            };

            let changed = {
                let mut inner = self.lock();
                if dt < MAX_COUNTED_TICK_SECS {
                    let day = inner.activity.today_mut();
                    if settings.keep_awake {
                        day.awake_secs += dt;
                    }
                    if in_window && !present {
                        day.online_secs += dt;
                    }
                    if nudged {
                        day.nudges += 1;
                    }
                }
                if t - last_save >= SAVE_EVERY_SECS {
                    last_save = t;
                    inner.activity.save_if_dirty(&self.paths.activity);
                }
                let changed = inner.status != status;
                inner.status = status.clone();
                changed
            };

            if changed {
                on_change(&status);
            }
        }
        power.set(false);
    }
}

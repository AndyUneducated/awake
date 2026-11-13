use crate::engine::{Engine, State, Status};
use crate::settings::{Mode, Settings};
use std::sync::{Arc, Mutex};
use tauri::{
    AppHandle, Manager, Wry,
    image::Image,
    menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem},
    tray::{MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent},
};

const TRAY_ID: &str = "awake";
/// macOS icons are all template images so the menu bar tints them to match
/// the wallpaper; Windows picks black or white from the taskbar theme.
const TEMPLATE_ICONS: bool = cfg!(target_os = "macos");

/// Mode entries: menu id, label, and the choice they select (`None` = off).
const CHOICES: [(&str, &str, Option<Mode>); 3] = [
    ("off", "Off", None),
    ("scheduled", "Scheduled", Some(Mode::Scheduled)),
    ("always", "Always", Some(Mode::Always)),
];

macro_rules! tray_png {
    ($name:literal) => {
        include_bytes!(concat!("../icons/tray/", $name, ".png")).as_slice()
    };
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct IconKey {
    state: State,
    #[cfg_attr(target_os = "macos", allow(dead_code))]
    dark: bool,
}

impl IconKey {
    fn of(status: &Status) -> Self {
        Self { state: status.state, dark: status.dark_tray }
    }

    #[cfg(target_os = "macos")]
    fn image(self) -> Image<'static> {
        let bytes = match self.state {
            State::Off => tray_png!("off-mac"),
            State::Waiting => tray_png!("waiting-mac"),
            State::Active => tray_png!("active-mac"),
        };
        Image::from_bytes(bytes).expect("bundled tray icon")
    }

    #[cfg(not(target_os = "macos"))]
    fn image(self) -> Image<'static> {
        let bytes = match (self.state, self.dark) {
            (State::Off, false) => tray_png!("off-black-win"),
            (State::Off, true) => tray_png!("off-white-win"),
            (State::Waiting, false) => tray_png!("waiting-black-win"),
            (State::Waiting, true) => tray_png!("waiting-white-win"),
            (State::Active, false) => tray_png!("active-black-win"),
            (State::Active, true) => tray_png!("active-white-win"),
        };
        Image::from_bytes(bytes).expect("bundled tray icon")
    }
}

/// Single line for the disabled status row at the top of the menu and the tooltip.
fn status_line(status: &Status) -> String {
    let line = match (status.state, &status.ends_at, &status.next_start) {
        (State::Off, ..) => return "Stay Active is off".to_string(),
        (State::Active, Some(end), _) => format!("Active until {end}"),
        (State::Active, None, _) => "Active".to_string(),
        (State::Waiting, _, Some(next)) => format!("Next block {next}"),
        (State::Waiting, _, None) => "Nothing scheduled".to_string(),
    };
    if status.accessibility == Some(false) { format!("{line} · needs Accessibility") } else { line }
}

fn choice(settings: &Settings) -> Option<Mode> {
    settings.enabled.then_some(settings.mode)
}

struct TrayState {
    icon: TrayIcon,
    status_item: MenuItem<Wry>,
    /// Mode entries in `CHOICES` order.
    choice_items: Vec<CheckMenuItem<Wry>>,
    last_key: Mutex<Option<IconKey>>,
}

/// Re-checks the mode entries from saved settings. Called after every settings
/// change (tray or settings window), and after clicks because the menu
/// toggles a check item on its own.
pub fn sync_settings(app: &AppHandle, settings: &Settings) {
    let Some(tray) = app.try_state::<TrayState>() else { return };
    let current = choice(settings);
    for (item, (_, _, c)) in tray.choice_items.iter().zip(CHOICES) {
        let _ = item.set_checked(c == current);
    }
}

pub fn show_settings(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.unminimize();
        let _ = window.show();
        let _ = window.set_focus();
    }
}

pub fn create(app: &AppHandle, engine: Arc<Engine>) -> tauri::Result<()> {
    let status = engine.status();
    let current = choice(&engine.settings());
    let status_item = MenuItem::with_id(app, "status", status_line(&status), false, None::<&str>)?;
    let choice_items = CHOICES
        .iter()
        .map(|(id, label, c)| CheckMenuItem::with_id(app, *id, *label, true, *c == current, None::<&str>))
        .collect::<tauri::Result<Vec<_>>>()?;
    let separator = || PredefinedMenuItem::separator(app);
    let settings_item = MenuItem::with_id(app, "settings", "Settings…", true, None::<&str>)?;
    let quit_item = MenuItem::with_id(app, "quit", "Quit Awake", true, None::<&str>)?;
    let menu = Menu::with_items(
        app,
        &[
            &status_item,
            &separator()?,
            &choice_items[0],
            &choice_items[1],
            &choice_items[2],
            &separator()?,
            &settings_item,
            &quit_item,
        ],
    )?;

    let key = IconKey::of(&status);
    let menu_engine = Arc::clone(&engine);
    let click_engine = Arc::clone(&engine);
    let icon = TrayIconBuilder::with_id(TRAY_ID)
        .icon(key.image())
        .icon_as_template(TEMPLATE_ICONS)
        .tooltip(format!("Awake\n{}", status_line(&status)))
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(move |app, event| match event.id.as_ref() {
            "settings" => show_settings(app),
            "quit" => app.exit(0),
            id => {
                let Some((_, _, c)) = CHOICES.iter().find(|(choice_id, ..)| *choice_id == id) else { return };
                let mut settings = menu_engine.settings();
                settings.enabled = c.is_some();
                if let Some(mode) = c {
                    settings.mode = *mode;
                }
                crate::apply_settings(app, &menu_engine.update_settings(settings));
            }
        })
        .on_tray_icon_event(move |tray, event| {
            if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } = event {
                let on = !click_engine.settings().enabled;
                crate::apply_settings(tray.app_handle(), &click_engine.set_enabled(on));
            }
        })
        .build(app)?;

    app.manage(TrayState { icon, status_item, choice_items, last_key: Mutex::new(Some(key)) });
    Ok(())
}

pub fn refresh(app: &AppHandle, status: &Status) {
    let Some(tray) = app.try_state::<TrayState>() else { return };
    let line = status_line(status);
    let _ = tray.icon.set_tooltip(Some(format!("Awake\n{line}")));
    let _ = tray.status_item.set_text(line);
    let key = IconKey::of(status);
    let mut last = tray.last_key.lock().unwrap_or_else(|e| e.into_inner());
    if *last != Some(key) {
        let _ = tray.icon.set_icon(Some(key.image()));
        let _ = tray.icon.set_icon_as_template(TEMPLATE_ICONS);
        *last = Some(key);
    }
}

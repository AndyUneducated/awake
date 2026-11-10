use crate::engine::{Engine, Status, TeamsState};
use crate::settings::{Settings, TeamsMode};
use std::sync::{Arc, Mutex};
use tauri::{
    AppHandle, Manager, Wry,
    image::Image,
    menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem, Submenu},
    tray::{MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent},
};

const TRAY_ID: &str = "awake";

macro_rules! tray_png {
    ($name:literal) => {
        include_bytes!(concat!("../icons/tray/", $name, ".png")).as_slice()
    };
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct IconKey {
    on: bool,
    dot: Option<TeamsState>,
    dark: bool,
}

impl IconKey {
    fn of(status: &Status) -> Self {
        let dot = match status.teams {
            TeamsState::Off => None,
            other => Some(other),
        };
        Self { on: status.keep_awake, dot, dark: status.dark_tray }
    }

    /// macOS icons are all template images so the menu bar tints them to
    /// match the wallpaper; Windows picks black or white from the taskbar theme.
    fn is_template(self) -> bool {
        cfg!(target_os = "macos")
    }

    #[cfg(target_os = "macos")]
    fn image(self) -> Image<'static> {
        let bytes = match (self.on, self.dot) {
            (false, None) => tray_png!("off-none-mac"),
            (false, Some(TeamsState::Online)) => tray_png!("off-online-mac"),
            (false, Some(_)) => tray_png!("off-waiting-mac"),
            (true, None) => tray_png!("on-none-mac"),
            (true, Some(TeamsState::Online)) => tray_png!("on-online-mac"),
            (true, Some(_)) => tray_png!("on-waiting-mac"),
        };
        Image::from_bytes(bytes).expect("bundled tray icon")
    }

    #[cfg(not(target_os = "macos"))]
    fn image(self) -> Image<'static> {
        let bytes = match (self.on, self.dark, self.dot) {
            (false, false, None) => tray_png!("off-black-none-win"),
            (false, false, Some(TeamsState::Online)) => tray_png!("off-black-green-win"),
            (false, false, Some(_)) => tray_png!("off-black-yellow-win"),
            (false, true, None) => tray_png!("off-white-none-win"),
            (false, true, Some(TeamsState::Online)) => tray_png!("off-white-green-win"),
            (false, true, Some(_)) => tray_png!("off-white-yellow-win"),
            (true, false, None) => tray_png!("on-black-none-win"),
            (true, false, Some(TeamsState::Online)) => tray_png!("on-black-green-win"),
            (true, false, Some(_)) => tray_png!("on-black-yellow-win"),
            (true, true, None) => tray_png!("on-white-none-win"),
            (true, true, Some(TeamsState::Online)) => tray_png!("on-white-green-win"),
            (true, true, Some(_)) => tray_png!("on-white-yellow-win"),
        };
        Image::from_bytes(bytes).expect("bundled tray icon")
    }
}
fn teams_line(status: &Status) -> Option<String> {
    Some(match status.teams {
        TeamsState::Off => return None,
        TeamsState::Online => match &status.window_ends_at {
            Some(end) => format!("Teams online until {end}"),
            None => "Teams online".to_string(),
        },
        TeamsState::Waiting => match &status.next_start {
            Some(next) => format!("Teams: next block {next}"),
            None => "Teams: nothing scheduled".to_string(),
        },
    })
}

fn awake_line(status: &Status) -> &'static str {
    if status.keep_awake { "Keep Awake is on" } else { "Keep Awake is off" }
}

/// Single line for the disabled status row at the top of the menu.
fn menu_line(status: &Status) -> String {
    teams_line(status).unwrap_or_else(|| awake_line(status).to_string())
}

fn tooltip(status: &Status) -> String {
    match teams_line(status) {
        Some(teams) => format!("Awake\n{}\n{teams}", awake_line(status)),
        None => format!("Awake\n{}", awake_line(status)),
    }
}

struct TrayState {
    icon: TrayIcon,
    awake_item: CheckMenuItem<Wry>,
    status_item: MenuItem<Wry>,
    /// Teams submenu entries in `TEAMS_CHOICES` order.
    teams_items: Vec<CheckMenuItem<Wry>>,
    last_key: Mutex<Option<IconKey>>,
}

/// Teams submenu entries: menu id, label, and the (enabled, mode) they select.
const TEAMS_CHOICES: [(&str, &str, Option<TeamsMode>); 3] = [
    ("teams_off", "Off", None),
    ("teams_schedule", "Scheduled", Some(TeamsMode::Schedule)),
    ("teams_always", "Always", Some(TeamsMode::Always)),
];

fn teams_choice(settings: &Settings) -> Option<TeamsMode> {
    settings.teams.enabled.then_some(settings.teams.mode)
}

/// Re-checks menu items from saved settings. Called after every settings
/// change (tray or settings window), and after clicks because the menu
/// toggles a check item on its own.
pub fn sync_settings(app: &AppHandle, settings: &Settings) {
    let Some(tray) = app.try_state::<TrayState>() else { return };
    let _ = tray.awake_item.set_checked(settings.keep_awake);
    let current = teams_choice(settings);
    for (item, (_, _, choice)) in tray.teams_items.iter().zip(TEAMS_CHOICES) {
        let _ = item.set_checked(choice == current);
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
    let status_item = MenuItem::with_id(app, "status", menu_line(&status), false, None::<&str>)?;
    let awake_item = CheckMenuItem::with_id(app, "keep_awake", "Keep Awake", true, status.keep_awake, None::<&str>)?;
    let settings = engine.settings();
    let teams_items = TEAMS_CHOICES
        .iter()
        .map(|(id, label, choice)| {
            CheckMenuItem::with_id(app, *id, *label, true, *choice == teams_choice(&settings), None::<&str>)
        })
        .collect::<tauri::Result<Vec<_>>>()?;
    let teams_refs: Vec<&dyn tauri::menu::IsMenuItem<Wry>> =
        teams_items.iter().map(|item| item as &dyn tauri::menu::IsMenuItem<Wry>).collect();
    let teams_menu = Submenu::with_items(app, "Keep Teams Online", true, &teams_refs)?;
    let settings_item = MenuItem::with_id(app, "settings", "Settings…", true, None::<&str>)?;
    let quit_item = MenuItem::with_id(app, "quit", "Quit Awake", true, None::<&str>)?;
    let menu = Menu::with_items(
        app,
        &[
            &status_item,
            &PredefinedMenuItem::separator(app)?,
            &awake_item,
            &teams_menu,
            &settings_item,
            &PredefinedMenuItem::separator(app)?,
            &quit_item,
        ],
    )?;

    let key = IconKey::of(&status);
    let menu_engine = Arc::clone(&engine);
    let click_engine = Arc::clone(&engine);
    let icon = TrayIconBuilder::with_id(TRAY_ID)
        .icon(key.image())
        .icon_as_template(key.is_template())
        .tooltip(tooltip(&status))
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(move |app, event| match event.id.as_ref() {
            "keep_awake" => {
                let on = !menu_engine.settings().keep_awake;
                crate::apply_settings(app, &menu_engine.set_keep_awake(on));
            }
            id if id.starts_with("teams_") => {
                let mut settings = menu_engine.settings();
                if let Some((_, _, choice)) = TEAMS_CHOICES.iter().find(|(choice_id, _, _)| *choice_id == id) {
                    settings.teams.enabled = choice.is_some();
                    if let Some(mode) = choice {
                        settings.teams.mode = *mode;
                    }
                }
                crate::apply_settings(app, &menu_engine.update_settings(settings));
            }
            "settings" => show_settings(app),
            "quit" => app.exit(0),
            _ => {}
        })
        .on_tray_icon_event(move |tray, event| {
            if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } = event {
                let app = tray.app_handle();
                let on = !click_engine.settings().keep_awake;
                crate::apply_settings(app, &click_engine.set_keep_awake(on));
            }
        })
        .build(app)?;

    app.manage(TrayState { icon, awake_item, status_item, teams_items, last_key: Mutex::new(Some(key)) });
    Ok(())
}

pub fn refresh(app: &AppHandle, status: &Status) {
    let Some(tray) = app.try_state::<TrayState>() else { return };
    let _ = tray.awake_item.set_checked(status.keep_awake);
    let _ = tray.status_item.set_text(menu_line(status));
    let _ = tray.icon.set_tooltip(Some(tooltip(status)));
    let key = IconKey::of(status);
    let mut last = tray.last_key.lock().unwrap_or_else(|e| e.into_inner());
    if *last != Some(key) {
        let _ = tray.icon.set_icon(Some(key.image()));
        let _ = tray.icon.set_icon_as_template(key.is_template());
        *last = Some(key);
    }
}

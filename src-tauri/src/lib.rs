mod activity;
mod engine;
mod platform;
mod schedule;
mod settings;
mod tray;

use activity::DayStats;
use engine::{Engine, Paths, Status};
use serde::Serialize;
use settings::Settings;
use std::sync::Arc;
use tauri::{AppHandle, Emitter, Manager, RunEvent, State, WindowEvent};
use tauri_plugin_autostart::{MacosLauncher, ManagerExt};

type EngineState<'a> = State<'a, Arc<Engine>>;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Snapshot {
    settings: Settings,
    status: Status,
    platform: &'static str,
}

#[tauri::command]
fn get_snapshot(engine: EngineState) -> Snapshot {
    let platform = if cfg!(target_os = "macos") { "macos" } else { "windows" };
    Snapshot { settings: engine.settings(), status: engine.status(), platform }
}

#[tauri::command]
fn update_settings(app: AppHandle, engine: EngineState, settings: Settings) -> Settings {
    let saved = engine.update_settings(settings);
    apply_settings(&app, &saved);
    saved
}

#[tauri::command]
fn get_today(engine: EngineState) -> DayStats {
    engine.today()
}

#[tauri::command]
fn request_accessibility() {
    platform::request_accessibility();
}

/// Pushes side effects of a settings change outside the engine.
pub(crate) fn apply_settings(app: &AppHandle, settings: &Settings) {
    sync_autostart(app, settings.launch_at_login);
    tray::sync_settings(app, settings);
    let _ = app.emit("settings", settings);
}

fn sync_autostart(app: &AppHandle, enabled: bool) {
    // Dev builds would register the debug binary as a login item.
    if cfg!(debug_assertions) {
        return;
    }
    let launcher = app.autolaunch();
    if launcher.is_enabled().ok() != Some(enabled) {
        let _ = if enabled { launcher.enable() } else { launcher.disable() };
    }
}

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| tray::show_settings(app)))
        .plugin(tauri_plugin_autostart::init(MacosLauncher::LaunchAgent, None))
        .invoke_handler(tauri::generate_handler![get_snapshot, update_settings, get_today, request_accessibility])
        .setup(|app| {
            // Menu bar app: no Dock icon or app switcher entry.
            #[cfg(target_os = "macos")]
            app.set_activation_policy(tauri::ActivationPolicy::Accessory);

            let settings_path = app.path().app_config_dir()?.join("settings.json");
            let first_run = !settings_path.exists();
            let engine = Engine::new(Paths {
                settings: settings_path.clone(),
                activity: app.path().app_data_dir()?.join("activity.json"),
            });
            app.manage(Arc::clone(&engine));

            let settings = engine.settings();
            if first_run {
                settings.save(&settings_path);
            }
            sync_autostart(app.handle(), settings.launch_at_login);
            tray::create(app.handle(), Arc::clone(&engine))?;

            let handle = app.handle().clone();
            engine.start(move |status| {
                tray::refresh(&handle, status);
                let _ = handle.emit("status", status);
            });

            if first_run {
                tray::show_settings(app.handle());
            }
            Ok(())
        })
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                api.prevent_close();
                let _ = window.hide();
            }
        })
        .build(tauri::generate_context!())
        .expect("error while building Awake")
        .run(|app, event| match event {
            // Closing the settings window must not quit the tray app.
            RunEvent::ExitRequested { code: None, api, .. } => api.prevent_exit(),
            RunEvent::Exit => app.state::<Arc<Engine>>().shutdown(),
            _ => {}
        });
}

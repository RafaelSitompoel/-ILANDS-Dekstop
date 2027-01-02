mod capture;
mod commands;
mod island;
mod lyrics;
mod media;
mod online;
mod settings;
mod spotify;
mod system;
mod tools;
mod updater;
mod watch;

#[cfg(test)]
mod tests;

use settings::Settings;
use std::{path::PathBuf, sync::Mutex, time::Duration};
use tauri::{
    menu::{Menu, MenuItem},
    tray::TrayIconBuilder,
    AppHandle, Emitter, Manager, WebviewUrl, WebviewWindowBuilder,
};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};

pub struct AppState {
    settings: Mutex<Settings>,
    path: PathBuf,
    size: Mutex<(f64, f64)>,
    shelf: Mutex<Vec<PathBuf>>,
    shelf_path: PathBuf,
    track: Mutex<Option<media::Track>>,
    spotify: tokio::sync::Mutex<spotify::Session>,
    http: reqwest::Client,
}

impl AppState {
    fn settings(&self) -> Settings {
        self.settings.lock().unwrap().clone()
    }
}

fn toggle_island(app: &AppHandle) {
    if let Some(w) = app.get_webview_window("island") {
        let _ = if w.is_visible().unwrap_or(false) { w.hide() } else { w.show() };
    }
}

pub(crate) fn show_settings(app: &AppHandle) -> Result<(), String> {
    if let Some(w) = app.get_webview_window("settings") {
        return w.show().and_then(|_| w.set_focus()).map_err(|e| e.to_string());
    }
    #[allow(unused_mut)]
    let mut builder = WebviewWindowBuilder::new(app, "settings", WebviewUrl::App("app.html?view=settings".into()))
        .title("Atol Settings")
        .inner_size(900.0, 640.0)
        .min_inner_size(640.0, 480.0)
        // Matches the dark theme, so there is no white flash while the page loads.
        .background_color(tauri::window::Color(8, 8, 10, 255));
    // WebView2 requires every window of one app to use identical browser arguments.
    #[cfg(windows)]
    if let Some(args) = app.config().app.windows.first().and_then(|w| w.additional_browser_args.clone()) {
        builder = builder.additional_browser_args(&args);
    }
    builder.build().map(drop).map_err(|e| e.to_string())
}

/// Open or close the floating lyrics window to match the setting.
fn floating_lyrics(app: &AppHandle, s: &Settings) {
    let window = app.get_webview_window("lyrics");
    if !s.floating_lyrics || !s.lyrics_enabled {
        if let Some(w) = window {
            let _ = w.close();
        }
        return;
    }
    if let Some(w) = window {
        let _ = w.set_always_on_top(true);
        return;
    }
    let app = app.clone();
    // Creating a window inside a synchronous command deadlocks WebView2, so use a thread.
    std::thread::spawn(move || {
        if let Err(e) = show_lyrics(&app) {
            eprintln!("ilands: {e}");
        }
    });
}

fn show_lyrics(app: &AppHandle) -> Result<(), String> {
    const SIZE: (f64, f64) = (640.0, 110.0);
    #[allow(unused_mut)]
    let mut builder = WebviewWindowBuilder::new(app, "lyrics", WebviewUrl::App("app.html?view=lyrics".into()))
        .title("Atol Lyrics")
        .inner_size(SIZE.0, SIZE.1)
        .transparent(true)
        .decorations(false)
        .shadow(false)
        .always_on_top(true)
        .skip_taskbar(true)
        .focused(false);
    #[cfg(windows)]
    if let Some(args) = app.config().app.windows.first().and_then(|w| w.additional_browser_args.clone()) {
        builder = builder.additional_browser_args(&args);
    }
    let window = builder.build().map_err(|e| e.to_string())?;
    // Bottom centre of the primary screen; the user can drag it elsewhere.
    if let Ok(Some(monitor)) = window.primary_monitor() {
        let scale = monitor.scale_factor();
        let x = monitor.position().x + ((f64::from(monitor.size().width) - SIZE.0 * scale) / 2.0) as i32;
        let y = monitor.position().y + (f64::from(monitor.size().height) - (SIZE.1 + 80.0) * scale) as i32;
        let _ = window.set_position(tauri::PhysicalPosition::new(x, y));
    }
    Ok(())
}

fn register_shortcuts(app: &AppHandle, s: &Settings) -> Result<(), String> {
    let shortcuts = app.global_shortcut();
    shortcuts.unregister_all().map_err(|e| e.to_string())?;
    let mut failed = Vec::new();
    for (keys, action) in [(&s.shortcut_toggle, "toggle"), (&s.shortcut_expand, "expand"), (&s.shortcut_play, "play"), (&s.shortcut_note, "note"), (&s.shortcut_ask, "ask")] {
        if keys.is_empty() {
            continue;
        }
        let result = shortcuts.on_shortcut(keys.as_str(), move |app, _, event| {
            if event.state != ShortcutState::Pressed {
                return;
            }
            match action {
                "toggle" => toggle_island(app),
                "expand" => drop(app.emit("toggle-expand", ())),
                "note" | "ask" => {
                    if let Some(w) = app.get_webview_window("island") {
                        let _ = w.show().and_then(|_| w.set_focus());
                        let _ = w.emit(if action == "note" { "open-note" } else { "open-ask" }, ());
                    }
                }
                _ => drop(tauri::async_runtime::spawn(media::control(media::Action::PlayPause))),
            }
        });
        if result.is_err() {
            failed.push(keys.clone());
        }
    }
    if failed.is_empty() { Ok(()) } else { Err(format!("shortcut unavailable or invalid: {}", failed.join(", "))) }
}

/// Push settings into native state. `old` is `None` at startup.
pub(crate) fn apply(app: &AppHandle, s: &Settings, old: Option<&Settings>) -> Result<(), String> {
    if let Some(w) = app.get_webview_window("island") {
        w.set_always_on_top(s.always_on_top).map_err(|e| e.to_string())?;
        let (width, height) = *app.state::<AppState>().size.lock().unwrap();
        island::layout(&w, s, width, height)?;
        #[cfg(target_os = "macos")]
        {
            use window_vibrancy::{apply_vibrancy, clear_vibrancy, NSVisualEffectMaterial, NSVisualEffectState};
            if s.style == "capsule" && s.blur > 0.0 {
                let _ = apply_vibrancy(&w, NSVisualEffectMaterial::HudWindow, Some(NSVisualEffectState::Active), Some(28.0));
            } else {
                let _ = clear_vibrancy(&w);
            }
        }
    }
    floating_lyrics(app, s);
    let keys = |s: &Settings| {
        [&s.shortcut_toggle, &s.shortcut_expand, &s.shortcut_play, &s.shortcut_note, &s.shortcut_ask].map(String::clone)
    };
    let changed = old.is_none_or(|o| keys(o) != keys(s));
    if changed {
        register_shortcuts(app, s)?;
    }
    Ok(())
}

fn notify(app: &AppHandle, group: &str, title: &str, body: &str) {
    let _ = app.emit_to("island", "island-notification", serde_json::json!({ "app": group, "title": title, "body": body }));
}

fn spawn_loops(app: AppHandle) {
    // Media session.
    let handle = app.clone();
    tauri::async_runtime::spawn(async move {
        loop {
            let state = handle.state::<AppState>();
            let s = state.settings();
            let mut track = if s.media_enabled { media::current().await } else { None };
            // The Web API covers Spotify playing on a phone or another computer.
            if s.media_enabled && !s.spotify_client_id.is_empty() && !track.as_ref().is_some_and(|t| t.playing) {
                if let Some(remote) = state.spotify.lock().await.current(&state.http, &s.spotify_client_id).await {
                    track = Some(remote);
                }
            }
            *state.track.lock().unwrap() = track.clone();
            let _ = handle.emit("media", &track);
            let wait = if track.as_ref().is_some_and(|t| t.source == "spotify-api") { 3 } else { 1 };
            tokio::time::sleep(Duration::from_secs(wait)).await;
        }
    });

    // System monitor.
    let handle = app.clone();
    tauri::async_runtime::spawn(async move {
        let mut monitor = system::Monitor::default();
        let mut slow = system::Snapshot::default();
        for tick in (0..5u8).cycle() {
            let s = handle.state::<AppState>().settings();
            if s.system_enabled {
                // Readings that spawn helpers or touch the network run less often.
                if tick == 0 {
                    slow.online = system::online().await;
                    slow.wifi = system::wifi().await;
                    slow.brightness = system::brightness().await;
                }
                (slow.volume, slow.muted) = system::volume().await;
                let (mic, cam) = if s.privacy_indicators {
                    (system::mic_in_use().await, system::camera_in_use().await)
                } else {
                    (None, None)
                };
                let snapshot = system::Snapshot {
                    wifi: slow.wifi.clone(),
                    online: slow.online,
                    volume: slow.volume,
                    muted: slow.muted,
                    brightness: slow.brightness,
                    mic_in_use: mic,
                    camera_in_use: cam,
                    ..monitor.fast()
                };
                let _ = handle.emit("system", &snapshot);
            }
            tokio::time::sleep(Duration::from_secs(s.refresh_secs.into())).await;
        }
    });

    // Opt-in watchers. Blocking file and clipboard work stays on its own thread.
    let handle = app.clone();
    std::thread::spawn(move || {
        let mut watcher = watch::Watcher::default();
        let mut processes = sysinfo::System::new();
        loop {
            let s = handle.state::<AppState>().settings();
            if s.clipboard_watch {
                if let Some(text) = watcher.clipboard() {
                    notify(&handle, "Clipboard", "Copied to clipboard", &text);
                }
            }
            if s.downloads_watch {
                if let Some(dir) = dirs::download_dir() {
                    let transfers = watcher.downloads(&dir);
                    for t in transfers.iter().filter(|t| t.done) {
                        notify(&handle, "Downloads", "Download complete", &t.name);
                    }
                    let _ = handle.emit_to("island", "transfers", transfers.iter().filter(|t| !t.done).collect::<Vec<_>>());
                }
            }
            if s.screenshot_watch {
                if let Some(dir) = dirs::picture_dir() {
                    let sub = dir.join("Screenshots");
                    let dir = if sub.is_dir() {
                        Some(sub)
                    } else if cfg!(target_os = "macos") {
                        dirs::desktop_dir()
                    } else {
                        None
                    };
                    for name in dir.map(|d| watcher.new_screenshots(&d)).unwrap_or_default() {
                        notify(&handle, "Screenshot", "Screenshot saved", &name);
                    }
                }
            }
            if s.app_launch_watch {
                for name in watcher.launched(&mut processes) {
                    notify(&handle, "Apps", "App launched", &name);
                }
            }
            std::thread::sleep(Duration::from_secs(1));
        }
    });

    // Notification mirroring (restart the app after turning it on).
    if app.state::<AppState>().settings().notification_capture {
        let handle = app.clone();
        tauri::async_runtime::spawn(async move {
            let inner = handle.clone();
            let result = capture::run(move |app, title, body| {
                if inner.state::<AppState>().settings().notification_capture {
                    notify(&inner, &app, &watch::preview(&title, 80), &watch::preview(&body, 200));
                }
            })
            .await;
            if let Err(e) = result {
                notify(&handle, "Atol", "Cannot read system notifications", &e);
            }
        });
    }
}

fn build_tray(app: &AppHandle) -> tauri::Result<()> {
    let show = MenuItem::with_id(app, "toggle", "Show / hide island", true, None::<&str>)?;
    let prefs = MenuItem::with_id(app, "settings", "Settings…", true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "Quit Atol", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&show, &prefs, &quit])?;
    let mut tray = TrayIconBuilder::new()
        .menu(&menu)
        .tooltip("Atol")
        .on_menu_event(|app, event| match event.id.as_ref() {
            "toggle" => toggle_island(app),
            "settings" => {
                let app = app.clone();
                std::thread::spawn(move || {
                    if let Err(e) = show_settings(&app) {
                        eprintln!("ilands: {e}");
                    }
                });
            }
            "quit" => app.exit(0),
            _ => {}
        });
    if let Some(icon) = app.default_window_icon() {
        tray = tray.icon(icon.clone());
    }
    tray.build(app).map(drop)
}

pub fn run() {
    // Wayland forbids apps from positioning themselves; XWayland keeps the island at the top.
    #[cfg(target_os = "linux")]
    if std::env::var_os("GDK_BACKEND").is_none() && std::env::var_os("DISPLAY").is_some() {
        std::env::set_var("GDK_BACKEND", "x11");
    }

    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _, _| {
            if let Some(w) = app.get_webview_window("island") {
                let _ = w.show();
            }
        }))
        .on_window_event(|window, event| {
            if window.label() != "island" {
                return;
            }
            let tauri::WindowEvent::DragDrop(event) = event else { return };
            let app = window.app_handle();
            match event {
                tauri::DragDropEvent::Enter { .. } => drop(app.emit("shelf-drag", ())),
                tauri::DragDropEvent::Drop { paths, .. } => {
                    let state = app.state::<AppState>();
                    let mut shelf = state.shelf.lock().unwrap();
                    *shelf = tools::shelf_add(std::mem::take(&mut *shelf), paths);
                    if let Err(e) = tools::shelf_save(&state.shelf_path, &shelf) {
                        eprintln!("ilands: {e}");
                    }
                    let _ = app.emit("shelf-changed", tools::shelf_items(&shelf));
                }
                _ => {}
            }
        })
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .plugin(tauri_plugin_autostart::init(tauri_plugin_autostart::MacosLauncher::LaunchAgent, None))
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            commands::get_settings,
            commands::save_settings,
            commands::reset_settings,
            commands::layout_island,
            commands::list_monitors,
            commands::open_settings,
            commands::hide_island,
            commands::quit,
            commands::media_control,
            commands::get_lyrics,
            commands::spotify_status,
            commands::spotify_login,
            commands::spotify_logout,
            commands::set_volume,
            commands::set_brightness,
            commands::get_weather,
            commands::get_events,
            commands::check_update,
            commands::install_update,
            commands::set_autostart,
            commands::capabilities,
            commands::convert_rate,
            commands::prayer_place,
            commands::ai_status,
            commands::set_ai_key,
            commands::ask_ai,
            commands::shelf_list,
            commands::shelf_open,
            commands::shelf_remove,
        ])
        .setup(|app| {
            let path = app.path().app_config_dir()?.join("settings.json");
            let settings = Settings::load(&path);
            let shelf_path = path.with_file_name("shelf.json");
            app.manage(AppState {
                settings: Mutex::new(settings.clone()),
                path,
                size: Mutex::new((260.0, 40.0)),
                shelf: Mutex::new(tools::shelf_load(&shelf_path)),
                shelf_path,
                track: Mutex::new(None),
                spotify: Default::default(),
                http: reqwest::Client::builder()
                    .user_agent(concat!("Atol/", env!("CARGO_PKG_VERSION")))
                    .timeout(Duration::from_secs(15))
                    .https_only(true)
                    .build()?,
            });
            #[cfg(target_os = "macos")]
            app.set_activation_policy(tauri::ActivationPolicy::Accessory);

            let handle = app.handle().clone();
            // A bad or taken shortcut must not stop the app from starting.
            if let Err(e) = apply(&handle, &settings, None) {
                eprintln!("ilands: {e}");
            }
            if let Some(w) = app.get_webview_window("island") {
                let _ = w.set_visible_on_all_workspaces(true);
                if !settings.start_hidden {
                    w.show()?;
                    apply(&handle, &settings, Some(&settings)).ok();
                }
            }

            // The tray library is loaded at runtime and panics when the system lacks it.
            let tray = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| build_tray(&handle)));
            if !matches!(tray, Ok(Ok(()))) {
                eprintln!("ilands: no system tray available; use the island's buttons instead");
            }

            spawn_loops(handle);
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running Atol");
}

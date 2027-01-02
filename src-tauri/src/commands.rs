//! The only surface the webview can call. Every input is validated here.
use crate::{lyrics, media, online, settings::Settings, spotify, system, tools, updater, AppState};
use tauri::{AppHandle, Emitter, Manager, State, WebviewWindow};
use tauri_plugin_autostart::ManagerExt;
use tauri_plugin_opener::OpenerExt;

type Res<T> = Result<T, String>;

#[tauri::command]
pub fn get_settings(state: State<AppState>) -> Settings {
    state.settings()
}

#[tauri::command]
pub fn save_settings(app: AppHandle, state: State<AppState>, settings: Settings) -> Res<Settings> {
    let settings = settings.sanitized();
    let old = state.settings();
    settings.save(&state.path)?;
    *state.settings.lock().unwrap() = settings.clone();
    app.emit("settings-changed", &settings).map_err(|e| e.to_string())?;
    crate::apply(&app, &settings, Some(&old))?;
    Ok(settings)
}

#[tauri::command]
pub fn reset_settings(app: AppHandle, state: State<AppState>) -> Res<Settings> {
    save_settings(app, state, Settings::default())
}

#[tauri::command]
pub fn layout_island(window: WebviewWindow, state: State<AppState>, width: f64, height: f64) -> Res<()> {
    if window.label() != "island" || !width.is_finite() || !height.is_finite() {
        return Err("invalid layout request".into());
    }
    *state.size.lock().unwrap() = (width, height);
    crate::island::layout(&window, &state.settings(), width, height)
}

#[tauri::command]
pub fn list_monitors(window: WebviewWindow) -> Res<Vec<(String, u32, u32)>> {
    Ok(window
        .available_monitors()
        .map_err(|e| e.to_string())?
        .iter()
        .filter_map(|m| Some((m.name()?.clone(), m.size().width, m.size().height)))
        .collect())
}

#[tauri::command]
pub async fn open_settings(app: AppHandle) -> Res<()> {
    crate::show_settings(&app)
}

#[tauri::command]
pub fn hide_island(app: AppHandle) {
    if let Some(w) = app.get_webview_window("island") {
        let _ = w.hide();
    }
}

#[tauri::command]
pub fn quit(app: AppHandle) {
    app.exit(0)
}

#[tauri::command]
pub async fn media_control(state: State<'_, AppState>, action: String, value: Option<u64>) -> Res<()> {
    let action = media::parse_action(&action, value)?;
    let track = state.track.lock().unwrap().clone();
    match track {
        Some(t) if t.source == "spotify-api" => {
            let id = state.settings().spotify_client_id;
            state.spotify.lock().await.control(&state.http, &id, action, &t).await
        }
        _ => media::control(action).await,
    }
}

#[tauri::command]
pub async fn get_lyrics(
    state: State<'_, AppState>,
    title: String,
    artist: String,
    album: String,
    duration_ms: u64,
) -> Res<Option<lyrics::Lyrics>> {
    if title.len() > 500 || artist.len() > 500 || album.len() > 500 {
        return Err("metadata too long".into());
    }
    lyrics::fetch(&state.http, &state.settings(), &title, &artist, &album, duration_ms).await
}

#[tauri::command]
pub fn spotify_status() -> bool {
    spotify::Session::connected()
}

#[tauri::command]
pub async fn spotify_login(app: AppHandle, state: State<'_, AppState>) -> Res<()> {
    let id = state.settings().spotify_client_id;
    // Use a separate session while waiting so playback polling is not blocked.
    let mut session = spotify::Session::default();
    session
        .login(&state.http, &id, |url| app.opener().open_url(url, None::<&str>).map_err(|e| e.to_string()))
        .await?;
    *state.spotify.lock().await = session;
    Ok(())
}

#[tauri::command]
pub async fn spotify_logout(state: State<'_, AppState>) -> Res<()> {
    state.spotify.lock().await.disconnect()
}

#[tauri::command]
pub async fn set_volume(value: u8) -> Res<()> {
    system::set_volume(value.min(100)).await
}

#[tauri::command]
pub async fn set_brightness(value: u8) -> Res<()> {
    system::set_brightness(value.clamp(5, 100)).await
}

#[tauri::command]
pub async fn get_weather(state: State<'_, AppState>) -> Res<Option<online::Weather>> {
    let city = state.settings().weather_city;
    if city.trim().is_empty() {
        return Ok(None);
    }
    online::weather(&state.http, city.trim()).await.map(Some)
}

#[tauri::command]
pub async fn get_events(state: State<'_, AppState>) -> Res<Vec<online::Event>> {
    let url = state.settings().calendar_url;
    if url.trim().is_empty() {
        return Ok(Vec::new());
    }
    online::upcoming(&state.http, url.trim()).await
}

#[tauri::command]
pub async fn check_update(app: AppHandle) -> Res<Option<updater::Info>> {
    updater::check(&app).await
}

#[tauri::command]
pub async fn install_update(app: AppHandle) -> Res<()> {
    updater::install(&app).await
}

#[tauri::command]
pub fn set_autostart(app: AppHandle, enabled: bool) -> Res<()> {
    let manager = app.autolaunch();
    if enabled { manager.enable() } else { manager.disable() }.map_err(|e| e.to_string())
}

/// What this OS can actually do, so the UI can disable the rest with a reason.
#[tauri::command]
pub fn capabilities() -> serde_json::Value {
    serde_json::json!({
        "os": std::env::consts::OS,
        "notificationCapture": cfg!(target_os = "linux"),
        "brightness": !cfg!(target_os = "macos"),
        "privacyIndicators": !cfg!(target_os = "macos"),
        "nativeBlur": cfg!(target_os = "macos"),
    })
}

#[tauri::command]
pub async fn convert_rate(state: State<'_, AppState>, from: String, to: String) -> Res<tools::Rate> {
    tools::rate(&state.http, &from, &to).await
}

#[tauri::command]
pub async fn prayer_place(state: State<'_, AppState>) -> Res<Option<tools::Place>> {
    let city = state.settings().prayer_city;
    if city.trim().is_empty() {
        return Ok(None);
    }
    tools::geocode(&state.http, city.trim()).await.map(Some)
}

#[tauri::command]
pub fn ai_status() -> bool {
    tools::has_ai_key()
}

#[tauri::command]
pub fn set_ai_key(window: WebviewWindow, key: String) -> Res<()> {
    if window.label() != "settings" {
        return Err("API key hanya bisa diubah dari Pengaturan".into());
    }
    tools::set_ai_key(&key)
}

#[tauri::command]
pub async fn ask_ai(state: State<'_, AppState>, task: String, text: String) -> Res<String> {
    let s = state.settings();
    tools::ask(&state.http, &s.ai_model, &s.translate_to, &task, &text).await
}

#[tauri::command]
pub fn shelf_list(state: State<AppState>) -> Vec<tools::ShelfItem> {
    tools::shelf_items(&state.shelf.lock().unwrap())
}

#[tauri::command]
pub fn shelf_open(app: AppHandle, state: State<AppState>, path: String, reveal: bool) -> Res<()> {
    let file = state.shelf.lock().unwrap().iter().find(|p| p.to_string_lossy() == path).cloned();
    let file = file.ok_or("file tidak ada di rak")?;
    if !file.exists() {
        return Err("file sudah dipindahkan atau dihapus".into());
    }
    if reveal {
        app.opener().reveal_item_in_dir(&file)
    } else {
        app.opener().open_path(file.to_string_lossy(), None::<&str>)
    }
    .map_err(|e| e.to_string())
}

/// Takes the entry off the shelf; the file itself is not touched.
#[tauri::command]
pub fn shelf_remove(app: AppHandle, state: State<AppState>, path: String) -> Res<()> {
    let mut shelf = state.shelf.lock().unwrap();
    shelf.retain(|p| p.to_string_lossy() != path);
    tools::shelf_save(&state.shelf_path, &shelf)?;
    app.emit("shelf-changed", tools::shelf_items(&shelf)).map_err(|e| e.to_string())
}

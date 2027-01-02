//! Persistent settings: one JSON file, validated on every load and save.
use serde::{Deserialize, Serialize};
use std::{fs, io::Write, path::Path};

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct Settings {
    pub theme: String,
    pub accent: String,
    pub style: String,
    pub scale: f64,
    pub opacity: f64,
    pub blur: f64,
    pub lighting: bool,
    pub animation: String,
    pub duration_ms: u32,
    pub hover_expand: bool,
    pub position: String,
    pub offset_x: i32,
    pub offset_y: i32,
    pub monitor: Option<String>,
    pub always_on_top: bool,
    pub autostart: bool,
    pub start_hidden: bool,
    pub shortcut_toggle: String,
    pub shortcut_expand: String,
    pub shortcut_play: String,
    pub shortcut_note: String,
    pub shortcut_ask: String,
    pub widget_left: String,
    pub widget_right: String,
    pub countdown_date: String,
    pub countdown_label: String,
    pub world_zone: String,
    pub water_goal: u32,
    pub prayer_city: String,
    pub prayer_method: String,
    pub prayer_notify: bool,
    pub pomodoro_focus: u32,
    pub pomodoro_break: u32,
    pub floating_lyrics: bool,
    pub ai_model: String,
    pub translate_to: String,
    pub media_enabled: bool,
    pub spotify_client_id: String,
    pub lyrics_enabled: bool,
    pub lyrics_source: String,
    pub lyrics_folder: String,
    pub lyrics_offset_ms: i32,
    pub notifications_enabled: bool,
    pub notification_capture: bool,
    pub notification_sound: bool,
    pub notification_history: u32,
    pub system_enabled: bool,
    pub refresh_secs: u32,
    pub clipboard_watch: bool,
    pub downloads_watch: bool,
    pub screenshot_watch: bool,
    pub app_launch_watch: bool,
    pub privacy_indicators: bool,
    pub weather_city: String,
    pub calendar_url: String,
    pub reminder_lead_min: u32,
    pub auto_update_check: bool,
    pub update_interval_hours: u32,
    pub remind_later_hours: u32,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            theme: "dark".into(),
            accent: "#0a84ff".into(),
            style: "notch".into(),
            scale: 1.0,
            opacity: 1.0,
            blur: 24.0,
            lighting: true,
            animation: "spring".into(),
            duration_ms: 420,
            hover_expand: true,
            position: "center".into(),
            offset_x: 0,
            offset_y: 0,
            monitor: None,
            always_on_top: true,
            autostart: false,
            start_hidden: false,
            shortcut_toggle: "CommandOrControl+Alt+I".into(),
            shortcut_expand: "CommandOrControl+Alt+E".into(),
            shortcut_play: "CommandOrControl+Alt+P".into(),
            shortcut_note: "CommandOrControl+Alt+N".into(),
            shortcut_ask: "CommandOrControl+Alt+Space".into(),
            widget_left: "calendar".into(),
            widget_right: "battery".into(),
            countdown_date: String::new(),
            countdown_label: String::new(),
            world_zone: "Europe/London".into(),
            water_goal: 8,
            prayer_city: String::new(),
            prayer_method: "kemenag".into(),
            prayer_notify: true,
            pomodoro_focus: 25,
            pomodoro_break: 5,
            floating_lyrics: false,
            ai_model: "gemini-flash-latest".into(),
            translate_to: "Indonesia".into(),
            media_enabled: true,
            spotify_client_id: String::new(),
            lyrics_enabled: true,
            lyrics_source: "lrclib".into(),
            lyrics_folder: String::new(),
            lyrics_offset_ms: 0,
            notifications_enabled: true,
            // Anything that reads other apps' data is opt-in.
            notification_capture: false,
            notification_sound: true,
            notification_history: 50,
            system_enabled: true,
            refresh_secs: 2,
            clipboard_watch: false,
            downloads_watch: false,
            screenshot_watch: false,
            app_launch_watch: false,
            privacy_indicators: true,
            weather_city: String::new(),
            calendar_url: String::new(),
            reminder_lead_min: 10,
            auto_update_check: true,
            update_interval_hours: 24,
            remind_later_hours: 24,
        }
    }
}

fn one_of(value: &mut String, allowed: &[&str]) {
    if !allowed.contains(&value.as_str()) {
        *value = allowed[0].to_string();
    }
}

fn is_hex_color(s: &str) -> bool {
    s.len() == 7 && s.starts_with('#') && s[1..].chars().all(|c| c.is_ascii_hexdigit())
}

impl Settings {
    /// Clamp every field so a hand-edited or hostile payload cannot break the app.
    pub fn sanitized(mut self) -> Self {
        let d = Settings::default();
        one_of(&mut self.theme, &["dark", "light", "system"]);
        one_of(&mut self.style, &["notch", "capsule"]);
        one_of(&mut self.animation, &["spring", "smooth", "none"]);
        one_of(&mut self.position, &["center", "left", "right"]);
        one_of(&mut self.lyrics_source, &["lrclib", "local", "off"]);
        const WIDGETS: [&str; 11] = ["calendar", "battery", "clock", "countdown", "water", "none", "weather", "prayer", "moon", "focus", "tasks"];
        one_of(&mut self.widget_left, &WIDGETS);
        one_of(&mut self.widget_right, &WIDGETS);
        self.water_goal = self.water_goal.clamp(1, 30);
        one_of(&mut self.prayer_method, &["kemenag", "mwl", "isna", "egypt", "makkah"]);
        one_of(&mut self.translate_to, &["Indonesia", "Inggris", "Jepang", "Korea", "Arab", "Mandarin"]);
        self.pomodoro_focus = self.pomodoro_focus.clamp(1, 120);
        self.pomodoro_break = self.pomodoro_break.clamp(1, 60);
        // The model name becomes part of a URL.
        self.ai_model.retain(|c| c.is_ascii_alphanumeric() || c == '-' || c == '.');
        self.ai_model.truncate(64);
        if self.ai_model.is_empty() {
            self.ai_model = d.ai_model;
        }
        self.countdown_label = self.countdown_label.chars().take(40).collect();
        if !is_hex_color(&self.accent) {
            self.accent = d.accent;
        }
        self.scale = if self.scale.is_finite() { self.scale.clamp(0.75, 1.5) } else { d.scale };
        self.opacity = if self.opacity.is_finite() { self.opacity.clamp(0.3, 1.0) } else { d.opacity };
        self.blur = if self.blur.is_finite() { self.blur.clamp(0.0, 60.0) } else { d.blur };
        self.duration_ms = self.duration_ms.clamp(100, 1500);
        self.offset_x = self.offset_x.clamp(-4000, 4000);
        self.offset_y = self.offset_y.clamp(0, 2000);
        self.notification_history = self.notification_history.clamp(0, 500);
        self.refresh_secs = self.refresh_secs.clamp(1, 60);
        self.lyrics_offset_ms = self.lyrics_offset_ms.clamp(-10_000, 10_000);
        self.reminder_lead_min = self.reminder_lead_min.clamp(0, 1440);
        self.update_interval_hours = self.update_interval_hours.clamp(1, 168);
        self.remind_later_hours = self.remind_later_hours.clamp(1, 168);
        self.spotify_client_id.retain(|c| c.is_ascii_alphanumeric());
        self.spotify_client_id.truncate(64);
        self
    }

    pub fn load(path: &Path) -> Self {
        match fs::read_to_string(path) {
            Ok(text) => match serde_json::from_str::<Settings>(&text) {
                Ok(mut s) => {
                    // Files written before 1.2 that still carry the old default follow the new one.
                    if !text.contains("\"prayerMethod\"") && s.accent == "#ff7a45" {
                        s.accent = Settings::default().accent;
                    }
                    s.sanitized()
                }
                Err(_) => {
                    // Keep the broken file for the user instead of silently overwriting it.
                    let _ = fs::copy(path, path.with_extension("json.bak"));
                    Settings::default()
                }
            },
            Err(_) => Settings::default(),
        }
    }

    pub fn save(&self, path: &Path) -> Result<(), String> {
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        }
        let tmp = path.with_extension("json.tmp");
        let data = serde_json::to_vec_pretty(self).map_err(|e| e.to_string())?;
        let mut file = fs::File::create(&tmp).map_err(|e| e.to_string())?;
        file.write_all(&data).and_then(|_| file.sync_all()).map_err(|e| e.to_string())?;
        fs::rename(&tmp, path).map_err(|e| e.to_string())
    }
}

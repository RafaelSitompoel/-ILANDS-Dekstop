//! macOS has no public "now playing" API, so script Spotify and Apple Music directly.
use super::{Action, Track};
use tokio::process::Command;

async fn osascript(script: &str) -> Result<String, String> {
    let out = Command::new("osascript")
        .args(["-e", script])
        .output()
        .await
        .map_err(|e| e.to_string())?;
    if out.status.success() {
        Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
    } else {
        Err(String::from_utf8_lossy(&out.stderr).trim().to_string())
    }
}

async fn running_player() -> Option<&'static str> {
    for app in ["Spotify", "Music"] {
        if osascript(&format!("application \"{app}\" is running")).await.ok()? == "true" {
            return Some(app);
        }
    }
    None
}

pub async fn current() -> Option<Track> {
    let app = running_player().await?;
    let art = if app == "Spotify" { "artwork url of t" } else { "\"\"" };
    let script = format!(
        "tell application \"{app}\"\nif player state is stopped then return \"\"\nset t to current track\n\
         return (name of t) & linefeed & (artist of t) & linefeed & (album of t) & linefeed & \
         (duration of t) & linefeed & (player position) & linefeed & (player state as text) & linefeed & {art}\nend tell"
    );
    let out = osascript(&script).await.ok()?;
    let mut f = out.lines();
    let title = f.next()?.to_string();
    let artist = f.next()?.to_string();
    let album = f.next()?.to_string();
    let num = |s: &str| s.replace(',', ".").parse::<f64>().unwrap_or(0.0);
    let duration = num(f.next()?);
    let position = num(f.next()?);
    let playing = f.next()? == "playing";
    Some(Track {
        source: "os".into(),
        player: app.into(),
        title,
        artist,
        album,
        art: f.next().filter(|u| u.starts_with("https://")).map(str::to_string),
        // Spotify reports milliseconds, Music reports seconds.
        duration_ms: if app == "Spotify" { duration as u64 } else { (duration * 1000.0) as u64 },
        position_ms: (position * 1000.0) as u64,
        playing,
        shuffle: None,
    })
}

pub async fn control(action: Action) -> Result<(), String> {
    let app = running_player().await.ok_or("open Spotify or Music first")?;
    let command = match action {
        Action::PlayPause => "playpause".to_string(),
        Action::Next => "next track".to_string(),
        Action::Previous => "previous track".to_string(),
        Action::Seek(ms) => format!("set player position to {}", ms / 1000),
        Action::Shuffle => {
            let prop = if app == "Spotify" { "shuffling" } else { "shuffle enabled" };
            format!("set {prop} to not {prop}")
        }
    };
    osascript(&format!("tell application \"{app}\" to {command}")).await.map(drop)
}

//! Operating-system media session support.
use serde::Serialize;

#[derive(Serialize, Clone, Default, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Track {
    /// "os" or "spotify-api"
    pub source: String,
    pub player: String,
    pub title: String,
    pub artist: String,
    pub album: String,
    pub art: Option<String>,
    pub duration_ms: u64,
    pub position_ms: u64,
    pub playing: bool,
    pub shuffle: Option<bool>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Action {
    PlayPause,
    Next,
    Previous,
    Shuffle,
    Seek(u64),
}

pub fn parse_action(name: &str, value: Option<u64>) -> Result<Action, String> {
    Ok(match name {
        "playPause" => Action::PlayPause,
        "next" => Action::Next,
        "previous" => Action::Previous,
        "shuffle" => Action::Shuffle,
        "seek" => Action::Seek(value.ok_or("seek needs a position")?),
        _ => return Err(format!("unknown media action: {name}")),
    })
}

#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "linux")]
pub use linux::{control, current};

#[cfg(target_os = "windows")]
mod windows;
#[cfg(target_os = "windows")]
pub use self::windows::{control, current};

#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "macos")]
pub use macos::{control, current};

//! Windows Global System Media Transport Controls (Spotify, browsers, Media Player...).
use super::{Action, Track};
use base64::Engine;
use windows::Media::Control::{
    GlobalSystemMediaTransportControlsSession as Session,
    GlobalSystemMediaTransportControlsSessionManager as Manager,
    GlobalSystemMediaTransportControlsSessionPlaybackStatus as Status,
};
use windows::Storage::Streams::{DataReader, IRandomAccessStreamReference};

fn session() -> windows::core::Result<Session> {
    Manager::RequestAsync()?.get()?.GetCurrentSession()
}

fn thumbnail(reference: &IRandomAccessStreamReference) -> windows::core::Result<String> {
    let stream = reference.OpenReadAsync()?.get()?;
    let size = stream.Size()?.min(4_000_000) as u32;
    let reader = DataReader::CreateDataReader(&stream)?;
    reader.LoadAsync(size)?.get()?;
    let mut bytes = vec![0u8; size as usize];
    reader.ReadBytes(&mut bytes)?;
    let data = base64::engine::general_purpose::STANDARD.encode(bytes);
    Ok(format!("data:{};base64,{data}", stream.ContentType()?))
}

fn read() -> windows::core::Result<Track> {
    let s = session()?;
    let props = s.TryGetMediaPropertiesAsync()?.get()?;
    let info = s.GetPlaybackInfo()?;
    let time = s.GetTimelineProperties()?;
    let playing = info.PlaybackStatus()? == Status::Playing;
    // TimeSpan is in 100 ns ticks. Position is only refreshed now and then, so extrapolate.
    let mut position = time.Position()?.Duration.max(0) as u64 / 10_000;
    let duration = time.EndTime()?.Duration.max(0) as u64 / 10_000;
    if playing {
        let updated = time.LastUpdatedTime()?.UniversalTime;
        let now = (chrono::Utc::now().timestamp_millis() + 11_644_473_600_000) * 10_000;
        let elapsed = (now - updated).max(0) as u64 / 10_000;
        if updated > 0 && elapsed < duration {
            position = (position + elapsed).min(duration);
        }
    }
    Ok(Track {
        source: "os".into(),
        player: s.SourceAppUserModelId()?.to_string(),
        title: props.Title()?.to_string(),
        artist: props.Artist()?.to_string(),
        album: props.AlbumTitle()?.to_string(),
        art: props.Thumbnail().ok().and_then(|t| thumbnail(&t).ok()),
        duration_ms: duration,
        position_ms: position,
        playing,
        shuffle: info.IsShuffleActive().and_then(|v| v.Value()).ok(),
    })
}

pub async fn current() -> Option<Track> {
    tauri::async_runtime::spawn_blocking(|| read().ok())
        .await
        .ok()
        .flatten()
        .filter(|t| !t.title.is_empty())
}

pub async fn control(action: Action) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || -> windows::core::Result<bool> {
        let s = session()?;
        match action {
            Action::PlayPause => s.TryTogglePlayPauseAsync()?.get(),
            Action::Next => s.TrySkipNextAsync()?.get(),
            Action::Previous => s.TrySkipPreviousAsync()?.get(),
            Action::Shuffle => {
                let on = s.GetPlaybackInfo()?.IsShuffleActive()?.Value()?;
                s.TryChangeShuffleActiveAsync(!on)?.get()
            }
            Action::Seek(ms) => s.TryChangePlaybackPositionAsync(ms as i64 * 10_000)?.get(),
        }
    })
    .await
    .map_err(|e| e.to_string())?
    .map_err(|e| e.to_string())
    .and_then(|ok| ok.then_some(()).ok_or_else(|| "the player rejected the command".into()))
}

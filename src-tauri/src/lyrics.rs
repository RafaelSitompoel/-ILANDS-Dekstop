//! Lyrics from LRCLIB (open, community database) or the user's own .lrc files.
//! Spotify's public API does not provide lyrics.
use crate::settings::Settings;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Line {
    pub time_ms: u64,
    pub text: String,
}

#[derive(Serialize, Default, Debug)]
pub struct Lyrics {
    pub synced: Vec<Line>,
    pub plain: String,
    pub source: String,
    pub instrumental: bool,
}

fn timestamp(tag: &str) -> Option<u64> {
    let (min, sec) = tag.split_once(':')?;
    let min: u64 = min.parse().ok()?;
    let sec: f64 = sec.parse().ok()?;
    ((0.0..60.0).contains(&sec) && min < 1000).then(|| min * 60_000 + (sec * 1000.0).round() as u64)
}

pub fn parse_lrc(input: &str) -> Vec<Line> {
    let mut lines = Vec::new();
    for raw in input.lines() {
        let mut rest = raw.trim();
        let mut times = Vec::new();
        while let Some(body) = rest.strip_prefix('[') {
            let Some((tag, tail)) = body.split_once(']') else { break };
            if let Some(t) = timestamp(tag) {
                times.push(t);
            }
            rest = tail;
        }
        for time_ms in times {
            lines.push(Line { time_ms, text: rest.trim().to_string() });
        }
    }
    lines.sort_by_key(|l| l.time_ms);
    lines
}

fn safe_name(s: &str) -> String {
    s.chars().map(|c| if "/\\:*?\"<>|".contains(c) || c.is_control() { '_' } else { c }).collect()
}

fn local(folder: &str, artist: &str, title: &str) -> Option<Lyrics> {
    if folder.is_empty() {
        return None;
    }
    let file = format!("{} - {}.lrc", safe_name(artist), safe_name(title));
    let text = std::fs::read_to_string(std::path::Path::new(folder).join(file)).ok()?;
    let synced = parse_lrc(&text);
    let plain = if synced.is_empty() { text } else { String::new() };
    Some(Lyrics { synced, plain, source: "Local .lrc".into(), instrumental: false })
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct LrcLib {
    synced_lyrics: Option<String>,
    plain_lyrics: Option<String>,
    #[serde(default)]
    instrumental: bool,
}

pub async fn fetch(
    client: &reqwest::Client,
    settings: &Settings,
    title: &str,
    artist: &str,
    album: &str,
    duration_ms: u64,
) -> Result<Option<Lyrics>, String> {
    if !settings.lyrics_enabled || settings.lyrics_source == "off" {
        return Ok(None);
    }
    if let Some(found) = local(&settings.lyrics_folder, artist, title) {
        return Ok(Some(found));
    }
    if settings.lyrics_source == "local" {
        return Ok(None);
    }
    let seconds = (duration_ms / 1000).to_string();
    let mut query = vec![("track_name", title), ("artist_name", artist)];
    if !album.is_empty() {
        query.push(("album_name", album));
    }
    if duration_ms > 0 {
        query.push(("duration", &seconds));
    }
    let response = client
        .get("https://lrclib.net/api/get")
        .query(&query)
        .send()
        .await
        .map_err(|_| "Layanan lirik tidak bisa dihubungi. Periksa koneksi internet.".to_string())?;
    if response.status() == reqwest::StatusCode::NOT_FOUND {
        return Ok(None);
    }
    let body: LrcLib = response
        .error_for_status()
        .map_err(|e| e.to_string())?
        .json()
        .await
        .map_err(|e| e.to_string())?;
    Ok(Some(Lyrics {
        synced: body.synced_lyrics.as_deref().map(parse_lrc).unwrap_or_default(),
        plain: body.plain_lyrics.unwrap_or_default(),
        source: "LRCLIB".into(),
        instrumental: body.instrumental,
    }))
}

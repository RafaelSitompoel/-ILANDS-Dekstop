//! MPRIS (org.mpris.MediaPlayer2) over the session D-Bus.
use super::{Action, Track};
use base64::Engine;
use std::collections::HashMap;
use zbus::{zvariant::{ObjectPath, OwnedValue, Value}, Connection, Proxy};

const PREFIX: &str = "org.mpris.MediaPlayer2.";
const PATH: &str = "/org/mpris/MediaPlayer2";
const PLAYER: &str = "org.mpris.MediaPlayer2.Player";

async fn players(conn: &Connection) -> zbus::Result<Vec<String>> {
    let bus = zbus::fdo::DBusProxy::new(conn).await?;
    Ok(bus
        .list_names()
        .await?
        .into_iter()
        .map(|n| n.to_string())
        .filter(|n| n.starts_with(PREFIX))
        .collect())
}

/// The playing player wins, then Spotify, then whatever is first.
async fn active(conn: &Connection) -> Option<(String, Proxy<'static>)> {
    let mut best: Option<(u8, String, Proxy<'static>)> = None;
    for name in players(conn).await.ok()? {
        let proxy = Proxy::new(conn, name.clone(), PATH, PLAYER).await.ok()?;
        let status: String = proxy.get_property("PlaybackStatus").await.unwrap_or_default();
        let score = u8::from(status == "Playing") * 2 + u8::from(name.contains("spotify"));
        if best.as_ref().is_none_or(|b| score > b.0) {
            best = Some((score, name, proxy));
        }
    }
    best.map(|(_, n, p)| (n, p))
}

fn text(meta: &HashMap<String, OwnedValue>, key: &str) -> String {
    match meta.get(key).map(|v| &**v) {
        Some(Value::Str(s)) => s.to_string(),
        Some(Value::ObjectPath(p)) => p.to_string(),
        Some(Value::Array(a)) => a
            .iter()
            .filter_map(|v| match v {
                Value::Str(s) => Some(s.to_string()),
                _ => None,
            })
            .collect::<Vec<_>>()
            .join(", "),
        _ => String::new(),
    }
}

fn number(meta: &HashMap<String, OwnedValue>, key: &str) -> u64 {
    match meta.get(key).map(|v| &**v) {
        Some(Value::I64(n)) => (*n).max(0) as u64,
        Some(Value::U64(n)) => *n,
        _ => 0,
    }
}

/// Local cover files are inlined; the webview has no filesystem access.
fn artwork(url: String) -> Option<String> {
    if url.starts_with("https://") {
        return Some(url);
    }
    let path = url::Url::parse(&url).ok()?.to_file_path().ok()?;
    if std::fs::metadata(&path).ok()?.len() > 4_000_000 {
        return None;
    }
    let bytes = std::fs::read(path).ok()?;
    let mime = match bytes.get(..4)? {
        [0x89, b'P', b'N', b'G'] => "image/png",
        [0xff, 0xd8, ..] => "image/jpeg",
        _ => return None,
    };
    let data = base64::engine::general_purpose::STANDARD.encode(bytes);
    Some(format!("data:{mime};base64,{data}"))
}

pub async fn current() -> Option<Track> {
    let conn = Connection::session().await.ok()?;
    let (name, proxy) = active(&conn).await?;
    // Position does not emit change signals, so never trust the proxy cache.
    let proxy = zbus::proxy::Builder::<Proxy>::new(&conn)
        .destination(proxy.destination().to_owned())
        .ok()?
        .path(PATH)
        .ok()?
        .interface(PLAYER)
        .ok()?
        .cache_properties(zbus::proxy::CacheProperties::No)
        .build()
        .await
        .ok()?;
    let meta: HashMap<String, OwnedValue> = proxy.get_property("Metadata").await.ok()?;
    let title = text(&meta, "xesam:title");
    if title.is_empty() {
        return None;
    }
    let status: String = proxy.get_property("PlaybackStatus").await.unwrap_or_default();
    let position: i64 = proxy.get_property("Position").await.unwrap_or(0);
    Some(Track {
        source: "os".into(),
        player: name.trim_start_matches(PREFIX).split('.').next().unwrap_or_default().to_string(),
        title,
        artist: text(&meta, "xesam:artist"),
        album: text(&meta, "xesam:album"),
        art: artwork(text(&meta, "mpris:artUrl")),
        duration_ms: number(&meta, "mpris:length") / 1000,
        position_ms: position.max(0) as u64 / 1000,
        playing: status == "Playing",
        shuffle: proxy.get_property("Shuffle").await.ok(),
    })
}

pub async fn control(action: Action) -> Result<(), String> {
    let conn = Connection::session().await.map_err(|e| e.to_string())?;
    let (_, p) = active(&conn).await.ok_or("no media player is running")?;
    let result = match action {
        Action::PlayPause => p.call_method("PlayPause", &()).await.map(drop),
        Action::Next => p.call_method("Next", &()).await.map(drop),
        Action::Previous => p.call_method("Previous", &()).await.map(drop),
        Action::Shuffle => {
            let now: bool = p.get_property("Shuffle").await.map_err(|e| e.to_string())?;
            p.set_property("Shuffle", !now).await.map_err(zbus::Error::from)
        }
        Action::Seek(ms) => {
            let meta: HashMap<String, OwnedValue> =
                p.get_property("Metadata").await.map_err(|e| e.to_string())?;
            let id = text(&meta, "mpris:trackid");
            let path = ObjectPath::try_from(id).map_err(|e| e.to_string())?;
            let micros = i64::try_from(ms.saturating_mul(1000)).map_err(|e| e.to_string())?;
            p.call_method("SetPosition", &(path, micros)).await.map(drop)
        }
    };
    result.map_err(|e| e.to_string())
}

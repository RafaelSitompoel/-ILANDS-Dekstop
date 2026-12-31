//! Optional Spotify Web API link (Authorization Code + PKCE, no client secret).
//! Tokens live in the OS credential store, never in the settings file.
use crate::media::{Action, Track};
use base64::Engine;
use rand::{distributions::Alphanumeric, Rng};
use serde::Deserialize;
use sha2::{Digest, Sha256};
use tokio::io::{AsyncReadExt, AsyncWriteExt};

pub const REDIRECT: &str = "http://127.0.0.1:43821/callback";
const SCOPES: &str = "user-read-playback-state user-modify-playback-state";

fn entry() -> Result<keyring::Entry, String> {
    keyring::Entry::new("app.ilands.desktop", "spotify-refresh-token").map_err(|e| e.to_string())
}

#[derive(Default)]
pub struct Session {
    access: Option<(String, std::time::Instant)>,
}

#[derive(Deserialize)]
struct Tokens {
    access_token: String,
    expires_in: u64,
    refresh_token: Option<String>,
}

fn random(len: usize) -> String {
    rand::thread_rng().sample_iter(&Alphanumeric).take(len).map(char::from).collect()
}

pub fn challenge(verifier: &str) -> String {
    base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(Sha256::digest(verifier.as_bytes()))
}

/// Extract the authorization code from the loopback request line, checking `state`.
pub fn parse_callback(request: &str, state: &str) -> Result<String, String> {
    let target = request.split_whitespace().nth(1).ok_or("malformed callback")?;
    let url = url::Url::parse(&format!("http://127.0.0.1{target}")).map_err(|e| e.to_string())?;
    let get = |k: &str| url.query_pairs().find(|(n, _)| n == k).map(|(_, v)| v.into_owned());
    if url.path() != "/callback" || get("state").as_deref() != Some(state) {
        return Err("state mismatch, login cancelled".into());
    }
    get("code").ok_or_else(|| get("error").unwrap_or_else(|| "no code returned".into()))
}

async fn token_request(client: &reqwest::Client, form: &[(&str, &str)]) -> Result<Tokens, String> {
    client
        .post("https://accounts.spotify.com/api/token")
        .form(form)
        .send()
        .await
        .map_err(|e| e.to_string())?
        .error_for_status()
        .map_err(|e| format!("Spotify rejected the login: {e}"))?
        .json()
        .await
        .map_err(|e| e.to_string())
}

impl Session {
    pub fn connected() -> bool {
        entry().and_then(|e| e.get_password().map_err(|e| e.to_string())).is_ok()
    }

    pub fn disconnect(&mut self) -> Result<(), String> {
        self.access = None;
        match entry()?.delete_credential() {
            Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
            Err(e) => Err(e.to_string()),
        }
    }

    fn store(&mut self, tokens: Tokens) -> Result<(), String> {
        if let Some(refresh) = tokens.refresh_token {
            entry()?.set_password(&refresh).map_err(|e| format!("cannot use the system keychain: {e}"))?;
        }
        let expiry = std::time::Instant::now() + std::time::Duration::from_secs(tokens.expires_in.saturating_sub(60));
        self.access = Some((tokens.access_token, expiry));
        Ok(())
    }

    async fn token(&mut self, client: &reqwest::Client, client_id: &str) -> Result<String, String> {
        if let Some((token, expiry)) = &self.access {
            if *expiry > std::time::Instant::now() {
                return Ok(token.clone());
            }
        }
        let refresh = entry()?.get_password().map_err(|_| "Spotify is not connected")?;
        let tokens = token_request(
            client,
            &[("grant_type", "refresh_token"), ("refresh_token", &refresh), ("client_id", client_id)],
        )
        .await?;
        let access = tokens.access_token.clone();
        self.store(tokens)?;
        Ok(access)
    }

    /// Opens the consent page and waits up to two minutes for the loopback redirect.
    pub async fn login(
        &mut self,
        client: &reqwest::Client,
        client_id: &str,
        open: impl FnOnce(&str) -> Result<(), String>,
    ) -> Result<(), String> {
        if client_id.is_empty() {
            return Err("enter your Spotify Client ID first".into());
        }
        let listener = tokio::net::TcpListener::bind("127.0.0.1:43821")
            .await
            .map_err(|e| format!("cannot listen for the Spotify redirect: {e}"))?;
        let verifier = random(64);
        let state = random(24);
        let url = url::Url::parse_with_params(
            "https://accounts.spotify.com/authorize",
            &[
                ("client_id", client_id),
                ("response_type", "code"),
                ("redirect_uri", REDIRECT),
                ("scope", SCOPES),
                ("state", &state),
                ("code_challenge_method", "S256"),
                ("code_challenge", &challenge(&verifier)),
            ],
        )
        .map_err(|e| e.to_string())?;
        open(url.as_str())?;
        let code = tokio::time::timeout(std::time::Duration::from_secs(120), async {
            let (mut socket, _) = listener.accept().await.map_err(|e| e.to_string())?;
            let mut buf = vec![0u8; 4096];
            let n = socket.read(&mut buf).await.map_err(|e| e.to_string())?;
            let result = parse_callback(&String::from_utf8_lossy(&buf[..n]), &state);
            let body = if result.is_ok() { "ILANDS connected. You can close this tab." } else { "Login failed." };
            let reply = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
            let _ = socket.write_all(reply.as_bytes()).await;
            result
        })
        .await
        .map_err(|_| "Spotify login timed out")??;
        let tokens = token_request(
            client,
            &[
                ("grant_type", "authorization_code"),
                ("code", &code),
                ("redirect_uri", REDIRECT),
                ("client_id", client_id),
                ("code_verifier", &verifier),
            ],
        )
        .await?;
        self.store(tokens)
    }

    pub async fn current(&mut self, client: &reqwest::Client, client_id: &str) -> Option<Track> {
        let token = self.token(client, client_id).await.ok()?;
        let response = client.get("https://api.spotify.com/v1/me/player").bearer_auth(token).send().await.ok()?;
        if response.status() != reqwest::StatusCode::OK {
            return None;
        }
        let v: serde_json::Value = response.json().await.ok()?;
        let item = v.get("item")?;
        Some(Track {
            source: "spotify-api".into(),
            player: format!("Spotify · {}", v["device"]["name"].as_str().unwrap_or("")),
            title: item["name"].as_str()?.to_string(),
            artist: item["artists"]
                .as_array()
                .map(|a| a.iter().filter_map(|x| x["name"].as_str()).collect::<Vec<_>>().join(", "))
                .unwrap_or_default(),
            album: item["album"]["name"].as_str().unwrap_or("").to_string(),
            art: item["album"]["images"][0]["url"].as_str().map(str::to_string),
            duration_ms: item["duration_ms"].as_u64().unwrap_or(0),
            position_ms: v["progress_ms"].as_u64().unwrap_or(0),
            playing: v["is_playing"].as_bool().unwrap_or(false),
            shuffle: v["shuffle_state"].as_bool(),
        })
    }

    /// Playback control needs Spotify Premium.
    pub async fn control(
        &mut self,
        client: &reqwest::Client,
        client_id: &str,
        action: Action,
        now: &Track,
    ) -> Result<(), String> {
        use reqwest::Method;
        let token = self.token(client, client_id).await?;
        let (method, path) = match action {
            Action::PlayPause if now.playing => (Method::PUT, "pause".to_string()),
            Action::PlayPause => (Method::PUT, "play".to_string()),
            Action::Next => (Method::POST, "next".to_string()),
            Action::Previous => (Method::POST, "previous".to_string()),
            Action::Shuffle => (Method::PUT, format!("shuffle?state={}", !now.shuffle.unwrap_or(false))),
            Action::Seek(ms) => (Method::PUT, format!("seek?position_ms={ms}")),
        };
        client
            .request(method, format!("https://api.spotify.com/v1/me/player/{path}"))
            .bearer_auth(token)
            .header(reqwest::header::CONTENT_LENGTH, 0)
            .send()
            .await
            .map_err(|e| e.to_string())?
            .error_for_status()
            .map(drop)
            .map_err(|e| format!("Spotify refused (Premium is required): {e}"))
    }
}

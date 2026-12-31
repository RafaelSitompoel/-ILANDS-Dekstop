//! Signed updates. The Tauri updater verifies the minisign signature against the
//! public key compiled into the app before anything is installed.
use serde::Serialize;
use tauri::{AppHandle, Emitter};
use tauri_plugin_updater::{Update, UpdaterExt};

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Info {
    pub current: String,
    pub latest: String,
    pub notes: String,
    /// Set by `"security": true` in the release manifest.
    pub security: bool,
}

async fn find(app: &AppHandle) -> Result<Option<Update>, String> {
    app.updater().map_err(|e| e.to_string())?.check().await.map_err(|e| e.to_string())
}

pub async fn check(app: &AppHandle) -> Result<Option<Info>, String> {
    Ok(find(app).await?.map(|u| Info {
        current: u.current_version.clone(),
        latest: u.version.clone(),
        notes: u.body.clone().unwrap_or_default(),
        security: u.raw_json["security"].as_bool().unwrap_or(false),
    }))
}

pub async fn install(app: &AppHandle) -> Result<(), String> {
    let update = find(app).await?.ok_or("already up to date")?;
    let mut received = 0u64;
    let handle = app.clone();
    update
        .download_and_install(
            move |chunk, total| {
                received += chunk as u64;
                let _ = handle.emit("update-progress", (received, total));
            },
            || {},
        )
        .await
        .map_err(|e| e.to_string())?;
    app.restart()
}

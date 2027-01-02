//! Ask AI (the user's own Gemini key), currency rates, city lookup and the file shelf.
use serde::Serialize;
use std::{path::{Path, PathBuf}, time::Duration};

async fn json(req: reqwest::RequestBuilder) -> Result<serde_json::Value, String> {
    let response = req.send().await.map_err(|e| e.without_url().to_string())?;
    let status = response.status();
    let body: serde_json::Value = response.json().await.unwrap_or_default();
    if status.is_success() {
        return Ok(body);
    }
    // Both Google and Frankfurter explain failures in the body.
    let reason = body["error"]["message"].as_str().or(body["message"].as_str());
    Err(match reason {
        Some(reason) => format!("{status}: {reason}"),
        None => status.to_string(),
    })
}

#[derive(Serialize, Debug, PartialEq)]
pub struct Rate {
    pub rate: f64,
    pub date: String,
}

pub fn currency_code(code: &str) -> Result<String, String> {
    if code.len() == 3 && code.chars().all(|c| c.is_ascii_alphabetic()) {
        Ok(code.to_ascii_uppercase())
    } else {
        Err(format!("kode mata uang tidak dikenal: {code}"))
    }
}

/// Reference rates from Frankfurter (central bank data, no key).
pub async fn rate(client: &reqwest::Client, from: &str, to: &str) -> Result<Rate, String> {
    let (from, to) = (currency_code(from)?, currency_code(to)?);
    if from == to {
        return Ok(Rate { rate: 1.0, date: String::new() });
    }
    let body = json(client.get(format!("https://api.frankfurter.dev/v2/rate/{from}/{to}"))).await?;
    Ok(Rate {
        rate: body["rate"].as_f64().ok_or("kurs tidak tersedia")?,
        date: body["date"].as_str().unwrap_or_default().to_string(),
    })
}

#[derive(Serialize)]
pub struct Place {
    pub name: String,
    pub latitude: f64,
    pub longitude: f64,
}

pub async fn geocode(client: &reqwest::Client, city: &str) -> Result<Place, String> {
    let body = json(client.get("https://geocoding-api.open-meteo.com/v1/search")
        .query(&[("name", city), ("count", "1")])).await?;
    let place = &body["results"][0];
    let (Some(latitude), Some(longitude)) = (place["latitude"].as_f64(), place["longitude"].as_f64()) else {
        return Err(format!("kota tidak ditemukan: {city}"));
    };
    Ok(Place { name: place["name"].as_str().unwrap_or(city).to_string(), latitude, longitude })
}

fn key_entry() -> Result<keyring::Entry, String> {
    keyring::Entry::new("app.ilands.desktop", "gemini-api-key").map_err(|e| e.to_string())
}

pub fn has_ai_key() -> bool {
    key_entry().is_ok_and(|e| e.get_password().is_ok())
}

/// The key lives in the OS credential store and is never sent back to the webview.
pub fn set_ai_key(key: &str) -> Result<(), String> {
    let key = key.trim();
    let entry = key_entry()?;
    if key.is_empty() {
        return match entry.delete_credential() {
            Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
            Err(e) => Err(e.to_string()),
        };
    }
    if key.len() > 200 || !key.chars().all(|c| c.is_ascii_graphic()) {
        return Err("API key tidak valid".into());
    }
    entry.set_password(key).map_err(|e| e.to_string())
}

pub fn instruction(task: &str, language: &str) -> Result<String, String> {
    Ok(match task {
        "ask" => "Jawab singkat dan jelas dalam bahasa yang dipakai pengguna. Teks polos tanpa markdown.".to_string(),
        "translate" => format!("Terjemahkan teks pengguna ke bahasa {language}. Balas hanya terjemahannya."),
        "summarize" => "Ringkas catatan pengguna menjadi beberapa poin pendek dalam bahasa yang sama. Teks polos.".to_string(),
        "fix" => "Perbaiki ejaan dan tata bahasa teks pengguna tanpa mengubah makna. Balas hanya teks hasilnya.".to_string(),
        _ => return Err("perintah AI tidak dikenal".into()),
    })
}

/// Text of the first candidate in a generateContent response.
pub fn answer_text(body: &serde_json::Value) -> Option<String> {
    let parts = body["candidates"][0]["content"]["parts"].as_array()?;
    let text: String = parts.iter().filter_map(|p| p["text"].as_str()).collect();
    (!text.trim().is_empty()).then(|| text.trim().to_string())
}

pub async fn ask(client: &reqwest::Client, model: &str, language: &str, task: &str, text: &str) -> Result<String, String> {
    let system = instruction(task, language)?;
    let text = text.trim();
    if text.is_empty() || text.chars().count() > 8000 {
        return Err("teks harus berisi 1 sampai 8000 karakter".into());
    }
    let key = key_entry()?.get_password().map_err(|_| "Belum ada API key Gemini. Isi di Pengaturan → AI.".to_string())?;
    let url = format!("https://generativelanguage.googleapis.com/v1beta/models/{model}:generateContent");
    let body = json(client.post(url).header("x-goog-api-key", key).timeout(Duration::from_secs(60)).json(&serde_json::json!({
        "system_instruction": { "parts": [{ "text": system }] },
        "contents": [{ "role": "user", "parts": [{ "text": text }] }],
    }))).await?;
    answer_text(&body).ok_or_else(|| "AI tidak mengembalikan jawaban".to_string())
}

/// Files parked on the island. Only paths the user physically dropped are ever stored,
/// so the webview cannot ask the app to open an arbitrary file.
pub const SHELF_LIMIT: usize = 30;

pub fn shelf_load(path: &Path) -> Vec<PathBuf> {
    std::fs::read(path).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
}

pub fn shelf_add(mut shelf: Vec<PathBuf>, dropped: &[PathBuf]) -> Vec<PathBuf> {
    for file in dropped.iter().filter(|p| p.is_absolute()) {
        shelf.retain(|p| p != file);
        shelf.insert(0, file.clone());
    }
    shelf.truncate(SHELF_LIMIT);
    shelf
}

pub fn shelf_save(path: &Path, shelf: &[PathBuf]) -> Result<(), String> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    std::fs::write(path, serde_json::to_vec(shelf).map_err(|e| e.to_string())?).map_err(|e| e.to_string())
}

#[derive(Serialize, Clone)]
pub struct ShelfItem {
    pub path: String,
    pub name: String,
    pub exists: bool,
}

pub fn shelf_items(shelf: &[PathBuf]) -> Vec<ShelfItem> {
    shelf
        .iter()
        .map(|p| ShelfItem {
            path: p.to_string_lossy().into_owned(),
            name: p.file_name().unwrap_or(p.as_os_str()).to_string_lossy().into_owned(),
            exists: p.exists(),
        })
        .collect()
}

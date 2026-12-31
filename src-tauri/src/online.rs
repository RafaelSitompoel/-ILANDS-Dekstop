//! Weather (Open-Meteo, no API key) and iCalendar reminders.
use chrono::{Local, NaiveDate, NaiveDateTime, TimeZone, Utc};
use serde::Serialize;

#[derive(Serialize)]
pub struct Weather {
    pub city: String,
    pub temperature: f64,
    pub code: u64,
}

async fn json(req: reqwest::RequestBuilder) -> Result<serde_json::Value, String> {
    req.send().await.map_err(|e| e.to_string())?
        .error_for_status().map_err(|e| e.to_string())?
        .json().await.map_err(|e| e.to_string())
}

pub async fn weather(client: &reqwest::Client, city: &str) -> Result<Weather, String> {
    let geo = json(client.get("https://geocoding-api.open-meteo.com/v1/search")
        .query(&[("name", city), ("count", "1")])).await?;
    let place = &geo["results"][0];
    let (Some(lat), Some(lon)) = (place["latitude"].as_f64(), place["longitude"].as_f64()) else {
        return Err(format!("city not found: {city}"));
    };
    let forecast = json(client.get("https://api.open-meteo.com/v1/forecast").query(&[
        ("latitude", lat.to_string()),
        ("longitude", lon.to_string()),
        ("current", "temperature_2m,weather_code".to_string()),
    ])).await?;
    let now = &forecast["current"];
    Ok(Weather {
        city: place["name"].as_str().unwrap_or(city).to_string(),
        temperature: now["temperature_2m"].as_f64().ok_or("no temperature in response")?,
        code: now["weather_code"].as_u64().unwrap_or(0),
    })
}

#[derive(Serialize, Debug, PartialEq)]
pub struct Event {
    pub title: String,
    /// Unix milliseconds.
    pub start: i64,
}

fn parse_time(value: &str) -> Option<i64> {
    if let Some(utc) = value.strip_suffix('Z') {
        let t = NaiveDateTime::parse_from_str(utc, "%Y%m%dT%H%M%S").ok()?;
        return Some(Utc.from_utc_datetime(&t).timestamp_millis());
    }
    // Floating and TZID times are read as local time.
    let t = NaiveDateTime::parse_from_str(value, "%Y%m%dT%H%M%S")
        .ok()
        .or_else(|| NaiveDate::parse_from_str(value, "%Y%m%d").ok()?.and_hms_opt(0, 0, 0))?;
    Some(Local.from_local_datetime(&t).earliest()?.timestamp_millis())
}

/// Single events only: recurrence rules (RRULE) are not expanded.
pub fn parse_ics(text: &str) -> Vec<Event> {
    let unfolded = text.replace("\r\n", "\n").replace("\n ", "").replace("\n\t", "");
    let mut events = Vec::new();
    let (mut title, mut start) = (String::new(), None);
    for line in unfolded.lines() {
        if line == "BEGIN:VEVENT" {
            (title, start) = (String::new(), None);
        } else if line == "END:VEVENT" {
            if let Some(start) = start.take() {
                events.push(Event { title: title.clone(), start });
            }
        } else if let Some((key, value)) = line.split_once(':') {
            match key.split(';').next() {
                Some("SUMMARY") => title = value.replace("\\,", ",").replace("\\;", ";").replace("\\n", " "),
                Some("DTSTART") => start = parse_time(value),
                _ => {}
            }
        }
    }
    events.sort_by_key(|e| e.start);
    events
}

pub async fn upcoming(client: &reqwest::Client, url: &str) -> Result<Vec<Event>, String> {
    let url = url.replacen("webcal://", "https://", 1);
    if !url.starts_with("https://") {
        return Err("the calendar address must start with https://".into());
    }
    let mut response = client.get(&url).send().await.map_err(|e| e.to_string())?
        .error_for_status().map_err(|e| e.to_string())?;
    let mut body = Vec::new();
    while let Some(chunk) = response.chunk().await.map_err(|e| e.to_string())? {
        body.extend_from_slice(&chunk);
        if body.len() > 5_000_000 {
            return Err("calendar file is larger than 5 MB".into());
        }
    }
    let now = Utc::now().timestamp_millis();
    Ok(parse_ics(&String::from_utf8_lossy(&body))
        .into_iter()
        .filter(|e| e.start > now)
        .take(20)
        .collect())
}

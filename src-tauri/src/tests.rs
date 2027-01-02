use crate::{island, lyrics, media, online, settings::Settings, spotify, system, tools, watch};

#[test]
fn settings_are_clamped() {
    let s = Settings { scale: 99.0, opacity: f64::NAN, accent: "red;}".into(), position: "x".into(), ..Default::default() }.sanitized();
    assert_eq!((s.scale, s.opacity, s.position.as_str()), (1.5, 1.0, "center"));
    assert_eq!(s.accent, Settings::default().accent);
}

#[test]
fn settings_survive_a_round_trip_and_corruption() {
    let dir = std::env::temp_dir().join(format!("ilands-test-{}", std::process::id()));
    let path = dir.join("settings.json");
    let s = Settings { scale: 1.25, weather_city: "Medan".into(), ..Default::default() };
    s.save(&path).unwrap();
    assert_eq!(Settings::load(&path), s);
    std::fs::write(&path, "{broken").unwrap();
    assert_eq!(Settings::load(&path), Settings::default());
    assert!(path.with_extension("json.bak").exists());
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn island_is_placed_on_screen() {
    assert_eq!(island::place(1920, 0, 1920, 400, "center", 0, 0), (2680, 0));
    assert_eq!(island::place(0, 0, 1920, 400, "right", 500, 8), (1520, 8));
    assert_eq!(island::place(0, 0, 300, 400, "center", -10, 0), (0, 0));
}

#[test]
fn lrc_parsing() {
    let lines = lyrics::parse_lrc("[ar:x]\n[00:12.50]Hello\n[00:05.00][01:00.00]Again\nplain");
    let got: Vec<_> = lines.iter().map(|l| (l.time_ms, l.text.as_str())).collect();
    assert_eq!(got, [(5000, "Again"), (12500, "Hello"), (60000, "Again")]);
}

#[test]
fn media_actions_are_allow_listed() {
    assert_eq!(media::parse_action("seek", Some(5)), Ok(media::Action::Seek(5)));
    assert!(media::parse_action("seek", None).is_err());
    assert!(media::parse_action("rm -rf", None).is_err());
}

#[test]
fn spotify_callback_checks_state() {
    let ok = "GET /callback?code=abc&state=s1 HTTP/1.1";
    assert_eq!(spotify::parse_callback(ok, "s1"), Ok("abc".into()));
    assert!(spotify::parse_callback(ok, "other").is_err());
    // RFC 7636 appendix B
    assert_eq!(spotify::challenge("dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk"), "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM");
}

#[test]
fn ics_parsing() {
    let ics = "BEGIN:VEVENT\r\nSUMMARY:Team\\, sync\r\nDTSTART:20300101T090000Z\r\nEND:VEVENT\r\n";
    assert_eq!(online::parse_ics(ics), [online::Event { title: "Team, sync".into(), start: 1893488400000 }]);
}

#[test]
fn helpers() {
    assert_eq!(system::first_percent("Volume: front-left: 26214 / 40% / -23 dB"), Some(40));
    assert_eq!(system::first_percent("none"), None);
    assert!(watch::is_partial(std::path::Path::new("a.zip.crdownload")));
    assert_eq!(watch::preview("a\n  b c", 3), "a b…");
}

#[test]
fn download_completion_is_detected() {
    let dir = std::env::temp_dir().join(format!("ilands-dl-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("f.zip.part"), b"1234").unwrap();
    let mut w = watch::Watcher::default();
    assert_eq!(w.downloads(&dir), [watch::Transfer { name: "f.zip".into(), bytes: 4, done: false }]);
    std::fs::rename(dir.join("f.zip.part"), dir.join("f.zip")).unwrap();
    assert!(w.downloads(&dir)[0].done);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn ai_and_currency_inputs_are_checked() {
    assert_eq!(tools::currency_code("idr"), Ok("IDR".into()));
    assert!(tools::currency_code("usd/../x").is_err());
    assert!(tools::instruction("delete", "Indonesia").is_err());
    let s = Settings { ai_model: "../x?key=1".into(), ..Default::default() }.sanitized();
    assert_eq!(s.ai_model, "..xkey1");
    let body = serde_json::json!({ "candidates": [{ "content": { "parts": [{ "text": "Halo " }, { "text": "dunia\n" }] } }] });
    assert_eq!(tools::answer_text(&body).as_deref(), Some("Halo dunia"));
    assert_eq!(tools::answer_text(&serde_json::json!({})), None);
}

#[test]
fn shelf_keeps_newest_first_without_duplicates() {
    let dir = std::env::temp_dir();
    let (a, b) = (dir.join("a.txt"), dir.join("b.txt"));
    let shelf = tools::shelf_add(vec![a.clone(), b.clone()], &[b.clone(), "relative.txt".into()]);
    assert_eq!(shelf, [b, a]);
    let many: Vec<_> = (0..40).map(|i| dir.join(i.to_string())).collect();
    assert_eq!(tools::shelf_add(Vec::new(), &many).len(), tools::SHELF_LIMIT);
}

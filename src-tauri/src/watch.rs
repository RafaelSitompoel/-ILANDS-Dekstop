//! Opt-in watchers: clipboard, downloads, screenshots, app launches.
use serde::Serialize;
use std::{collections::{HashMap, HashSet}, path::{Path, PathBuf}, time::SystemTime};

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Transfer {
    pub name: String,
    /// Bytes on disk so far. Browsers do not publish the final size, so there is no percentage.
    pub bytes: u64,
    pub done: bool,
}

pub fn is_partial(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| ["part", "crdownload", "download", "partial"].contains(&e.to_ascii_lowercase().as_str()))
}

fn files(dir: &Path) -> impl Iterator<Item = (PathBuf, u64)> {
    std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| Some((e.path(), e.metadata().ok()?.len())))
}

#[derive(Default)]
pub struct Watcher {
    partial: HashMap<PathBuf, u64>,
    screenshots: Option<HashSet<PathBuf>>,
    processes: Option<HashSet<String>>,
    clipboard: Option<String>,
    board: Option<arboard::Clipboard>,
}

impl Watcher {
    pub fn downloads(&mut self, dir: &Path) -> Vec<Transfer> {
        let now: HashMap<PathBuf, u64> = files(dir).filter(|(p, _)| is_partial(p)).collect();
        let name = |p: &Path| p.file_stem().unwrap_or_default().to_string_lossy().into_owned();
        let mut out: Vec<Transfer> =
            now.iter().map(|(p, b)| Transfer { name: name(p), bytes: *b, done: false }).collect();
        for (path, bytes) in &self.partial {
            // Gone and the final file exists means it finished rather than being cancelled.
            if !now.contains_key(path) && path.with_extension("").exists() {
                out.push(Transfer { name: name(path), bytes: *bytes, done: true });
            }
        }
        self.partial = now;
        out
    }

    pub fn new_screenshots(&mut self, dir: &Path) -> Vec<String> {
        let now: HashSet<PathBuf> = files(dir)
            .filter(|(p, _)| {
                p.extension().is_some_and(|e| e.eq_ignore_ascii_case("png") || e.eq_ignore_ascii_case("jpg"))
            })
            .map(|(p, _)| p)
            .collect();
        let recent = |p: &PathBuf| {
            std::fs::metadata(p)
                .and_then(|m| m.modified())
                .is_ok_and(|t| SystemTime::now().duration_since(t).is_ok_and(|d| d.as_secs() < 60))
        };
        let new = match &self.screenshots {
            Some(old) => now
                .difference(old)
                .filter(|p| recent(p))
                .map(|p| p.file_name().unwrap_or_default().to_string_lossy().into_owned())
                .collect(),
            None => Vec::new(),
        };
        self.screenshots = Some(now);
        new
    }

    pub fn launched(&mut self, system: &mut sysinfo::System) -> Vec<String> {
        system.refresh_processes(sysinfo::ProcessesToUpdate::All, true);
        let now: HashSet<String> = system
            .processes()
            .values()
            // Skip threads and helper processes that share the parent's name.
            .filter(|p| p.thread_kind().is_none())
            .filter_map(|p| p.exe()?.file_stem().map(|s| s.to_string_lossy().into_owned()))
            .collect();
        let new = match &self.processes {
            Some(old) => now.difference(old).take(3).cloned().collect(),
            None => Vec::new(),
        };
        self.processes = Some(now);
        new
    }

    /// Returns a short preview when the clipboard text changes. Nothing is stored on disk.
    pub fn clipboard(&mut self) -> Option<String> {
        if self.board.is_none() {
            self.board = arboard::Clipboard::new().ok();
        }
        let text = self.board.as_mut()?.get_text().ok()?;
        let changed = self.clipboard.as_ref().is_some_and(|old| *old != text);
        self.clipboard = Some(text.clone());
        (changed && !text.trim().is_empty()).then(|| preview(&text, 80))
    }
}

pub fn preview(text: &str, max: usize) -> String {
    let flat = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if flat.chars().count() <= max {
        flat
    } else {
        flat.chars().take(max).collect::<String>() + "…"
    }
}

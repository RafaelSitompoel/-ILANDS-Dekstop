//! Island window placement.
use crate::settings::Settings;
use tauri::{LogicalSize, Monitor, PhysicalPosition, WebviewWindow};

/// Top-left corner (physical px) for a window of `width` on a monitor.
pub fn place(mon_x: i32, mon_y: i32, mon_w: u32, width: u32, position: &str, dx: i32, dy: i32) -> (i32, i32) {
    let free = mon_w.saturating_sub(width) as i32;
    let base = match position {
        "left" => 12,
        "right" => free - 12,
        _ => free / 2,
    };
    (mon_x + (base + dx).clamp(0, free), mon_y + dy)
}

fn monitor_for(win: &WebviewWindow, name: &Option<String>) -> Option<Monitor> {
    let all = win.available_monitors().ok()?;
    name.as_ref()
        .and_then(|n| all.iter().find(|m| m.name() == Some(n)).cloned())
        .or_else(|| win.primary_monitor().ok().flatten())
        .or_else(|| all.into_iter().next())
}

/// Resize to the requested logical size and re-anchor to the top of the chosen monitor.
pub fn layout(win: &WebviewWindow, settings: &Settings, width: f64, height: f64) -> Result<(), String> {
    let width = width.clamp(120.0, 1100.0);
    let height = height.clamp(32.0, 700.0);
    win.set_size(LogicalSize::new(width, height)).map_err(|e| e.to_string())?;
    let Some(mon) = monitor_for(win, &settings.monitor) else {
        return Ok(());
    };
    let scale = mon.scale_factor();
    let (x, y) = place(
        mon.position().x,
        mon.position().y,
        mon.size().width,
        (width * scale).round() as u32,
        &settings.position,
        (f64::from(settings.offset_x) * scale) as i32,
        (f64::from(settings.offset_y) * scale) as i32,
    );
    win.set_position(PhysicalPosition::new(x, y)).map_err(|e| e.to_string())
}

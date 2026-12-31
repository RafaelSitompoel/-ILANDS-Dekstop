//! System readings. A value the OS cannot provide is `None`, never a made-up number.
use serde::Serialize;
use sysinfo::{Components, System};

#[derive(Serialize, Clone, Default)]
#[serde(rename_all = "camelCase")]
pub struct Snapshot {
    pub cpu: f32,
    pub ram_used: u64,
    pub ram_total: u64,
    pub temperature: Option<f32>,
    pub battery: Option<f32>,
    pub charging: Option<bool>,
    pub wifi: Option<String>,
    pub online: bool,
    pub volume: Option<u8>,
    pub muted: Option<bool>,
    pub brightness: Option<u8>,
    pub mic_in_use: Option<bool>,
    pub camera_in_use: Option<bool>,
}

pub struct Monitor {
    system: System,
    components: Components,
}

impl Default for Monitor {
    fn default() -> Self {
        Self { system: System::new(), components: Components::new_with_refreshed_list() }
    }
}

impl Monitor {
    /// Cheap readings that run in-process.
    pub fn fast(&mut self) -> Snapshot {
        self.system.refresh_cpu_usage();
        self.system.refresh_memory();
        self.components.refresh(false);
        let temperature = self
            .components
            .iter()
            .filter_map(|c| c.temperature())
            .filter(|t| t.is_finite() && *t > 0.0)
            .fold(None, |max: Option<f32>, t| Some(max.map_or(t, |m| m.max(t))));
        let (battery, charging) = battery();
        Snapshot {
            cpu: self.system.global_cpu_usage(),
            ram_used: self.system.used_memory(),
            ram_total: self.system.total_memory(),
            temperature,
            battery,
            charging,
            ..Default::default()
        }
    }
}

fn battery() -> (Option<f32>, Option<bool>) {
    let first = starship_battery::Manager::new()
        .ok()
        .and_then(|m| m.batteries().ok()?.next()?.ok());
    match first {
        Some(b) => (
            Some(b.state_of_charge().value * 100.0),
            Some(matches!(b.state(), starship_battery::State::Charging | starship_battery::State::Full)),
        ),
        None => (None, None),
    }
}

/// Run a fixed program with fixed arguments (no shell) and capture stdout.
async fn run(program: &str, args: &[&str]) -> Option<String> {
    let mut cmd = tokio::process::Command::new(program);
    cmd.args(args).env("LC_ALL", "C").kill_on_drop(true);
    #[cfg(windows)]
    cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    let out = tokio::time::timeout(std::time::Duration::from_secs(4), cmd.output()).await.ok()?.ok()?;
    out.status.success().then(|| String::from_utf8_lossy(&out.stdout).into_owned())
}

pub async fn online() -> bool {
    let connect = tokio::net::TcpStream::connect(("1.1.1.1", 443));
    matches!(tokio::time::timeout(std::time::Duration::from_secs(2), connect).await, Ok(Ok(_)))
}

#[cfg(any(target_os = "linux", test))]
pub fn first_percent(text: &str) -> Option<u8> {
    let end = text.find('%')?;
    let digits: String = text[..end].chars().rev().take_while(char::is_ascii_digit).collect();
    digits.chars().rev().collect::<String>().parse::<u16>().ok().map(|v| v.min(255) as u8)
}

#[cfg(target_os = "linux")]
mod os {
    use super::*;

    pub async fn wifi() -> Option<String> {
        let list = run("nmcli", &["-t", "-f", "active,ssid", "dev", "wifi"]).await?;
        Some(list.lines().find_map(|l| l.strip_prefix("yes:")).unwrap_or("").to_string())
    }
    pub async fn volume() -> (Option<u8>, Option<bool>) {
        let v = run("pactl", &["get-sink-volume", "@DEFAULT_SINK@"]).await;
        let m = run("pactl", &["get-sink-mute", "@DEFAULT_SINK@"]).await;
        (v.as_deref().and_then(first_percent), m.map(|s| s.contains("yes")))
    }
    pub async fn set_volume(value: u8) -> Result<(), String> {
        run("pactl", &["set-sink-volume", "@DEFAULT_SINK@", &format!("{value}%")])
            .await.map(drop).ok_or_else(|| "pactl is not available".into())
    }
    pub async fn brightness() -> Option<u8> {
        let dir = std::fs::read_dir("/sys/class/backlight").ok()?.next()?.ok()?.path();
        let read = |f: &str| std::fs::read_to_string(dir.join(f)).ok()?.trim().parse::<f64>().ok();
        Some((read("brightness")? / read("max_brightness")? * 100.0).round() as u8)
    }
    pub async fn set_brightness(value: u8) -> Result<(), String> {
        run("brightnessctl", &["set", &format!("{value}%")])
            .await.map(drop).ok_or_else(|| "install brightnessctl to change brightness".into())
    }
    pub async fn mic_in_use() -> Option<bool> {
        Some(!run("pactl", &["list", "short", "source-outputs"]).await?.trim().is_empty())
    }
    /// Only sees processes owned by the current user.
    pub async fn camera_in_use() -> Option<bool> {
        std::path::Path::new("/dev/video0").exists().then(|| {
            std::fs::read_dir("/proc").into_iter().flatten().flatten().any(|p| {
                std::fs::read_dir(p.path().join("fd")).into_iter().flatten().flatten().any(|fd| {
                    std::fs::read_link(fd.path()).is_ok_and(|t| t.to_string_lossy().starts_with("/dev/video"))
                })
            })
        })
    }
}

#[cfg(target_os = "macos")]
mod os {
    use super::*;

    pub async fn wifi() -> Option<String> {
        let out = run("networksetup", &["-getairportnetwork", "en0"]).await?;
        Some(out.split_once(": ").map(|x| x.1.trim().to_string()).unwrap_or_default())
    }
    pub async fn volume() -> (Option<u8>, Option<bool>) {
        let v = run("osascript", &["-e", "output volume of (get volume settings)"]).await;
        let m = run("osascript", &["-e", "output muted of (get volume settings)"]).await;
        (v.and_then(|s| s.trim().parse().ok()), m.map(|s| s.trim() == "true"))
    }
    pub async fn set_volume(value: u8) -> Result<(), String> {
        run("osascript", &["-e", &format!("set volume output volume {value}")])
            .await.map(drop).ok_or_else(|| "could not set volume".into())
    }
    pub async fn brightness() -> Option<u8> { None }
    pub async fn set_brightness(_: u8) -> Result<(), String> {
        Err("macOS has no public brightness API".into())
    }
    pub async fn mic_in_use() -> Option<bool> { None }
    pub async fn camera_in_use() -> Option<bool> { None }
}

#[cfg(target_os = "windows")]
mod os {
    use super::*;
    use windows::Win32::Media::Audio::{eConsole, eRender, Endpoints::IAudioEndpointVolume, IMMDeviceEnumerator, MMDeviceEnumerator};
    use windows::Win32::System::Com::{CoCreateInstance, CoInitializeEx, CLSCTX_ALL, COINIT_MULTITHREADED};

    fn endpoint() -> windows::core::Result<IAudioEndpointVolume> {
        unsafe {
            // Already-initialised is fine.
            let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
            let devices: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
            devices.GetDefaultAudioEndpoint(eRender, eConsole)?.Activate(CLSCTX_ALL, None)
        }
    }
    pub async fn wifi() -> Option<String> {
        let out = run("netsh", &["wlan", "show", "interfaces"]).await?;
        Some(out.lines().find_map(|l| {
            let (k, v) = l.split_once(':')?;
            (k.trim() == "SSID").then(|| v.trim().to_string())
        }).unwrap_or_default())
    }
    pub async fn volume() -> (Option<u8>, Option<bool>) {
        let Ok(e) = endpoint() else { return (None, None) };
        unsafe {
            (
                e.GetMasterVolumeLevelScalar().ok().map(|v| (v * 100.0).round() as u8),
                e.GetMute().ok().map(|m| m.as_bool()),
            )
        }
    }
    pub async fn set_volume(value: u8) -> Result<(), String> {
        let e = endpoint().map_err(|e| e.to_string())?;
        unsafe { e.SetMasterVolumeLevelScalar(f32::from(value) / 100.0, std::ptr::null()) }.map_err(|e| e.to_string())
    }
    pub async fn brightness() -> Option<u8> {
        run("powershell", &["-NoProfile", "-Command",
            "(Get-CimInstance -Namespace root/WMI -ClassName WmiMonitorBrightness).CurrentBrightness"])
            .await?.lines().next()?.trim().parse().ok()
    }
    pub async fn set_brightness(value: u8) -> Result<(), String> {
        let script = format!("Get-CimInstance -Namespace root/WMI -ClassName WmiMonitorBrightnessMethods | Invoke-CimMethod -MethodName WmiSetBrightness -Arguments @{{Timeout=0;Brightness={value}}}");
        run("powershell", &["-NoProfile", "-Command", &script])
            .await.map(drop).ok_or_else(|| "this display does not support software brightness".into())
    }
    /// Windows records an app's stop time as 0 while it is using the device.
    fn in_use(device: &str) -> Option<bool> {
        use winreg::{enums::HKEY_CURRENT_USER, RegKey};
        let root = RegKey::predef(HKEY_CURRENT_USER)
            .open_subkey(format!("Software\\Microsoft\\Windows\\CurrentVersion\\CapabilityAccessManager\\ConsentStore\\{device}"))
            .ok()?;
        fn active(key: &RegKey, depth: u8) -> bool {
            key.get_value::<u64, _>("LastUsedTimeStop").is_ok_and(|v| v == 0)
                || (depth < 2 && key.enum_keys().flatten().filter_map(|n| key.open_subkey(n).ok()).any(|k| active(&k, depth + 1)))
        }
        Some(active(&root, 0))
    }
    pub async fn mic_in_use() -> Option<bool> { in_use("microphone") }
    pub async fn camera_in_use() -> Option<bool> { in_use("webcam") }
}

pub use os::{brightness, camera_in_use, mic_in_use, set_brightness, set_volume, volume, wifi};

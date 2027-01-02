import { invoke } from "@tauri-apps/api/core";

export type Widget = "calendar" | "battery" | "clock" | "countdown" | "water" | "none" | "weather" | "prayer" | "moon" | "focus" | "tasks";

export interface Settings {
  theme: "dark" | "light" | "system";
  accent: string;
  style: "notch" | "capsule";
  scale: number;
  opacity: number;
  blur: number;
  lighting: boolean;
  animation: "spring" | "smooth" | "none";
  durationMs: number;
  hoverExpand: boolean;
  position: "center" | "left" | "right";
  offsetX: number;
  offsetY: number;
  monitor: string | null;
  alwaysOnTop: boolean;
  autostart: boolean;
  startHidden: boolean;
  shortcutToggle: string;
  shortcutExpand: string;
  shortcutPlay: string;
  shortcutNote: string;
  shortcutAsk: string;
  widgetLeft: Widget;
  widgetRight: Widget;
  countdownDate: string;
  countdownLabel: string;
  worldZone: string;
  waterGoal: number;
  prayerCity: string;
  prayerMethod: "kemenag" | "mwl" | "isna" | "egypt" | "makkah";
  prayerNotify: boolean;
  pomodoroFocus: number;
  pomodoroBreak: number;
  floatingLyrics: boolean;
  aiModel: string;
  translateTo: string;
  mediaEnabled: boolean;
  spotifyClientId: string;
  lyricsEnabled: boolean;
  lyricsSource: "lrclib" | "local" | "off";
  lyricsFolder: string;
  lyricsOffsetMs: number;
  notificationsEnabled: boolean;
  notificationCapture: boolean;
  notificationSound: boolean;
  notificationHistory: number;
  systemEnabled: boolean;
  refreshSecs: number;
  clipboardWatch: boolean;
  downloadsWatch: boolean;
  screenshotWatch: boolean;
  appLaunchWatch: boolean;
  privacyIndicators: boolean;
  weatherCity: string;
  calendarUrl: string;
  reminderLeadMin: number;
  autoUpdateCheck: boolean;
  updateIntervalHours: number;
  remindLaterHours: number;
}

export interface Track {
  source: "os" | "spotify-api";
  player: string;
  title: string;
  artist: string;
  album: string;
  art: string | null;
  durationMs: number;
  positionMs: number;
  playing: boolean;
  shuffle: boolean | null;
}

export interface SystemInfo {
  cpu: number;
  ramUsed: number;
  ramTotal: number;
  temperature: number | null;
  battery: number | null;
  charging: boolean | null;
  wifi: string | null;
  online: boolean;
  volume: number | null;
  muted: boolean | null;
  brightness: number | null;
  micInUse: boolean | null;
  cameraInUse: boolean | null;
}

export interface LyricLine { timeMs: number; text: string }
export interface Lyrics { synced: LyricLine[]; plain: string; source: string; instrumental: boolean }
export interface Weather { city: string; temperature: number; code: number }
export interface CalendarEvent { title: string; start: number }
export interface UpdateInfo { current: string; latest: string; notes: string; security: boolean }
export interface Capabilities {
  os: string;
  notificationCapture: boolean;
  brightness: boolean;
  privacyIndicators: boolean;
  nativeBlur: boolean;
}
export interface Transfer { name: string; bytes: number; done: boolean }
export interface Rate { rate: number; date: string }
export interface Place { name: string; latitude: number; longitude: number }
export interface ShelfItem { path: string; name: string; exists: boolean }
export type AiTask = "ask" | "translate" | "summarize" | "fix";

export const api = {
  getSettings: () => invoke<Settings>("get_settings"),
  saveSettings: (settings: Settings) => invoke<Settings>("save_settings", { settings }),
  resetSettings: () => invoke<Settings>("reset_settings"),
  layout: (width: number, height: number) => invoke<void>("layout_island", { width, height }),
  monitors: () => invoke<[string, number, number][]>("list_monitors"),
  openSettings: () => invoke<void>("open_settings"),
  hide: () => invoke<void>("hide_island"),
  quit: () => invoke<void>("quit"),
  media: (action: string, value?: number) => invoke<void>("media_control", { action, value }),
  lyrics: (t: Track) =>
    invoke<Lyrics | null>("get_lyrics", { title: t.title, artist: t.artist, album: t.album, durationMs: t.durationMs }),
  spotifyStatus: () => invoke<boolean>("spotify_status"),
  spotifyLogin: () => invoke<void>("spotify_login"),
  spotifyLogout: () => invoke<void>("spotify_logout"),
  setVolume: (value: number) => invoke<void>("set_volume", { value }),
  setBrightness: (value: number) => invoke<void>("set_brightness", { value }),
  weather: () => invoke<Weather | null>("get_weather"),
  events: () => invoke<CalendarEvent[]>("get_events"),
  checkUpdate: () => invoke<UpdateInfo | null>("check_update"),
  installUpdate: () => invoke<void>("install_update"),
  setAutostart: (enabled: boolean) => invoke<void>("set_autostart", { enabled }),
  capabilities: () => invoke<Capabilities>("capabilities"),
  rate: (from: string, to: string) => invoke<Rate>("convert_rate", { from, to }),
  prayerPlace: () => invoke<Place | null>("prayer_place"),
  aiStatus: () => invoke<boolean>("ai_status"),
  setAiKey: (key: string) => invoke<void>("set_ai_key", { key }),
  ask: (task: AiTask, text: string) => invoke<string>("ask_ai", { task, text }),
  shelf: () => invoke<ShelfItem[]>("shelf_list"),
  shelfOpen: (path: string, reveal: boolean) => invoke<void>("shelf_open", { path, reveal }),
  shelfRemove: (path: string) => invoke<void>("shelf_remove", { path }),
};

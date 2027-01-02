/** Declarative description of the 18 settings categories. */
import type { Capabilities, Settings } from "../services/api";

export interface Field {
  key: keyof Settings;
  label: string;
  type: "toggle" | "select" | "range" | "number" | "text" | "color" | "url" | "date" | "shortcut" | "monitor";
  hint?: string;
  options?: [string, string][];
  min?: number;
  max?: number;
  step?: number;
  needs?: Exclude<keyof Capabilities, "os">;
}
export interface Section { title: string; note?: string; fields: Field[] }

const toggle = (key: keyof Settings, label: string, hint?: string): Field => ({ key, label, type: "toggle", hint });
const range = (key: keyof Settings, label: string, min: number, max: number, step: number): Field => ({ key, label, type: "range", min, max, step });
const select = (key: keyof Settings, label: string, options: [string, string][]): Field => ({ key, label, type: "select", options });

const widgets: [string, string][] = [["calendar", "Kalender minggu ini"], ["battery", "Baterai"], ["clock", "Jam dunia"], ["countdown", "Hitung mundur"], ["water", "Minum air"], ["weather", "Cuaca"], ["prayer", "Waktu shalat"], ["tasks", "Tugas hari ini"], ["focus", "Fokus hari ini"], ["moon", "Fase bulan"], ["none", "Kosong"]];

export const sections: Section[] = [
  { title: "Umum", fields: [
    toggle("alwaysOnTop", "Selalu di atas"),
    toggle("hoverExpand", "Buka saat kursor diarahkan"),
    { key: "weatherCity", label: "Kota cuaca", type: "text", hint: "Kosongkan untuk mematikan cuaca" },
    { key: "calendarUrl", label: "Alamat kalender (.ics)", type: "url", hint: "https:// atau webcal://. Acara berulang belum didukung." },
    { key: "reminderLeadMin", label: "Ingatkan sebelum acara (menit)", type: "number", min: 0, max: 1440 },
  ] },
  { title: "Tampilan", fields: [
    select("theme", "Tema", [["dark", "Gelap"], ["light", "Terang"], ["system", "Ikuti sistem"]]),
    { key: "accent", label: "Warna aksen", type: "color" },
    select("style", "Bentuk", [["notch", "Notch menempel"], ["capsule", "Kapsul melayang"]]),
    range("scale", "Ukuran", 0.75, 1.5, 0.05),
    select("widgetLeft", "Widget kiri", widgets),
    select("widgetRight", "Widget kanan", widgets),
    { key: "countdownLabel", label: "Nama hitung mundur", type: "text" },
    { key: "countdownDate", label: "Tanggal hitung mundur", type: "date" },
    select("worldZone", "Zona jam dunia", ["Europe/London", "America/New_York", "Asia/Tokyo", "Asia/Jakarta", "Asia/Dubai", "Australia/Sydney"].map((z) => [z, z.split("/")[1].replace("_", " ")] as [string, string])),
    { key: "waterGoal", label: "Target minum (gelas)", type: "number", min: 1, max: 30 },
  ] },
  { title: "Shalat & Fokus", note: "Waktu shalat dihitung di komputer ini dari lokasi kota. Cocokkan dengan jadwal resmi setempat.", fields: [
    { key: "prayerCity", label: "Kota untuk waktu shalat", type: "text", hint: "Contoh: Medan. Kosongkan untuk mematikan." },
    select("prayerMethod", "Metode", [["kemenag", "Kemenag (Indonesia)"], ["mwl", "Muslim World League"], ["isna", "ISNA (Amerika Utara)"], ["egypt", "Mesir"], ["makkah", "Umm al-Qura (Makkah)"]]),
    toggle("prayerNotify", "Ingatkan saat masuk waktu"),
    { key: "pomodoroFocus", label: "Pomodoro: fokus (menit)", type: "number", min: 1, max: 120 },
    { key: "pomodoroBreak", label: "Pomodoro: istirahat (menit)", type: "number", min: 1, max: 60 },
  ] },
  { title: "AI & Terjemahan", note: "Memakai API key Gemini milik Anda. Teks yang Anda kirim diproses Google. Hitungan dan kurs tidak memakai AI.", fields: [
    { key: "aiModel", label: "Model Gemini", type: "text", hint: "Bawaan: gemini-flash-latest" },
    select("translateTo", "Terjemahkan ke", ["Indonesia", "Inggris", "Jepang", "Korea", "Arab", "Mandarin"].map((l) => [l, l] as [string, string])),
  ] },
  { title: "Posisi Island", fields: [
    select("position", "Posisi", [["center", "Tengah"], ["left", "Kiri"], ["right", "Kanan"]]),
    range("offsetX", "Geser horizontal", -1000, 1000, 5),
    range("offsetY", "Jarak dari atas", 0, 200, 1),
  ] },
  { title: "Animasi", fields: [
    select("animation", "Gaya animasi", [["spring", "Spring"], ["smooth", "Halus"], ["none", "Tanpa animasi"]]),
    range("durationMs", "Durasi (ms)", 100, 1500, 20),
  ] },
  { title: "Efek Kaca", note: "Blur desktop asli hanya tersedia di macOS (bentuk kapsul). Di Windows dan Linux dipakai transparansi dengan gradasi.", fields: [
    range("opacity", "Opasitas", 0.3, 1, 0.05),
    range("blur", "Blur", 0, 60, 1),
    toggle("lighting", "Pencahayaan dinamis"),
  ] },
  { title: "Musik", note: "Windows: semua pemutar yang memakai kontrol media sistem. Linux: pemutar MPRIS. macOS: Spotify dan Music.", fields: [
    toggle("mediaEnabled", "Pemutar musik"),
  ] },
  { title: "Spotify", note: "Opsional. Untuk perangkat Spotify lain. Buat aplikasi di dashboard Spotify dengan Redirect URI http://127.0.0.1:43821/callback. Kontrol pemutaran butuh Premium.", fields: [
    { key: "spotifyClientId", label: "Spotify Client ID", type: "text" },
  ] },
  { title: "Lirik", note: "API Spotify tidak menyediakan lirik. Sumbernya LRCLIB (basis data komunitas) atau file .lrc Anda.", fields: [
    toggle("lyricsEnabled", "Tampilkan lirik"),
    toggle("floatingLyrics", "Lirik melayang di layar", "Jendela kecil di bawah layar yang bisa digeser."),
    select("lyricsSource", "Sumber", [["lrclib", "File lokal lalu LRCLIB"], ["local", "Hanya file lokal"], ["off", "Mati"]]),
    { key: "lyricsFolder", label: "Folder file .lrc", type: "text", hint: "Nama file: Artis - Judul.lrc" },
    range("lyricsOffsetMs", "Koreksi waktu (ms)", -5000, 5000, 100),
  ] },
  { title: "Notifikasi", fields: [
    toggle("notificationsEnabled", "Notifikasi di island"),
    toggle("notificationSound", "Suara"),
    { key: "notificationHistory", label: "Jumlah riwayat", type: "number", min: 0, max: 500 },
    { ...toggle("notificationCapture", "Tampilkan notifikasi aplikasi lain", "Khusus Linux. Mulai ulang Atol setelah diaktifkan."), needs: "notificationCapture" },
  ] },
  { title: "Pemantauan Sistem", fields: [
    toggle("systemEnabled", "Pantau CPU, RAM, baterai, jaringan"),
    { key: "refreshSecs", label: "Interval (detik)", type: "number", min: 1, max: 60 },
  ] },
  { title: "Pintasan Keyboard", note: "Klik kolom lalu tekan kombinasi. Backspace untuk menghapus. Di Wayland, pintasan global bisa tidak bekerja.", fields: [
    { key: "shortcutToggle", label: "Sembunyikan / tampilkan", type: "shortcut" },
    { key: "shortcutExpand", label: "Buka / ciutkan", type: "shortcut" },
    { key: "shortcutPlay", label: "Putar / jeda", type: "shortcut" },
    { key: "shortcutNote", label: "Catatan baru", type: "shortcut" },
    { key: "shortcutAsk", label: "Tanya AI", type: "shortcut" },
  ] },
  { title: "Startup", fields: [
    toggle("autostart", "Jalankan saat login"),
    toggle("startHidden", "Mulai tersembunyi", "Tampilkan lewat ikon tray atau pintasan."),
  ] },
  { title: "Multi-Monitor", fields: [{ key: "monitor", label: "Tampilkan di", type: "monitor" }] },
  { title: "Privasi", note: "Fitur yang membaca data aplikasi lain mati secara bawaan. Semua diproses di komputer Anda.", fields: [
    toggle("clipboardWatch", "Notifikasi clipboard"),
    toggle("downloadsWatch", "Pantau folder Unduhan", "Ukuran yang terunduh, tanpa persentase."),
    toggle("screenshotWatch", "Notifikasi screenshot"),
    toggle("appLaunchWatch", "Notifikasi aplikasi dibuka"),
    { ...toggle("privacyIndicators", "Indikator mikrofon dan kamera"), needs: "privacyIndicators" },
  ] },
  { title: "Pembaruan", fields: [
    toggle("autoUpdateCheck", "Periksa otomatis"),
    { key: "updateIntervalHours", label: "Interval (jam)", type: "number", min: 1, max: 168 },
    { key: "remindLaterHours", label: "Ingatkan lagi setelah (jam)", type: "number", min: 1, max: 168 },
  ] },
  { title: "Tentang", fields: [] },
];

/** Notifications, timers and reminders. History persists in the island webview. */
import { defineStore } from "pinia";
import { isPermissionGranted, requestPermission, sendNotification } from "@tauri-apps/plugin-notification";
import { useSettings } from "./settings";
import * as timers from "../services/timers";
import type { CalendarEvent } from "../services/api";

export interface Note { id: number; app: string; title: string; body: string; at: number }
export interface Reminder { id: number; title: string; at: number }

function load<T>(key: string, fallback: T): T {
  try { return JSON.parse(localStorage.getItem(key) ?? "") as T; } catch { return fallback; }
}
function store(key: string, value: unknown) {
  try { localStorage.setItem(key, JSON.stringify(value)); } catch { /* storage full or blocked */ }
}

/** Clipboard previews can hold secrets, so they stay in memory only. */
export const persistable = (notes: Note[]) => notes.filter((n) => n.app !== "Clipboard");

function beep() {
  const ctx = new AudioContext();
  const osc = ctx.createOscillator();
  const gain = ctx.createGain();
  osc.frequency.value = 880;
  gain.gain.setValueAtTime(0.08, ctx.currentTime);
  gain.gain.exponentialRampToValueAtTime(0.001, ctx.currentTime + 0.35);
  osc.connect(gain).connect(ctx.destination);
  osc.start();
  osc.stop(ctx.currentTime + 0.35);
  osc.onended = () => ctx.close();
}

export const useActivity = defineStore("activity", {
  state: () => ({
    history: load<Note[]>("history", []),
    reminders: load<Reminder[]>("reminders", []),
    fired: load<string[]>("fired", []),
    banner: null as Note | null,
    timer: load<timers.Timer>("timer", timers.idle()),
    stopwatch: load<timers.Stopwatch>("stopwatch", timers.zero()),
  }),
  getters: {
    grouped(state): [string, Note[]][] {
      const groups = new Map<string, Note[]>();
      for (const n of state.history) groups.set(n.app, [...(groups.get(n.app) ?? []), n]);
      return [...groups];
    },
  },
  actions: {
    push(app: string, title: string, body: string) {
      const s = useSettings().value;
      if (!s?.notificationsEnabled) return;
      const note = { id: Date.now() + Math.random(), app, title, body, at: Date.now() };
      this.history = [note, ...this.history].slice(0, s.notificationHistory);
      store("history", persistable(this.history));
      this.banner = note;
      if (s.notificationSound) beep();
      setTimeout(() => { if (this.banner?.id === note.id) this.banner = null; }, 6000);
    },
    /** Also raise a native OS notification, for things the user must not miss. */
    async alert(title: string, body: string) {
      this.push("ILANDS", title, body);
      if (!useSettings().value?.notificationsEnabled) return;
      const ok = (await isPermissionGranted()) || (await requestPermission()) === "granted";
      if (ok) sendNotification({ title, body });
    },
    dismiss(id: number) {
      this.history = this.history.filter((n) => n.id !== id);
      if (this.banner?.id === id) this.banner = null;
      store("history", persistable(this.history));
    },
    clear() { this.history = []; this.banner = null; store("history", []); },
    addReminder(title: string, at: number) {
      if (!title.trim() || !(at > Date.now())) return false;
      this.reminders = [...this.reminders, { id: Date.now(), title: title.trim(), at }].sort((a, b) => a.at - b.at);
      store("reminders", this.reminders);
      return true;
    },
    removeReminder(id: number) {
      this.reminders = this.reminders.filter((r) => r.id !== id);
      store("reminders", this.reminders);
    },
    setTimer(t: timers.Timer) { this.timer = t; store("timer", t); },
    setStopwatch(s: timers.Stopwatch) { this.stopwatch = s; store("stopwatch", s); },
    tick(now: number, events: CalendarEvent[]) {
      if (this.timer.endsAt && now >= this.timer.endsAt) {
        this.setTimer(timers.idle());
        void this.alert("Timer selesai", "Waktu Anda sudah habis.");
      }
      for (const r of this.reminders.filter((r) => r.at <= now)) {
        this.removeReminder(r.id);
        void this.alert("Pengingat", r.title);
      }
      const lead = (useSettings().value?.reminderLeadMin ?? 10) * 60_000;
      for (const e of events) {
        const key = `${e.start}:${e.title}`;
        if (e.start > now && e.start - now <= lead && !this.fired.includes(key)) {
          this.fired = [...this.fired, key].slice(-100);
          store("fired", this.fired);
          void this.alert("Kalender", `${e.title} · ${new Date(e.start).toLocaleTimeString([], { hour: "2-digit", minute: "2-digit" })}`);
        }
      }
    },
  },
});

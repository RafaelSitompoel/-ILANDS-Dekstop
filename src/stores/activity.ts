/** Notifications, timers and reminders. History persists in the island webview. */
import { defineStore } from "pinia";
import { isPermissionGranted, requestPermission, sendNotification } from "@tauri-apps/plugin-notification";
import { useSettings } from "./settings";
import * as timers from "../services/timers";
import type { CalendarEvent, Place } from "../services/api";
import { dueNow, isoDate, type Task } from "../services/tasks";
import { prayerTimes } from "../services/prayer";

export interface FocusDay { sessions: number; minutes: number }
export interface Pomodoro { phase: "focus" | "break"; timer: timers.Timer; minutes: number }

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
    tasks: load<Task[]>("tasks", []),
    focus: load<Record<string, FocusDay>>("focus", {}),
    pomodoro: load<Pomodoro>("pomodoro", { phase: "focus", timer: timers.idle(), minutes: 0 }),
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
      this.push("Atol", title, body);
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
    addTask(title: string, date: string, time: string) {
      if (!title.trim() || !date) return false;
      // A time already behind us is recorded without ringing straight away.
      const past = !!time && new Date(`${date}T${time}`).getTime() <= Date.now();
      this.saveTasks([...this.tasks, { id: Date.now(), title: title.trim().slice(0, 120), date, time, done: false, notified: past }]);
      return true;
    },
    toggleTask(id: number) { this.saveTasks(this.tasks.map((t) => (t.id === id ? { ...t, done: !t.done } : t))); },
    removeTask(id: number) { this.saveTasks(this.tasks.filter((t) => t.id !== id)); },
    saveTasks(tasks: Task[]) { this.tasks = tasks; store("tasks", tasks); },
    startPomodoro(phase: "focus" | "break", minutes: number) { this.setPomodoro({ phase, minutes, timer: timers.startTimer(minutes * 60_000, Date.now()) }); },
    setPomodoro(p: Pomodoro) { this.pomodoro = p; store("pomodoro", p); },
    setTimer(t: timers.Timer) { this.timer = t; store("timer", t); },
    setStopwatch(s: timers.Stopwatch) { this.stopwatch = s; store("stopwatch", s); },
    tick(now: number, events: CalendarEvent[], place: Place | null = null) {
      const settings = useSettings().value;
      const due = dueNow(this.tasks, now);
      if (due.length) {
        this.saveTasks(this.tasks.map((t) => (due.some((d) => d.id === t.id) ? { ...t, notified: true } : t)));
        for (const t of due) void this.alert("Tugas", t.title);
      }
      const p = this.pomodoro;
      if (p.timer.endsAt && now >= p.timer.endsAt) {
        if (p.phase === "focus") {
          const day = isoDate(new Date(p.timer.endsAt));
          const before = this.focus[day] ?? { sessions: 0, minutes: 0 };
          this.focus = { ...this.focus, [day]: { sessions: before.sessions + 1, minutes: before.minutes + p.minutes } };
          store("focus", this.focus);
        }
        this.setPomodoro({ phase: p.phase === "focus" ? "break" : "focus", minutes: 0, timer: timers.idle() });
        void this.alert("Pomodoro", p.phase === "focus" ? "Fokus selesai. Saatnya istirahat." : "Istirahat selesai. Lanjut fokus.");
      }
      if (place && settings?.prayerNotify) {
        for (const prayer of prayerTimes(new Date(now), place.latitude, place.longitude, settings.prayerMethod)) {
          const key = `prayer:${prayer.at}`;
          // Only within two minutes, so starting the app late does not ring for the whole day.
          if (now >= prayer.at && now - prayer.at < 120_000 && !this.fired.includes(key)) {
            this.fired = [...this.fired, key].slice(-100);
            store("fired", this.fired);
            void this.alert("Shalat", `Waktu ${prayer.name} di ${place.name}`);
          }
        }
      }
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

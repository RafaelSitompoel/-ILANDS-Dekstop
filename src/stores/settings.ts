import { defineStore } from "pinia";
import { listen } from "@tauri-apps/api/event";
import { api, type Settings } from "../services/api";

export function applyTheme(s: Settings) {
  const dark = s.theme === "dark" || (s.theme === "system" && matchMedia("(prefers-color-scheme: dark)").matches);
  const root = document.documentElement;
  root.dataset.theme = dark ? "dark" : "light";
  root.style.setProperty("--accent", s.accent);
  root.style.setProperty("--opacity", String(s.opacity));
  root.style.setProperty("--blur", `${s.blur}px`);
  root.style.setProperty("--dur", s.animation === "none" ? "0ms" : `${s.durationMs}ms`);
  root.style.setProperty("--ease", s.animation === "spring" ? "cubic-bezier(.32,1.35,.45,1)" : "cubic-bezier(.4,0,.2,1)");
}

export const useSettings = defineStore("settings", {
  state: () => ({ value: null as Settings | null, error: "" }),
  actions: {
    async init() {
      this.value = await api.getSettings();
      applyTheme(this.value);
      await listen<Settings>("settings-changed", (e) => { this.value = e.payload; applyTheme(e.payload); });
      matchMedia("(prefers-color-scheme: dark)").addEventListener("change", () => this.value && applyTheme(this.value));
    },
    async patch(change: Partial<Settings>) {
      if (!this.value) return;
      const next = { ...this.value, ...change };
      this.value = next;
      applyTheme(next);
      try {
        this.value = await api.saveSettings(next);
        this.error = "";
      } catch (e) {
        this.error = String(e);
      }
    },
  },
});

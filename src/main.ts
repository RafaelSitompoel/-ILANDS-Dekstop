import { createApp } from "vue";
import { createPinia } from "pinia";
import Island from "./views/Island.vue";
import FloatingLyrics from "./views/FloatingLyrics.vue";
import SettingsView from "./settings/SettingsView.vue";
import { useSettings } from "./stores/settings";
import "./assets/main.css";

const view = new URLSearchParams(location.search).get("view") ?? "island";
document.documentElement.dataset.view = view;

const app = createApp(view === "settings" ? SettingsView : view === "lyrics" ? FloatingLyrics : Island).use(createPinia());
useSettings().init().then(
  () => app.mount("#app"),
  (e) => {
    // Never leave a silent white window behind.
    document.body.style.cssText = "background:#000;color:#fff;padding:16px";
    document.body.textContent = `Atol tidak bisa dimulai: ${e}`;
  },
);

import { createApp } from "vue";
import { createPinia } from "pinia";
import Island from "./views/Island.vue";
import SettingsView from "./settings/SettingsView.vue";
import { useSettings } from "./stores/settings";
import "./assets/main.css";

const isSettings = new URLSearchParams(location.search).get("view") === "settings";
document.documentElement.dataset.view = isSettings ? "settings" : "island";

const app = createApp(isSettings ? SettingsView : Island).use(createPinia());
useSettings().init().then(
  () => app.mount("#app"),
  (e) => { document.body.textContent = `ILANDS could not start: ${e}`; },
);

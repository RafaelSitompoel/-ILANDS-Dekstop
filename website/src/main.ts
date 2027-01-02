import { createApp, type Component } from "vue";
import App from "./App.vue";
import Home from "./views/Home.vue";
import Features from "./views/Features.vue";
import Download from "./views/Download.vue";
import News from "./views/News.vue";
import Help from "./views/Help.vue";
import Privacy from "./views/Privacy.vue";
import "./assets/site.css";

const views: Record<string, Component> = { home: Home, features: Features, download: Download, news: News, help: Help, privacy: Privacy };
const name = document.body.dataset.page ?? "home";
createApp(App, { view: views[name] ?? Home, name }).mount("#app");

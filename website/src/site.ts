/** Page links and the ID/EN switch shared by every page. */
import { ref, watchEffect } from "vue";

export type Lang = "id" | "en";
export const root = document.body.dataset.root ?? "./";

function saved(): Lang {
  try { return localStorage.getItem("lang") === "en" ? "en" : "id"; } catch { return "id"; }
}
export const lang = ref<Lang>(saved());
watchEffect(() => {
  document.documentElement.lang = lang.value;
  try { localStorage.setItem("lang", lang.value); } catch { /* private window */ }
});

/** Pick the text for the current language. */
export const t = (id: string, en: string) => (lang.value === "id" ? id : en);
export const page = (folder: string) => (folder ? `${root}${folder}/` : root);
export const asset = (name: string) => `${root}${name}`;

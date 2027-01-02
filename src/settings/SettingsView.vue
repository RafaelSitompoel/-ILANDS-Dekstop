<script setup lang="ts">
import { computed, onMounted, ref } from "vue";
import { getVersion } from "@tauri-apps/api/app";
import { api, type Capabilities, type Settings } from "../services/api";
import { useSettings } from "../stores/settings";
import { releasePage, useUpdater } from "../composables/useUpdater";
import { openUrl } from "../services/open";
import { sections, type Field } from "./schema";

const store = useSettings();
const updater = useUpdater();
const s = computed(() => store.value!);
const active = ref(sections[0].title);
const section = computed(() => sections.find((x) => x.title === active.value)!);
const monitors = ref<[string, number, number][]>([]);
const caps = ref<Capabilities | null>(null);
const version = ref("");
const spotify = ref(false);
const message = ref("");
const confirmReset = ref(false);
const aiKey = ref("");
const hasAiKey = ref(false);
async function saveKey(key: string) {
  message.value = "";
  try {
    await api.setAiKey(key);
    aiKey.value = "";
    hasAiKey.value = await api.aiStatus();
    if (key && !hasAiKey.value) message.value = "Key tidak tersimpan: brankas kredensial sistem tidak tersedia.";
  } catch (e) { message.value = String(e); }
}

onMounted(async () => {
  // Each one on its own: a locked keyring must not leave the rest of the page empty.
  api.monitors().then((v) => (monitors.value = v), (e) => (message.value = String(e)));
  api.capabilities().then((v) => (caps.value = v), (e) => (message.value = String(e)));
  getVersion().then((v) => (version.value = v), () => {});
  api.spotifyStatus().then((v) => (spotify.value = v), () => {});
  api.aiStatus().then((v) => (hasAiKey.value = v), () => {});
});

const unsupported = (f: Field) => !!f.needs && !!caps.value && !caps.value[f.needs];
async function set(f: Field, e: Event) {
  const el = e.target as HTMLInputElement;
  const value = f.type === "toggle" ? el.checked : f.type === "range" || f.type === "number" ? Number(el.value) : f.key === "monitor" ? el.value || null : el.value;
  message.value = "";
  try {
    if (f.key === "autostart") await api.setAutostart(el.checked);
    await store.patch({ [f.key]: value } as Partial<Settings>);
  } catch (err) { message.value = String(err); el.checked = !el.checked; }
}
/** Record a key combination instead of making the user type accelerator syntax. */
function record(f: Field, e: KeyboardEvent) {
  if (e.key === "Tab") return;
  e.preventDefault();
  if (e.key === "Backspace" || e.key === "Delete") return void store.patch({ [f.key]: "" });
  if (["Control", "Shift", "Alt", "Meta"].includes(e.key)) return;
  const mods = [(e.ctrlKey || e.metaKey) && "CommandOrControl", e.altKey && "Alt", e.shiftKey && "Shift"].filter(Boolean);
  if (mods.length) void store.patch({ [f.key]: [...mods, e.code.replace(/^(Key|Digit)/, "")].join("+") });
}
async function spotifyAction(connect: boolean) {
  message.value = connect ? "Selesaikan login di browser…" : "";
  try {
    await (connect ? api.spotifyLogin() : api.spotifyLogout());
    spotify.value = await api.spotifyStatus();
    message.value = "";
  } catch (e) { message.value = String(e); }
}
async function reset() {
  if (!confirmReset.value) return void (confirmReset.value = true);
  confirmReset.value = false;
  await api.setAutostart(false).catch(() => {});
  store.value = await api.resetSettings();
}
</script>

<template>
  <div class="flex h-full text-sm">
    <aside class="w-52 shrink-0 overflow-y-auto p-3 flex flex-col gap-1" style="background: var(--chip)">
      <button v-for="x in sections" :key="x.title" class="text-left rounded-lg px-3 py-1.5" :class="{ 'chip on': active === x.title }" @click="active = x.title">{{ x.title }}</button>
    </aside>
    <main class="flex-1 overflow-y-auto p-6 flex flex-col gap-4">
      <h1 class="text-xl font-bold">{{ section.title }}</h1>
      <p v-if="section.note" style="color: var(--muted)">{{ section.note }}</p>

      <label v-for="f in section.fields" :key="f.key" class="flex items-center justify-between gap-4">
        <span>{{ f.label }}<small v-if="unsupported(f)" class="block" style="color: var(--muted)">Tidak didukung di sistem operasi ini.</small><small v-else-if="f.hint" class="block" style="color: var(--muted)">{{ f.hint }}</small></span>
        <input v-if="f.type === 'toggle'" type="checkbox" class="size-5" :checked="!!s[f.key]" :disabled="unsupported(f)" @change="set(f, $event)" />
        <select v-else-if="f.type === 'select'" :value="s[f.key]" @change="set(f, $event)">
          <option v-for="[v, l] in f.options" :key="v" :value="v">{{ l }}</option>
        </select>
        <select v-else-if="f.type === 'monitor'" :value="s.monitor ?? ''" @change="set(f, $event)">
          <option value="">Monitor utama</option>
          <option v-for="[name, w, h] in monitors" :key="name" :value="name">{{ name }} ({{ w }}×{{ h }})</option>
        </select>
        <span v-else-if="f.type === 'range'" class="flex items-center gap-2">
          <input type="range" :min="f.min" :max="f.max" :step="f.step" :value="s[f.key]" @input="set(f, $event)" />
          <output class="w-14 text-right tabular-nums">{{ s[f.key] }}</output>
        </span>
        <input v-else-if="f.type === 'shortcut'" readonly class="w-64" :value="s[f.key]" placeholder="Tekan kombinasi tombol" @keydown="record(f, $event)" />
        <input v-else :type="f.type" class="w-64" :min="f.min" :max="f.max" :value="s[f.key]" :disabled="unsupported(f)" @change="set(f, $event)" />
      </label>

      <template v-if="active === 'Spotify'">
        <p>Status: <b>{{ spotify ? "Terhubung" : "Belum terhubung" }}</b></p>
        <div class="flex gap-2">
          <button class="chip on" :disabled="!s.spotifyClientId" @click="spotifyAction(true)">Hubungkan Spotify</button>
          <button class="chip" :disabled="!spotify" @click="spotifyAction(false)">Putuskan</button>
          <button class="chip" @click="openUrl('https://developer.spotify.com/dashboard')">Buat Client ID</button>
        </div>
      </template>

      <form v-if="active === 'AI & Terjemahan'" class="flex flex-col gap-2" @submit.prevent="saveKey(aiKey)">
        <p>API key: <b>{{ hasAiKey ? "Tersimpan di brankas kredensial" : "Belum diisi" }}</b></p>
        <div class="flex gap-2">
          <input v-model="aiKey" type="password" class="flex-1" placeholder="Tempel API key Gemini" aria-label="API key Gemini" autocomplete="off" />
          <button class="chip on" :disabled="!aiKey.trim()">Simpan key</button>
        </div>
        <div class="flex gap-2">
          <button type="button" class="chip" @click="openUrl('https://aistudio.google.com/apikey')">Buat API key</button>
          <button v-if="hasAiKey" type="button" class="chip" @click="saveKey('')">Hapus key</button>
        </div>
      </form>

      <template v-if="active === 'Pembaruan'">
        <p>Versi terpasang: <b>{{ version }}</b></p>
        <div class="flex gap-2">
          <button class="chip on" :disabled="updater.busy.value" @click="updater.check()">Periksa sekarang</button>
          <button class="chip" @click="openUrl(releasePage)">Catatan rilis</button>
        </div>
        <div v-if="updater.info.value" class="chip flex flex-col gap-2">
          <b>Versi {{ updater.info.value.latest }} tersedia</b>
          <span class="whitespace-pre-line">{{ updater.info.value.notes }}</span>
          <button class="chip on self-start" :disabled="updater.busy.value" @click="updater.install()">Update Now {{ updater.progress.value !== null ? updater.progress.value + "%" : "" }}</button>
        </div>
        <p>{{ updater.status.value }}</p>
      </template>

      <template v-if="active === 'Tentang'">
        <p><b>Atol {{ version }}</b><br />Dynamic Island untuk desktop. Lisensi MIT.</p>
        <p style="color: var(--muted)">Lirik: LRCLIB. Cuaca: Open-Meteo. Kurs: Frankfurter. AI: Gemini. Tidak berafiliasi dengan Apple atau Spotify.</p>
        <div class="flex gap-2">
          <button class="chip" @click="openUrl('https://github.com/RafaelSitompoel/-ILANDS-Dekstop')">GitHub</button>
          <button class="chip" @click="reset">{{ confirmReset ? "Klik lagi untuk reset" : "Reset pengaturan" }}</button>
          <button class="chip" @click="api.quit()">Keluar dari Atol</button>
        </div>
      </template>

      <p v-if="message || store.error" style="color: var(--accent)">{{ message || store.error }}</p>
    </main>
  </div>
</template>

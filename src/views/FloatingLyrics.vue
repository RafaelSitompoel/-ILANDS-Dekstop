<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref, watch } from "vue";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { api, type Lyrics, type Track } from "../services/api";
import { activeLine } from "../services/format";
import { useSettings } from "../stores/settings";

const settings = useSettings();
const track = ref<Track | null>(null);
const receivedAt = ref(0);
const now = ref(Date.now());
const lyrics = ref<Lyrics | null>(null);
const status = ref("");

const key = computed(() => track.value && `${track.value.artist}\n${track.value.title}`);
watch([key, () => settings.value!.lyricsSource], async () => {
  const t = track.value;
  lyrics.value = null;
  status.value = "";
  if (!t) return;
  status.value = "Mencari lirik…";
  const wanted = key.value;
  try {
    const found = await api.lyrics(t);
    if (wanted !== key.value) return;
    lyrics.value = found;
    status.value = found?.synced.length ? "" : "Tidak ada lirik tersinkron untuk lagu ini";
  } catch (e) { status.value = String(e); }
});
const lines = computed(() => {
  const t = track.value;
  const synced = lyrics.value?.synced;
  if (!t || !synced?.length) return null;
  const position = t.positionMs + (t.playing ? now.value - receivedAt.value : 0) + settings.value!.lyricsOffsetMs;
  const i = activeLine(synced, position);
  return [i < 0 ? "♪" : synced[i].text || "♪", synced[i + 1]?.text ?? ""];
});

let stop: UnlistenFn | undefined;
let timer: ReturnType<typeof setInterval>;
onMounted(async () => {
  stop = await listen<Track | null>("media", (e) => { track.value = e.payload; receivedAt.value = now.value = Date.now(); });
  timer = setInterval(() => (now.value = Date.now()), 200);
});
onUnmounted(() => { stop?.(); clearInterval(timer); });
const drag = (e: MouseEvent) => { if (e.button === 0 && !(e.target as HTMLElement).closest("button")) void getCurrentWindow().startDragging(); };
</script>
<template>
  <div class="floating" @mousedown="drag">
    <button class="floating-close" title="Tutup lirik melayang" @click="settings.patch({ floatingLyrics: false })">✕</button>
    <template v-if="lines">
      <p class="truncate text-xl font-bold">{{ lines[0] }}</p>
      <p class="truncate text-sm opacity-50">{{ lines[1] }}</p>
    </template>
    <p v-else class="truncate text-sm opacity-70">{{ status || "Putar lagu untuk melihat lirik" }}</p>
  </div>
</template>

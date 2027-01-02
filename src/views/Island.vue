<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref, watch } from "vue";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { api, type CalendarEvent, type Lyrics, type Place, type ShelfItem, type SystemInfo, type Track, type Transfer, type Weather } from "../services/api";
import { forDay, isoDate } from "../services/tasks";
import { clock } from "../services/format";
import * as timers from "../services/timers";
import { useSettings } from "../stores/settings";
import { useActivity } from "../stores/activity";
import { releasePage, useUpdater } from "../composables/useUpdater";
import { openUrl } from "../services/open";
import Icon from "../components/Icon.vue";
import MusicPlayer from "../components/MusicPlayer.vue";
import LyricsPanel from "../components/LyricsPanel.vue";
import Dashboard from "../components/Dashboard.vue";
import Timers from "../components/Timers.vue";
import Notifications from "../components/Notifications.vue";
import Notes from "../components/Notes.vue";
import WidgetCard from "../components/WidgetCard.vue";
import Today from "../components/Today.vue";
import Ask from "../components/Ask.vue";
import Shelf from "../components/Shelf.vue";
import Ring from "../components/Ring.vue";

type Tab = "music" | "today" | "widgets" | "ask" | "shelf" | "memo" | "timers" | "home" | "notes" | "lyrics";

const settings = useSettings();
const activity = useActivity();
const updater = useUpdater();
const s = computed(() => settings.value!);

const track = ref<Track | null>(null);
const receivedAt = ref(0);
const info = ref<SystemInfo | null>(null);
const weather = ref<Weather | null>(null);
const events = ref<CalendarEvent[]>([]);
const transfers = ref<Transfer[]>([]);
const lyrics = ref<Lyrics | null>(null);
const lyricsLoading = ref(false);
const lyricsError = ref("");
const expanded = ref(false);
const pinned = ref(false);
const tab = ref<Tab>("home");
const now = ref(Date.now());
const error = ref("");
const memo = ref<InstanceType<typeof Notes>>();
const asker = ref<InstanceType<typeof Ask>>();
const shelf = ref<ShelfItem[]>([]);
const place = ref<Place | null>(null);
const snoozedUntil = ref(Number(localStorage.getItem("snooze")) || 0);

const position = computed(() => {
  const t = track.value;
  if (!t) return 0;
  const p = t.positionMs + (t.playing ? now.value - receivedAt.value : 0);
  return t.durationMs ? Math.min(p, t.durationMs) : p;
});
const showUpdate = computed(() => !!updater.info.value && (updater.info.value.security || now.value > snoozedUntil.value));
const mode = computed(() => (showUpdate.value ? "update" : expanded.value ? "open" : activity.banner ? "banner" : "compact"));

const sizes = computed(() => {
  if (mode.value === "compact") return [track.value || activity.timer.endsAt || activity.pomodoro.timer.endsAt ? 310 : 200, 34];
  if (mode.value === "banner") return [330, 66];
  if (mode.value === "update") return [400, 250];
  const pages: Record<Tab, [number, number]> = {
    music: [430, 206], today: [660, 252], widgets: [440, 228], ask: [470, 290], shelf: [440, 200],
    memo: [430, 290], timers: [430, 340], home: [430, 320], notes: [430, 320], lyrics: [430, 340],
  };
  return pages[tab.value];
});

// Grow the native window before the CSS morph, shrink it only after.
let shrink: ReturnType<typeof setTimeout> | undefined;
const windowSize = ref([0, 0]);
watch([sizes, () => s.value.scale, () => s.value.style], () => {
  const k = s.value.scale;
  const pad = s.value.style === "notch" ? [56, 22] : [32, 30];
  const next = [sizes.value[0] * k + pad[0], sizes.value[1] * k + pad[1]];
  const apply = (size: number[]) => { windowSize.value = size; api.layout(size[0], size[1]).catch((e) => (error.value = String(e))); };
  clearTimeout(shrink);
  apply([Math.max(next[0], windowSize.value[0]), Math.max(next[1], windowSize.value[1])]);
  shrink = setTimeout(() => apply(next), s.value.animation === "none" ? 0 : s.value.durationMs + 60);
}, { immediate: true });

function open(next?: Tab) {
  if (next) tab.value = next;
  else if (!expanded.value) tab.value = track.value ? "music" : "today";
  expanded.value = true;
}
function close() { expanded.value = false; pinned.value = false; error.value = ""; }

let hover: ReturnType<typeof setTimeout> | undefined;
function enter() { clearTimeout(hover); if (s.value.hoverExpand) hover = setTimeout(() => open(), 180); }
function leave() {
  clearTimeout(hover);
  // Stay open while the user is typing or has clicked inside.
  if (!pinned.value) hover = setTimeout(close, 450);
}

watch(() => track.value && `${track.value.artist}\n${track.value.title}`, () => { lyrics.value = null; lyricsError.value = ""; });
watch([tab, () => track.value?.title, expanded, () => s.value.lyricsSource, () => s.value.lyricsEnabled], async () => {
  const t = track.value;
  if (!expanded.value || tab.value !== "lyrics" || !t || lyrics.value) return;
  lyricsLoading.value = true;
  try {
    const found = await api.lyrics(t);
    if (track.value?.title === t.title) lyrics.value = found;
  } catch (e) { lyricsError.value = String(e); }
  finally { lyricsLoading.value = false; }
});

async function refreshOnline() {
  try { weather.value = await api.weather(); } catch { weather.value = null; }
  try { events.value = await api.events(); } catch (e) { activity.push("Atol", "Kalender gagal dimuat", String(e)); }
  // The city only moves when the setting changes; retry here if the network was down.
  if (!place.value) await findPlace();
}
async function findPlace() {
  try { place.value = await api.prayerPlace(); }
  catch (e) { place.value = null; activity.push("Atol", "Kota shalat tidak bisa dicari", String(e)); }
}
watch([() => s.value.weatherCity, () => s.value.calendarUrl], refreshOnline);
watch(() => s.value.prayerCity, findPlace);

function later() {
  snoozedUntil.value = Date.now() + s.value.remindLaterHours * 3_600_000;
  localStorage.setItem("snooze", String(snoozedUntil.value));
}

const unlisten: UnlistenFn[] = [];
const intervals: ReturnType<typeof setInterval>[] = [];
let lastCheck = 0;
onMounted(async () => {
  unlisten.push(
    await listen<Track | null>("media", (e) => { track.value = e.payload; receivedAt.value = now.value = Date.now(); }),
    await listen<SystemInfo>("system", (e) => (info.value = e.payload)),
    await listen<Transfer[]>("transfers", (e) => (transfers.value = e.payload)),
    await listen<{ app: string; title: string; body: string }>("island-notification", (e) => activity.push(e.payload.app, e.payload.title, e.payload.body)),
    await listen("open-note", async () => {
      open("memo");
      pinned.value = true;
      // The tab is swapped with a transition, so wait for the editor to exist.
      setTimeout(() => memo.value?.add(), s.value.durationMs);
    }),
    await listen("open-ask", () => {
      open("ask");
      pinned.value = true;
      setTimeout(() => asker.value?.focus(), s.value.durationMs);
    }),
    await listen<ShelfItem[]>("shelf-changed", (e) => (shelf.value = e.payload)),
    await listen("shelf-drag", () => { open("shelf"); pinned.value = true; }),
    await listen("toggle-expand", () => (expanded.value ? close() : (open(), (pinned.value = true)))),
  );
  intervals.push(
    setInterval(() => {
      now.value = Date.now();
      activity.tick(now.value, events.value, place.value);
      if (s.value.autoUpdateCheck && now.value - lastCheck > s.value.updateIntervalHours * 3_600_000) {
        lastCheck = now.value;
        void updater.check(true);
      }
    }, 250),
    setInterval(refreshOnline, 15 * 60_000),
  );
  void refreshOnline();
  shelf.value = await api.shelf();
});
onUnmounted(() => { unlisten.forEach((u) => u()); intervals.forEach(clearInterval); });

const tabs: [Tab, string][] = [["music", "Musik"], ["today", "Tugas"], ["widgets", "Widget"], ["ask", "Tanya"], ["shelf", "Rak"], ["memo", "Catatan"], ["timers", "Timer"], ["home", "Sistem"], ["notes", "Notifikasi"], ["lyrics", "Lirik"]];

const done = computed(() => {
  const list = forDay(activity.tasks, isoDate(new Date(now.value)));
  return list.length ? list.filter((t) => t.done).length / list.length : 0;
});
const countdown = computed(() => {
  const t = activity.timer.endsAt ? activity.timer : activity.pomodoro.timer.endsAt ? activity.pomodoro.timer : null;
  return t ? clock(timers.timerLeft(t, now.value) + 999) : "";
});

/** Move between pages with the side arrows or a horizontal wheel/touchpad swipe. */
function step(delta: number) {
  const i = tabs.findIndex(([id]) => id === tab.value);
  tab.value = tabs[(i + delta + tabs.length) % tabs.length][0];
}
let swiped = 0;
function swipe(e: WheelEvent) {
  if (Math.abs(e.deltaX) < 30 || Math.abs(e.deltaX) < Math.abs(e.deltaY) || Date.now() - swiped < 500) return;
  swiped = Date.now();
  step(Math.sign(e.deltaX));
}
</script>

<template>
  <div class="stage" @keydown.esc="close">
    <div class="island" :class="[s.style, { lit: s.lighting && mode === 'open' && tab === 'music' }]" @mouseenter="enter" @mouseleave="leave"
         :style="{ width: sizes[0] + 'px', height: sizes[1] + 'px', zoom: s.scale, '--radius': mode === 'compact' ? '16px' : mode === 'banner' ? '24px' : '34px', '--ear': mode === 'compact' ? '12px' : '22px' }">
      <div class="content">
        <Transition name="fade" mode="out-in">
          <button v-if="mode === 'compact'" key="compact" class="w-full h-full flex items-center justify-between gap-2 px-3 text-xs" @click="open(); pinned = true">
            <img v-if="track?.art" :src="track.art" alt="" class="size-6 rounded-md object-cover" />
            <Ring v-else :value="done" :size="18" />
            <span v-if="track" class="truncate flex-1 text-left">{{ track.title }}</span>
            <b v-else class="text-[15px] tabular-nums">{{ new Date(now).toLocaleTimeString("id-ID", { hour: "2-digit", minute: "2-digit" }) }}</b>
            <span v-if="countdown" class="tabular-nums" style="color: #ff9f0a">{{ countdown }}</span>
            <span v-if="s.privacyIndicators && info?.micInUse" title="Mikrofon aktif" class="size-2 rounded-full bg-orange-400" />
            <span v-if="s.privacyIndicators && info?.cameraInUse" title="Kamera aktif" class="size-2 rounded-full bg-green-500" />
            <span class="wave" :class="{ on: track?.playing }"><i v-for="n in 5" :key="n" /></span>
          </button>

          <div v-else-if="mode === 'banner'" key="banner" class="glow h-full flex items-center gap-3 px-5 cursor-pointer text-xs" @click="open('notes'); pinned = true">
            <span v-if="activity.banner!.app === 'Shalat'" class="text-xl" style="color: #ffd479">☾</span>
            <Icon v-else name="bell" style="color: #ffd479" />
            <div class="flex-1 min-w-0"><b class="block truncate text-[14px]">{{ activity.banner!.title }}</b><span class="block truncate" style="color: var(--muted)">{{ activity.banner!.body }}</span></div>
            <b class="tabular-nums text-[13px]">{{ new Date(now).toLocaleTimeString("id-ID", { hour: "2-digit", minute: "2-digit" }) }}</b>
            <button title="Tutup" @click.stop="activity.dismiss(activity.banner!.id)"><Icon name="close" :size="11" /></button>
          </div>

          <div v-else-if="mode === 'update'" key="update" class="h-full flex flex-col gap-2 p-5 text-xs">
            <b class="text-base">Atol Update Available</b>
            <p v-if="updater.info.value!.security" class="chip on">⚠ Pembaruan keamanan wajib. Segera pasang.</p>
            <p>Current Version: {{ updater.info.value!.current }}<br />Latest Version: {{ updater.info.value!.latest }}</p>
            <p>Versi baru Atol telah tersedia.</p>
            <p class="flex-1 overflow-y-auto whitespace-pre-line" style="color: var(--muted)">{{ updater.info.value!.notes }}</p>
            <div v-if="updater.progress.value !== null" class="bar"><i :style="{ width: updater.progress.value + '%' }" /></div>
            <p v-if="updater.status.value">{{ updater.status.value }}</p>
            <div class="flex gap-2">
              <button class="chip on" :disabled="updater.busy.value" @click="updater.install()">Update Now</button>
              <button v-if="!updater.info.value!.security" class="chip" @click="later">Later</button>
              <button class="chip" @click="openUrl(releasePage)">View Changelog</button>
            </div>
          </div>

          <div v-else key="open" class="relative h-full flex flex-col gap-2 px-7 pt-3 pb-2" @pointerdown="pinned = true" @wheel="swipe">
            <button class="arrow left-2" title="Halaman sebelumnya" @click="step(-1)">‹</button>
            <button class="arrow right-2" title="Halaman berikutnya" @click="step(1)">›</button>
            <header class="flex items-center gap-2 text-xs">
              <b class="text-[15px]">{{ tabs.find(([id]) => id === tab)![1] }}</b>
              <span class="flex-1" />
              <span v-if="countdown" class="tabular-nums" style="color: #ff9f0a">{{ countdown }}</span>
              <b class="tabular-nums text-[15px]">{{ new Date(now).toLocaleTimeString("id-ID", { hour: "2-digit", minute: "2-digit" }) }}</b>
              <span v-if="track?.playing" class="wave on"><i v-for="n in 4" :key="n" /></span>
              <Ring v-else :value="done" :size="16" />
              <button title="Pengaturan" class="ml-2" style="color: var(--muted)" @click="api.openSettings().catch((e) => (error = String(e)))"><Icon name="gear" :size="14" /></button>
              <button title="Ciutkan" style="color: var(--muted)" @click="close"><Icon name="close" :size="11" /></button>
            </header>
            <div class="flex-1 min-h-0 overflow-y-auto">
              <template v-if="tab === 'music'">
                <MusicPlayer v-if="track" :track="track" :position="position" :volume="info?.volume ?? null" @lyrics="tab = 'lyrics'" @error="error = $event" />
                <p v-else class="text-xs" style="color: var(--muted)">{{ s.mediaEnabled ? "Tidak ada media yang diputar. Putar lagu di Spotify atau pemutar lain." : "Pemutar musik dinonaktifkan di Pengaturan." }}</p>
              </template>
              <div v-else-if="tab === 'lyrics'" class="h-full flex flex-col gap-1">
                <button class="chip self-center" :class="{ on: s.floatingLyrics }" :disabled="!s.lyricsEnabled" @click="settings.patch({ floatingLyrics: !s.floatingLyrics })">{{ s.floatingLyrics ? "Tutup lirik melayang" : "Lirik melayang" }}</button>
                <LyricsPanel v-if="track && s.lyricsEnabled && s.lyricsSource !== 'off'" class="min-h-0" :lyrics="lyrics" :position="position + s.lyricsOffsetMs"
                             :loading="lyricsLoading" :error="lyricsError" @seek="api.media('seek', $event).catch((e) => (error = String(e)))" />
                <p v-else class="text-xs text-center" style="color: var(--muted)">{{ track ? "Lirik dinonaktifkan di Pengaturan." : "Putar lagu untuk melihat lirik." }}</p>
              </div>
              <Today v-else-if="tab === 'today'" :now="now" :events="events" />
              <Ask v-else-if="tab === 'ask'" ref="asker" />
              <Shelf v-else-if="tab === 'shelf'" :items="shelf" @error="error = $event" />
              <Dashboard v-else-if="tab === 'home'" :info="info" :weather="weather" :events="events" :transfers="transfers" :now="now" @error="error = $event" />
              <Notifications v-else-if="tab === 'notes'" />
              <Notes v-else-if="tab === 'memo'" ref="memo" />
              <div v-else-if="tab === 'widgets'" class="grid grid-cols-2 gap-2 text-xs">
                <WidgetCard :kind="s.widgetLeft" :info="info" :weather="weather" :place="place" :now="now" />
                <WidgetCard :kind="s.widgetRight" :info="info" :weather="weather" :place="place" :now="now" />
              </div>
              <Timers v-else :now="now" />
            </div>
            <div class="flex justify-center gap-1">
              <button v-for="[id, label] in tabs" :key="id" class="dot" :class="{ on: tab === id }" :aria-label="label" :title="label" @click="tab = id" />
            </div>
            <p v-if="error" class="text-[11px] truncate" style="color: #ff9f0a" :title="error">{{ error }}</p>
          </div>
        </Transition>
      </div>
    </div>
  </div>
</template>

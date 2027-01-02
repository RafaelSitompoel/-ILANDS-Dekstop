<script setup lang="ts">
import { api, type CalendarEvent, type SystemInfo, type Transfer, type Weather } from "../services/api";
import { bytes, weatherText } from "../services/format";

defineProps<{ info: SystemInfo | null; weather: Weather | null; events: CalendarEvent[]; transfers: Transfer[]; now: number }>();
const emit = defineEmits<{ error: [string] }>();
const slide = (set: (v: number) => Promise<void>, e: Event) =>
  set(Number((e.target as HTMLInputElement).value)).catch((err) => emit("error", String(err)));
</script>
<template>
  <div class="flex flex-col gap-2 text-xs">
    <div class="flex justify-between items-baseline">
      <b class="text-2xl tabular-nums">{{ new Date(now).toLocaleTimeString("id-ID", { hour: "2-digit", minute: "2-digit" }) }}</b>
      <span style="color: var(--muted)">{{ new Date(now).toLocaleDateString("id-ID", { weekday: "long", day: "numeric", month: "long" }) }}</span>
    </div>
    <div v-if="weather">{{ weather.city }} · {{ Math.round(weather.temperature) }}°C · {{ weatherText(weather.code) }} <span style="color: var(--muted)">(Open-Meteo)</span></div>
    <template v-if="info">
      <div class="grid grid-cols-3 gap-2">
        <div class="chip">CPU <b>{{ Math.round(info.cpu) }}%</b></div>
        <div class="chip">RAM <b>{{ Math.round((info.ramUsed / info.ramTotal) * 100) }}%</b></div>
        <div class="chip">Suhu <b>{{ info.temperature === null ? "n/a" : Math.round(info.temperature) + "°C" }}</b></div>
        <div class="chip">Baterai <b>{{ info.battery === null ? "n/a" : Math.round(info.battery) + "%" + (info.charging ? " ⚡" : "") }}</b></div>
        <div class="chip truncate">Wi-Fi <b>{{ info.wifi === null ? "n/a" : info.wifi || "putus" }}</b></div>
        <div class="chip">Internet <b>{{ info.online ? "online" : "offline" }}</b></div>
      </div>
      <label v-if="info.volume !== null" class="flex items-center gap-2">
        <span class="w-20">Volume {{ info.volume }}%</span>
        <input type="range" min="0" max="100" class="flex-1" :value="info.volume" @change="slide(api.setVolume, $event)" />
      </label>
      <label v-if="info.brightness !== null" class="flex items-center gap-2">
        <span class="w-20">Layar {{ info.brightness }}%</span>
        <input type="range" min="5" max="100" class="flex-1" :value="info.brightness" @change="slide(api.setBrightness, $event)" />
      </label>
    </template>
    <p v-else style="color: var(--muted)">Pemantauan sistem nonaktif atau sedang dimuat.</p>
    <div v-for="t in transfers" :key="t.name" class="chip flex justify-between gap-2"><span class="truncate">⬇ {{ t.name }}</span><span>{{ bytes(t.bytes) }}</span></div>
    <div v-for="e in events.slice(0, 2)" :key="e.start + e.title" class="truncate" style="color: var(--muted)">📅 {{ e.title }} · {{ new Date(e.start).toLocaleString("id-ID", { day: "numeric", month: "short", hour: "2-digit", minute: "2-digit" }) }}</div>
  </div>
</template>

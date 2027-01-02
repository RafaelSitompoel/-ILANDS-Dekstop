<script setup lang="ts">
import { computed, ref } from "vue";
import type { SystemInfo, Widget } from "../services/api";
import { daysUntil, week } from "../services/widgets";
import { useSettings } from "../stores/settings";

const props = defineProps<{ kind: Widget; info: SystemInfo | null; now: number }>();
const settings = useSettings();
const today = computed(() => new Date(props.now));
const left = computed(() => daysUntil(settings.value!.countdownDate, today.value));

const dayKey = () => "water:" + today.value.toDateString();
const glasses = ref(Number(localStorage.getItem(dayKey())) || 0);
function drink(delta: number) {
  glasses.value = Math.max(0, glasses.value + delta);
  localStorage.setItem(dayKey(), String(glasses.value));
}
</script>
<template>
  <section v-if="kind !== 'none'" class="chip !p-3 min-h-20">
    <template v-if="kind === 'calendar'">
      <b class="text-[10px]" style="color: var(--accent)">MINGGU INI</b>
      <div class="grid grid-cols-7 text-center mt-1">
        <div v-for="(d, i) in week(today)" :key="i">
          <div class="text-[9px]" style="color: var(--muted)">{{ d.label }}</div>
          <div class="rounded-full text-[11px]" :style="d.today ? 'background: var(--accent); color: #fff' : ''">{{ d.day }}</div>
        </div>
      </div>
    </template>
    <template v-else-if="kind === 'battery'">
      <b class="text-[10px]" style="color: var(--accent)">BATERAI</b>
      <div class="text-2xl font-bold">{{ info?.battery == null ? "n/a" : Math.round(info.battery) + "%" }}</div>
      <div style="color: var(--muted)">{{ info?.charging == null ? "Tidak ada sensor" : info.charging ? "Terhubung listrik" : "Memakai baterai" }}</div>
    </template>
    <template v-else-if="kind === 'clock'">
      <b class="text-[10px]" style="color: var(--accent)">{{ settings.value!.worldZone.split("/")[1].replace("_", " ").toUpperCase() }}</b>
      <div class="text-2xl font-bold tabular-nums">{{ today.toLocaleTimeString("id-ID", { timeZone: settings.value!.worldZone, hour: "2-digit", minute: "2-digit" }) }}</div>
    </template>
    <template v-else-if="kind === 'countdown'">
      <b class="text-[10px]" style="color: var(--accent)">HITUNG MUNDUR</b>
      <div class="text-2xl font-bold">{{ left === null ? "—" : left + " hari" }}</div>
      <div class="truncate" style="color: var(--muted)">{{ left === null ? "Atur tanggal di Pengaturan" : settings.value!.countdownLabel }}</div>
    </template>
    <template v-else>
      <b class="text-[10px]" style="color: var(--accent)">MINUM AIR</b>
      <div class="text-2xl font-bold">{{ glasses }}<span class="text-sm" style="color: var(--muted)"> / {{ settings.value!.waterGoal }} gelas</span></div>
      <div class="flex gap-1"><button class="chip" @click="drink(1)">+1</button><button class="chip" @click="drink(-1)">−1</button></div>
    </template>
  </section>
</template>

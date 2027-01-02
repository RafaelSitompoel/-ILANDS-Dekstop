<script setup lang="ts">
import { computed, ref } from "vue";
import type { Place, SystemInfo, Weather, Widget } from "../services/api";
import { weatherText } from "../services/format";
import { moonPhase } from "../services/moon";
import { nextPrayer } from "../services/prayer";
import { forDay, isoDate } from "../services/tasks";
import { daysUntil, week } from "../services/widgets";
import { useActivity } from "../stores/activity";
import { useSettings } from "../stores/settings";

const props = defineProps<{ kind: Widget; info: SystemInfo | null; weather: Weather | null; place: Place | null; now: number }>();
const settings = useSettings();
const activity = useActivity();
const today = computed(() => new Date(props.now));
const left = computed(() => daysUntil(settings.value!.countdownDate, today.value));

const dayKey = () => "water:" + today.value.toDateString();
const glasses = ref(Number(localStorage.getItem(dayKey())) || 0);
function drink(delta: number) {
  glasses.value = Math.max(0, glasses.value + delta);
  localStorage.setItem(dayKey(), String(glasses.value));
}

const time = (at: number, zone?: string) => new Date(at).toLocaleTimeString("id-ID", { timeZone: zone, hour: "2-digit", minute: "2-digit" });
const prayer = computed(() => props.place && nextPrayer(props.now, props.place.latitude, props.place.longitude, settings.value!.prayerMethod));
const moon = computed(() => moonPhase(props.now));
const tasks = computed(() => forDay(activity.tasks, isoDate(today.value)));
const last7 = computed(() => Array.from({ length: 7 }, (_, i) => activity.focus[isoDate(new Date(props.now - (6 - i) * 86_400_000))]?.minutes ?? 0));
const focus = computed(() => activity.focus[isoDate(today.value)] ?? { sessions: 0, minutes: 0 });
const titles: Record<Widget, string> = { calendar: "Minggu ini", battery: "Baterai", clock: "Jam dunia", countdown: "Hitung mundur", water: "Minum air",
  weather: "Cuaca", prayer: "Shalat berikutnya", moon: "Bulan", focus: "Fokus hari ini", tasks: "Tugas hari ini", none: "" };
</script>
<template>
  <section v-if="kind !== 'none'" class="card min-h-28 flex flex-col gap-1">
    <b class="text-[11px]" style="color: var(--muted)">{{ titles[kind] }}</b>
    <template v-if="kind === 'calendar'">
      <div class="grid grid-cols-7 text-center mt-1">
        <div v-for="(d, i) in week(today)" :key="i">
          <div class="text-[10px]" style="color: var(--muted)">{{ d.label }}</div>
          <div class="rounded-full text-[12px]" :style="d.today ? 'background: #30d158; color: #000' : ''">{{ d.day }}</div>
        </div>
      </div>
    </template>
    <template v-else-if="kind === 'battery'">
      <div class="big">{{ info?.battery == null ? "n/a" : Math.round(info.battery) + "%" }}</div>
      <div style="color: var(--muted)">{{ info?.charging == null ? "Tidak ada sensor" : info.charging ? "Terhubung listrik" : "Memakai baterai" }}</div>
    </template>
    <template v-else-if="kind === 'clock'">
      <div class="flex justify-between items-baseline"><span>{{ settings.value!.worldZone.split("/")[1].replace("_", " ") }}</span><b class="big">{{ time(now, settings.value!.worldZone) }}</b></div>
      <div class="flex justify-between items-baseline"><span>Di sini</span><b class="big">{{ time(now) }}</b></div>
    </template>
    <template v-else-if="kind === 'countdown'">
      <div class="big">{{ left === null ? "—" : left + " hari" }}</div>
      <div class="truncate" style="color: var(--muted)">{{ left === null ? "Atur tanggal di Pengaturan" : settings.value!.countdownLabel }}</div>
    </template>
    <template v-else-if="kind === 'weather'">
      <template v-if="weather">
        <div class="big">{{ Math.round(weather.temperature) }}°C</div>
        <div class="truncate" style="color: var(--muted)">{{ weatherText(weather.code) }}, {{ weather.city }}</div>
      </template>
      <div v-else style="color: var(--muted)">Isi kota cuaca di Pengaturan.</div>
    </template>
    <template v-else-if="kind === 'prayer'">
      <template v-if="prayer">
        <div class="big">{{ time(prayer.at) }}</div>
        <div class="truncate" style="color: var(--muted)">{{ prayer.name }}, {{ place!.name }}</div>
      </template>
      <div v-else style="color: var(--muted)">Isi kota shalat di Pengaturan.</div>
    </template>
    <template v-else-if="kind === 'moon'">
      <div class="big">{{ Math.round(moon.lit * 100) }}%</div>
      <div style="color: var(--muted)">{{ moon.name }}, hari ke-{{ Math.floor(moon.age) + 1 }}</div>
    </template>
    <template v-else-if="kind === 'focus'">
      <div class="big">{{ Math.floor(focus.minutes / 60) }} j {{ focus.minutes % 60 }} m</div>
      <div style="color: var(--muted)">{{ focus.sessions }} sesi Pomodoro</div>
      <div class="flex items-end gap-1 h-6" title="7 hari terakhir">
        <i v-for="(m, i) in last7" :key="i" class="flex-1 rounded-sm" :style="{ height: 3 + (m / Math.max(1, ...last7)) * 21 + 'px', background: i === 6 ? '#7b4bff' : 'var(--chip)' }" />
      </div>
    </template>
    <template v-else-if="kind === 'tasks'">
      <div class="big">{{ tasks.filter((t) => t.done).length }}/{{ tasks.length }}</div>
      <div class="truncate" style="color: var(--muted)">{{ tasks.find((t) => !t.done)?.title ?? "Tidak ada yang tersisa" }}</div>
    </template>
    <template v-else>
      <div class="big">{{ glasses }}<span class="text-sm" style="color: var(--muted)"> / {{ settings.value!.waterGoal }} gelas</span></div>
      <div class="flex gap-1"><button class="chip" @click="drink(1)">+1</button><button class="chip" @click="drink(-1)">−1</button></div>
    </template>
  </section>
</template>

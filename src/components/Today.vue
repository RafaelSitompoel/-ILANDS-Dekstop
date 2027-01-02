<script setup lang="ts">
import { computed, ref } from "vue";
import type { CalendarEvent } from "../services/api";
import { forDay, isoDate, monthGrid } from "../services/tasks";
import { week } from "../services/widgets";
import { useActivity } from "../stores/activity";
import Ring from "./Ring.vue";

const props = defineProps<{ now: number; events: CalendarEvent[] }>();
const activity = useActivity();
const today = computed(() => isoDate(new Date(props.now)));
const picked = ref("");
const day = computed(() => picked.value || today.value);
const month = ref(new Date(new Date(props.now).getFullYear(), new Date(props.now).getMonth(), 1));
const view = ref<"week" | "month">("month");

const todays = computed(() => forDay(activity.tasks, today.value));
const done = computed(() => todays.value.filter((t) => t.done).length);
const list = computed(() => forDay(activity.tasks, day.value));
const events = computed(() => props.events.filter((e) => isoDate(new Date(e.start)) === day.value));
const marked = computed(() => new Set([...activity.tasks.filter((t) => !t.done).map((t) => t.date), ...props.events.map((e) => isoDate(new Date(e.start)))]));
const cells = computed(() => {
  if (view.value === "month") return monthGrid(month.value.getFullYear(), month.value.getMonth());
  const monday = new Date(props.now);
  monday.setDate(monday.getDate() - ((monday.getDay() + 6) % 7));
  return week(new Date(props.now)).map((d, i) => {
    const date = new Date(monday.getFullYear(), monday.getMonth(), monday.getDate() + i);
    return { date: isoDate(date), day: d.day, inMonth: true };
  });
});
const shift = (n: number) => (month.value = new Date(month.value.getFullYear(), month.value.getMonth() + n, 1));

const adding = ref(false);
const editing = ref(false);
const title = ref("");
const time = ref("");
function add() {
  if (activity.addTask(title.value, day.value, time.value)) { title.value = ""; time.value = ""; adding.value = false; }
}
const dayLabel = computed(() => (day.value === today.value ? "Hari ini" : new Date(day.value + "T00:00").toLocaleDateString("id-ID", { day: "numeric", month: "short" })));
</script>
<template>
  <div class="h-full flex gap-3 text-xs">
    <div class="w-28 shrink-0 flex flex-col gap-1">
      <div class="flex items-center gap-2"><b class="text-4xl tabular-nums">{{ done }}/{{ todays.length }}</b><Ring :value="todays.length ? done / todays.length : 0" /></div>
      <span style="color: var(--muted)">tugas selesai hari ini</span>
      <span class="flex-1" />
      <button class="chip" @click="adding = !adding; editing = false">+ Tugas</button>
      <button class="chip" :class="{ on: editing }" :disabled="!list.length" @click="editing = !editing; adding = false">{{ editing ? "Selesai" : "Ubah" }}</button>
    </div>
    <div class="card flex-1 min-w-0 flex flex-col gap-1 overflow-y-auto">
      <b style="color: var(--muted)">{{ dayLabel }}</b>
      <form v-if="adding" class="flex flex-col gap-1" @submit.prevent="add" @keydown.esc.stop="adding = false">
        <input v-model="title" placeholder="Nama tugas" aria-label="Nama tugas" maxlength="120" autofocus />
        <div class="flex gap-1"><input v-model="time" type="time" class="flex-1 min-w-0" aria-label="Jam pengingat" /><button class="chip on">Simpan</button></div>
      </form>
      <div v-for="t in list" :key="t.id" class="flex items-center gap-2 py-0.5">
        <button class="check" :class="{ done: t.done }" role="checkbox" :aria-checked="t.done" :aria-label="t.title" @click="activity.toggleTask(t.id)">{{ t.done ? "✓" : "" }}</button>
        <span class="flex-1 min-w-0">
          <span class="block truncate text-[13px]" :class="{ 'line-through opacity-50': t.done }">{{ t.title }}</span>
          <span v-if="t.time" class="block text-[10px] leading-3" style="color: var(--muted)">{{ t.time }}</span>
        </span>
        <button v-if="editing" title="Hapus tugas" style="color: #ff453a" @click="activity.removeTask(t.id)">✕</button>
      </div>
      <div v-for="e in events" :key="e.start + e.title" class="truncate" style="color: #64d2ff">{{ new Date(e.start).toLocaleTimeString("id-ID", { hour: "2-digit", minute: "2-digit" }) }} {{ e.title }}</div>
      <p v-if="!list.length && !events.length && !adding" style="color: var(--muted)">Belum ada tugas. Tekan “+ Tugas”.</p>
    </div>
    <div class="w-52 shrink-0 flex flex-col gap-1">
      <div class="flex items-center gap-2">
        <b class="flex-1 text-[13px]">{{ (view === "month" ? month : new Date(now)).toLocaleDateString("id-ID", { month: "long", year: "numeric" }) }}</b>
        <template v-if="view === 'month'"><button title="Bulan sebelumnya" @click="shift(-1)">‹</button><button title="Bulan berikutnya" @click="shift(1)">›</button></template>
        <button class="chip !px-2 !py-0" @click="view = view === 'month' ? 'week' : 'month'">{{ view === "month" ? "Minggu" : "Bulan" }}</button>
      </div>
      <div class="grid grid-cols-7 text-center">
        <span v-for="(d, i) in ['S', 'S', 'R', 'K', 'J', 'S', 'M']" :key="i" class="text-[10px]" style="color: var(--muted)">{{ d }}</span>
        <button v-for="c in cells" :key="c.date" class="cal" :class="{ out: !c.inMonth, today: c.date === today, picked: c.date === day, marked: marked.has(c.date) }" :aria-label="c.date" @click="picked = c.date">{{ c.day }}</button>
      </div>
    </div>
  </div>
</template>

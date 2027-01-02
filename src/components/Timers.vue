<script setup lang="ts">
import { ref } from "vue";
import { useActivity } from "../stores/activity";
import { clock } from "../services/format";
import * as t from "../services/timers";
import Pomodoro from "./Pomodoro.vue";

defineProps<{ now: number }>();
const activity = useActivity();
const minutes = ref(5);
const title = ref("");
const when = ref("");
const message = ref("");

function start() {
  const m = Math.min(1440, Math.max(1, Number(minutes.value) || 1));
  activity.setTimer(t.startTimer(m * 60_000, Date.now()));
}
function remind() {
  if (activity.addReminder(title.value, new Date(when.value).getTime())) { title.value = ""; when.value = ""; message.value = ""; }
  else message.value = "Isi judul dan waktu yang akan datang.";
}
</script>
<template>
  <div class="flex flex-col gap-3 text-xs">
    <Pomodoro :now="now" />
    <div class="flex items-center gap-2">
      <span class="w-16">Timer</span>
      <b class="text-xl tabular-nums w-20">{{ clock(t.timerLeft(activity.timer, now) + (activity.timer.endsAt ? 999 : 0)) }}</b>
      <template v-if="!activity.timer.endsAt && !activity.timer.remaining">
        <input v-model.number="minutes" type="number" min="1" max="1440" class="w-16" aria-label="Menit" /><button class="chip on" @click="start">Mulai</button>
      </template>
      <template v-else>
        <button class="chip" @click="activity.setTimer(activity.timer.endsAt ? t.pauseTimer(activity.timer, Date.now()) : t.resumeTimer(activity.timer, Date.now()))">{{ activity.timer.endsAt ? "Jeda" : "Lanjut" }}</button>
        <button class="chip" @click="activity.setTimer(t.idle())">Batal</button>
      </template>
    </div>
    <div class="flex items-center gap-2">
      <span class="w-16">Stopwatch</span>
      <b class="text-xl tabular-nums w-20">{{ clock(t.stopwatchValue(activity.stopwatch, now)) }}</b>
      <button class="chip on" @click="activity.setStopwatch(t.toggleStopwatch(activity.stopwatch, Date.now()))">{{ activity.stopwatch.startedAt ? "Jeda" : "Mulai" }}</button>
      <button class="chip" @click="activity.setStopwatch(t.zero())">Reset</button>
    </div>
    <form class="flex gap-2" @submit.prevent="remind">
      <input v-model="title" placeholder="Pengingat baru" maxlength="120" class="flex-1 min-w-0" />
      <input v-model="when" type="datetime-local" /><button class="chip on">+</button>
    </form>
    <p v-if="message" style="color: var(--accent)">{{ message }}</p>
    <div v-for="r in activity.reminders" :key="r.id" class="flex justify-between gap-2">
      <span class="truncate">{{ r.title }} · {{ new Date(r.at).toLocaleString("id-ID") }}</span>
      <button title="Hapus" @click="activity.removeReminder(r.id)">✕</button>
    </div>
  </div>
</template>

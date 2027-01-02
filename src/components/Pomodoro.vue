<script setup lang="ts">
import { computed } from "vue";
import { clock } from "../services/format";
import { isoDate } from "../services/tasks";
import * as t from "../services/timers";
import { useActivity } from "../stores/activity";
import { useSettings } from "../stores/settings";

const props = defineProps<{ now: number }>();
const activity = useActivity();
const settings = useSettings();
const p = computed(() => activity.pomodoro);
const length = computed(() => (p.value.phase === "focus" ? settings.value!.pomodoroFocus : settings.value!.pomodoroBreak));
const idle = computed(() => !p.value.timer.endsAt && !p.value.timer.remaining);
const left = computed(() => (idle.value ? length.value * 60_000 : t.timerLeft(p.value.timer, props.now) + (p.value.timer.endsAt ? 999 : 0)));
const sessions = computed(() => activity.focus[isoDate(new Date(props.now))]?.sessions ?? 0);
function toggle() {
  if (idle.value) return activity.startPomodoro(p.value.phase, length.value);
  const timer = p.value.timer.endsAt ? t.pauseTimer(p.value.timer, Date.now()) : t.resumeTimer(p.value.timer, Date.now());
  activity.setPomodoro({ ...p.value, timer });
}
const skip = () => activity.setPomodoro({ phase: p.value.phase === "focus" ? "break" : "focus", minutes: 0, timer: t.idle() });
const cancel = () => activity.setPomodoro({ ...p.value, timer: t.idle() });
</script>
<template>
  <div class="card flex items-center gap-2">
    <span class="w-16">{{ p.phase === "focus" ? "Fokus" : "Istirahat" }}</span>
    <b class="text-xl tabular-nums w-20">{{ clock(left) }}</b>
    <button class="chip on" @click="toggle">{{ p.timer.endsAt ? "Jeda" : idle ? "Mulai" : "Lanjut" }}</button>
    <button class="chip" @click="idle ? skip() : cancel()">{{ idle ? "Lewati" : "Batal" }}</button>
    <span class="flex-1 text-right" style="color: var(--muted)">{{ sessions }} sesi hari ini</span>
  </div>
</template>

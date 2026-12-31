<script setup lang="ts">
import { api, type Track } from "../services/api";
import { clock } from "../services/format";
import Icon from "./Icon.vue";

const props = defineProps<{ track: Track; position: number }>();
const emit = defineEmits<{ lyrics: []; error: [string] }>();

const send = (action: string, value?: number) => api.media(action, value).catch((e) => emit("error", String(e)));
function seek(e: MouseEvent) {
  const box = (e.currentTarget as HTMLElement).getBoundingClientRect();
  const ratio = Math.min(1, Math.max(0, (e.clientX - box.left) / box.width));
  if (props.track.durationMs) send("seek", Math.round(ratio * props.track.durationMs));
}
</script>
<template>
  <div class="flex flex-col gap-3">
    <div class="flex items-center gap-3">
      <img v-if="track.art" :src="track.art" alt="Album" class="size-14 rounded-xl object-cover" />
      <div v-else class="size-14 rounded-xl grid place-items-center" style="background: var(--chip)">♪</div>
      <div class="min-w-0 flex-1">
        <div class="truncate font-semibold text-[15px]">{{ track.title }}</div>
        <div class="truncate text-sm" style="color: var(--muted)">{{ track.artist || track.player }}</div>
      </div>
      <span class="wave" :class="{ on: track.playing }"><i v-for="n in 6" :key="n" /></span>
    </div>
    <div class="flex items-center gap-3 text-[11px] tabular-nums" style="color: var(--muted)">
      <span>{{ clock(position) }}</span>
      <div class="flex-1 py-1 cursor-pointer" @click="seek">
        <div class="bar"><i :style="{ width: track.durationMs ? (position / track.durationMs) * 100 + '%' : '0%' }" /></div>
      </div>
      <span>{{ clock(track.durationMs) }}</span>
    </div>
    <div class="flex items-center justify-between px-1">
      <button title="Acak" :disabled="track.shuffle === null" :style="{ color: track.shuffle ? 'var(--accent)' : 'var(--muted)' }" @click="send('shuffle')"><Icon name="shuffle" /></button>
      <button title="Sebelumnya" @click="send('previous')"><Icon name="prev" :size="26" /></button>
      <button :title="track.playing ? 'Jeda' : 'Putar'" @click="send('playPause')"><Icon :name="track.playing ? 'pause' : 'play'" :size="30" /></button>
      <button title="Berikutnya" @click="send('next')"><Icon name="next" :size="26" /></button>
      <button title="Lirik" style="color: var(--muted)" @click="emit('lyrics')"><Icon name="lyrics" /></button>
    </div>
  </div>
</template>

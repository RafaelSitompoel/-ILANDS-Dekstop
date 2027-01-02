<script setup lang="ts">
import { computed, nextTick, ref, watch } from "vue";
import type { Lyrics } from "../services/api";
import { activeLine } from "../services/format";

const props = defineProps<{ lyrics: Lyrics | null; position: number; loading: boolean; error: string }>();
const emit = defineEmits<{ seek: [number] }>();
const list = ref<HTMLElement>();
const current = computed(() => (props.lyrics ? activeLine(props.lyrics.synced, props.position) : -1));
watch([current, () => props.lyrics], async () => {
  await nextTick();
  list.value?.querySelector(".now")?.scrollIntoView({ block: "center", behavior: "smooth" });
}, { immediate: true });
</script>
<template>
  <div ref="list" class="h-full overflow-y-auto overflow-x-hidden break-words text-center text-[15px] leading-6">
    <p v-if="loading" style="color: var(--muted)">Mencari lirik…</p>
    <p v-else-if="error" style="color: var(--muted)">{{ error }}</p>
    <p v-else-if="lyrics?.instrumental" style="color: var(--muted)">Lagu instrumental</p>
    <template v-else-if="lyrics?.synced.length">
      <p v-for="(l, i) in lyrics.synced" :key="i" class="py-1 cursor-pointer transition-all"
         :class="i === current ? 'now font-bold scale-105' : 'opacity-40'" @click="emit('seek', l.timeMs)">{{ l.text || "♪" }}</p>
    </template>
    <p v-else-if="lyrics?.plain" class="whitespace-pre-line">{{ lyrics.plain }}</p>
    <p v-else style="color: var(--muted)">Lirik tidak ditemukan untuk lagu ini.</p>
    <p v-if="lyrics" class="text-[10px] mt-2" style="color: var(--muted)">Sumber: {{ lyrics.source }}</p>
  </div>
</template>

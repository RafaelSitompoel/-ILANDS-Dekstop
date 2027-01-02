<script setup lang="ts">
/** A CSS illustration of the island on a desktop. It animates in when scrolled into view. */
import { onMounted, onUnmounted, ref } from "vue";
defineProps<{ kind: "music" | "lyrics" | "notes" | "widgets" }>();
const root = ref<HTMLElement>();
const open = ref(false);
let observer: IntersectionObserver | undefined;
onMounted(() => {
  observer = new IntersectionObserver(([e]) => (open.value = e.isIntersecting), { threshold: 0.6 });
  observer.observe(root.value!);
});
onUnmounted(() => observer?.disconnect());
</script>
<template>
  <div ref="root" class="desk" :class="kind" aria-hidden="true">
    <div class="isle" :class="{ open }">
      <div class="inner">
        <template v-if="kind === 'music'">
          <div class="flex justify-between text-xs"><span class="dim">Musik</span><b>16.40 <span class="accent">▮▮▮</span></b></div>
          <div class="flex gap-3 items-center"><div class="art" /><div class="flex-1"><b>Senja di Toba</b><div class="dim">Lagu contoh</div></div><span class="dim">⇄</span></div>
          <div class="line"><i style="width: 62%" /></div>
          <div class="flex justify-between text-xl px-2"><span class="dim">≡</span><span>⏮</span><span>⏸</span><span>⏭</span><span class="dim">🔊</span></div>
        </template>
        <template v-else-if="kind === 'lyrics'">
          <p class="dim">baris sebelumnya memudar</p>
          <p class="text-xl font-bold">baris yang dinyanyikan menyala</p>
          <p class="dim">baris berikutnya menunggu</p>
        </template>
        <template v-else-if="kind === 'notes'">
          <b>Catatan</b>
          <div class="pad">Rilis minggu depan<br />• uji di Windows<br />• siapkan screenshot</div>
          <div class="flex justify-end gap-2 text-xs"><span class="pill">Hapus</span><span class="pill hot">Baru</span></div>
        </template>
        <template v-else>
          <div class="grid grid-cols-2 gap-2">
            <div class="pad"><small class="accent">JAM DUNIA</small><div class="text-2xl font-bold">09:40</div><span class="dim">London</span></div>
            <div class="pad"><small class="accent">HITUNG MUNDUR</small><div class="text-2xl font-bold">42 hari</div><span class="dim">Liburan</span></div>
          </div>
        </template>
      </div>
    </div>
  </div>
</template>

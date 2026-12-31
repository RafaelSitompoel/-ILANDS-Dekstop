<script setup lang="ts">
import { onMounted, onUnmounted, ref } from "vue";
const open = ref(false);
let timer: ReturnType<typeof setInterval>;
onMounted(() => (timer = setInterval(() => (open.value = !open.value), 3200)));
onUnmounted(() => clearInterval(timer));
</script>
<template>
  <figure class="h-[240px]">
    <button class="demo block" :class="{ open }" aria-label="Animasi pratinjau Dynamic Island" @click="open = !open">
      <div v-if="!open" class="flex items-center justify-between px-4 h-full text-xs"><span>ILANDS</span><span class="text-orange-400">▮▮▮</span></div>
      <div v-else class="p-5 flex flex-col gap-3 text-left">
        <div class="flex gap-3 items-center"><div class="size-12 rounded-xl bg-gradient-to-br from-orange-500 to-purple-700" /><div><b>Judul lagu</b><div class="text-sm opacity-50">Nama artis</div></div></div>
        <div class="h-1.5 rounded bg-white/15"><div class="h-full w-3/5 rounded bg-white" /></div>
        <div class="flex justify-center gap-10 text-2xl">⏮ ⏸ ⏭</div>
      </div>
    </button>
    <figcaption class="text-xs opacity-50 mt-2">Ilustrasi animasi. Tangkapan layar asli ada di bawah.</figcaption>
  </figure>
</template>

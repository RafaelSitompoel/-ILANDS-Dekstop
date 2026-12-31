<script setup lang="ts">
import { useActivity } from "../stores/activity";
const activity = useActivity();
</script>
<template>
  <div class="h-full overflow-y-auto text-xs flex flex-col gap-2">
    <p v-if="!activity.history.length" style="color: var(--muted)">Belum ada notifikasi.</p>
    <button v-else class="chip self-end" @click="activity.clear()">Hapus semua</button>
    <section v-for="[app, notes] in activity.grouped" :key="app">
      <h4 class="mb-1" style="color: var(--muted)">{{ app }} ({{ notes.length }})</h4>
      <div v-for="n in notes" :key="n.id" class="chip flex gap-2 mb-1">
        <div class="flex-1 min-w-0"><b class="block truncate">{{ n.title }}</b><span class="block break-words">{{ n.body }}</span></div>
        <button title="Tutup" @click="activity.dismiss(n.id)">✕</button>
      </div>
    </section>
  </div>
</template>

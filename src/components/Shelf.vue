<script setup lang="ts">
import { api, type ShelfItem } from "../services/api";

defineProps<{ items: ShelfItem[] }>();
const emit = defineEmits<{ error: [string] }>();
const fail = (p: Promise<void>) => p.catch((e) => emit("error", String(e)));
const kind = (name: string) => (name.includes(".") ? name.split(".").pop()!.slice(0, 4) : "file");
</script>
<template>
  <div class="h-full text-xs">
    <p v-if="!items.length" class="card h-full grid place-items-center text-center" style="color: var(--muted)">Seret file ke island untuk menaruhnya di rak.</p>
    <div v-else class="h-full flex gap-2 overflow-x-auto">
      <div v-for="f in items" :key="f.path" class="card w-24 shrink-0 flex flex-col items-center gap-1" :class="{ 'opacity-40': !f.exists }" :title="f.path">
        <button class="file" :title="'Buka ' + f.name" :disabled="!f.exists" @click="fail(api.shelfOpen(f.path, false))">{{ kind(f.name) }}</button>
        <span class="w-full truncate text-center">{{ f.name }}</span>
        <div class="flex gap-2" style="color: var(--muted)">
          <button :disabled="!f.exists" @click="fail(api.shelfOpen(f.path, true))">Folder</button>
          <button title="Keluarkan dari rak (file tidak dihapus)" @click="fail(api.shelfRemove(f.path))">✕</button>
        </div>
      </div>
    </div>
  </div>
</template>

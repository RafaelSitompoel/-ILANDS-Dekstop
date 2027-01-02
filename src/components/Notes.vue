<script setup lang="ts">
import { computed, nextTick, onMounted, ref } from "vue";

interface Note { id: number; text: string }
function load(): Note[] {
  try {
    const saved = JSON.parse(localStorage.getItem("notes") ?? "[]") as Note[];
    if (saved.length) return saved;
  } catch { /* start empty */ }
  return [{ id: Date.now(), text: "" }];
}
const notes = ref(load());
const index = ref(0);
const note = computed(() => notes.value[index.value]);
const area = ref<HTMLTextAreaElement>();
const confirming = ref(false);
const save = () => localStorage.setItem("notes", JSON.stringify(notes.value));
const focus = () => nextTick(() => area.value?.focus());

function add() {
  if (notes.value[0].text.trim()) notes.value.unshift({ id: Date.now(), text: "" });
  index.value = 0;
  save();
  focus();
}
function remove() {
  if (note.value.text.trim() && !confirming.value) return void (confirming.value = true);
  confirming.value = false;
  notes.value.splice(index.value, 1);
  if (!notes.value.length) notes.value.push({ id: Date.now(), text: "" });
  index.value = Math.min(index.value, notes.value.length - 1);
  save();
}
onMounted(focus);
defineExpose({ add });
</script>
<template>
  <div class="h-full flex flex-col gap-2 text-xs">
    <textarea ref="area" v-model="note.text" maxlength="5000" placeholder="Tulis catatan…" aria-label="Catatan" class="flex-1 min-h-0 resize-none text-sm" @input="save(); confirming = false" />
    <div class="flex items-center gap-2">
      <button class="chip" title="Catatan sebelumnya" :disabled="index === 0" @click="index--; confirming = false">‹</button>
      <span style="color: var(--muted)">{{ index + 1 }} / {{ notes.length }}</span>
      <button class="chip" title="Catatan berikutnya" :disabled="index >= notes.length - 1" @click="index++; confirming = false">›</button>
      <span class="flex-1" />
      <button class="chip" @click="remove">{{ confirming ? "Klik lagi untuk hapus" : "Hapus" }}</button>
      <button class="chip on" @click="add">Baru</button>
    </div>
  </div>
</template>

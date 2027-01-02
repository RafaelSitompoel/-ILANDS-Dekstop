<script setup lang="ts">
import { computed, nextTick, onMounted, ref } from "vue";
import { api } from "../services/api";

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
const busy = ref(false);
const summary = ref("");
async function summarize() {
  busy.value = true;
  summary.value = "";
  try { summary.value = await api.ask("summarize", note.value.text); }
  catch (e) { summary.value = String(e); }
  finally { busy.value = false; }
}
onMounted(focus);
defineExpose({ add });
</script>
<template>
  <div class="h-full flex flex-col gap-2 text-xs">
    <textarea ref="area" v-model="note.text" maxlength="5000" placeholder="Tulis catatan…" aria-label="Catatan" class="flex-1 min-h-0 resize-none text-sm" @input="save(); confirming = false" />
    <div v-if="summary" class="card max-h-24 overflow-y-auto whitespace-pre-wrap" style="user-select: text">
      <button class="float-right" title="Tutup ringkasan" @click="summary = ''">✕</button>{{ summary }}
    </div>
    <div class="flex items-center gap-2">
      <button class="chip" title="Catatan sebelumnya" :disabled="index === 0" @click="index--; confirming = false; summary = ''">‹</button>
      <span style="color: var(--muted)">{{ index + 1 }} / {{ notes.length }}</span>
      <button class="chip" title="Catatan berikutnya" :disabled="index >= notes.length - 1" @click="index++; confirming = false; summary = ''">›</button>
      <span class="flex-1" />
      <button class="chip" title="Ringkas catatan dengan AI" :disabled="busy || !note.text.trim()" @click="summarize">{{ busy ? "Meringkas…" : "Ringkas" }}</button>
      <button class="chip" @click="remove">{{ confirming ? "Klik lagi untuk hapus" : "Hapus" }}</button>
      <button class="chip on" @click="add">Baru</button>
    </div>
  </div>
</template>

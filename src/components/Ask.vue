<script setup lang="ts">
import { nextTick, onMounted, ref } from "vue";
import { api, type AiTask } from "../services/api";
import { calculate, formatNumber, parseCurrency } from "../services/calc";
import { useSettings } from "../stores/settings";

const settings = useSettings();
const input = ref("");
const answer = ref("");
const source = ref("");
const error = ref("");
const busy = ref(false);
const field = ref<HTMLTextAreaElement>();
const focus = () => nextTick(() => field.value?.focus());
onMounted(focus);
defineExpose({ focus });

/** Sums and exchange rates are answered here; everything else goes to Gemini. */
async function run(task: AiTask) {
  const text = input.value.trim();
  if (!text || busy.value) return;
  busy.value = true;
  error.value = answer.value = source.value = "";
  try {
    const money = task === "ask" ? parseCurrency(text) : null;
    const sum = task === "ask" ? calculate(text) : null;
    if (money) {
      const { rate, date } = await api.rate(money.from, money.to);
      answer.value = `${formatNumber(money.amount)} ${money.from} = ${formatNumber(money.amount * rate)} ${money.to}`;
      source.value = `Kurs acuan Frankfurter${date ? `, ${date}` : ""}`;
    } else if (sum !== null) {
      answer.value = `= ${formatNumber(sum)}`;
      source.value = "Dihitung di komputer ini";
    } else {
      answer.value = await api.ask(task, text);
      source.value = "Jawaban Gemini";
    }
  } catch (e) { error.value = String(e); }
  finally { busy.value = false; }
}
const copy = () => navigator.clipboard.writeText(answer.value).then(() => (source.value = "Tersalin"), (e) => (error.value = String(e)));
</script>
<template>
  <div class="h-full flex flex-col gap-2 text-xs">
    <div class="ask">
      <textarea ref="field" v-model="input" rows="2" maxlength="8000" aria-label="Pertanyaan" placeholder="Tanya apa saja, 100 usd ke idr, atau 15% dari 200" @keydown.enter.exact.prevent="run('ask')" />
    </div>
    <div class="flex gap-2">
      <button class="chip on" :disabled="busy || !input.trim()" @click="run('ask')">{{ busy ? "Menunggu…" : "Tanya" }}</button>
      <button class="chip" :disabled="busy || !input.trim()" @click="run('translate')">Terjemahkan ke {{ settings.value!.translateTo }}</button>
      <button class="chip" :disabled="busy || !input.trim()" @click="run('fix')">Perbaiki tulisan</button>
    </div>
    <div class="flex-1 min-h-0 overflow-y-auto" aria-live="polite">
      <p v-if="error" style="color: #ff9f0a">{{ error }}</p>
      <template v-else-if="answer">
        <p class="text-[14px] whitespace-pre-wrap" style="user-select: text">{{ answer }}</p>
        <p class="mt-1 flex gap-2" style="color: var(--muted)"><span>{{ source }}</span><button class="underline" @click="copy">Salin</button></p>
      </template>
    </div>
  </div>
</template>

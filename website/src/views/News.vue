<script setup lang="ts">
import { t } from "../site";
import { useReleases } from "../useReleases";

const { releases, state } = useReleases();
const highlights: Record<string, [string, string][]> = {
  "v1.2.0": [["Island baru: notch hitam dengan cincin tugas, jam, dan gelombang.", "A new island: a black notch with a task ring, clock and wave."], ["Tugas dan kalender, Tanya AI, hitungan dan kurs, Rak file.", "Tasks and calendar, Ask AI, sums and currency, a file shelf."], ["Pomodoro, waktu shalat, lirik melayang, widget baru.", "Pomodoro, prayer times, floating lyrics, new widgets."]],
  "v1.1.0": [["Nama baru: Atol.", "New name: Atol."], ["Tampilan notch lebih bersih.", "A cleaner notch."], ["Pengaturan di Windows diuji otomatis.", "Settings on Windows are tested automatically."]],
  "v1.0.1": [["Perbaikan jendela Pengaturan putih di Windows.", "Fixed the blank Settings window on Windows."], ["Catatan dan widget.", "Notes and widgets."]],
  "v1.0.0": [["Rilis pertama.", "First release."]],
};
</script>
<template>
  <section class="hero"><h1 class="title">{{ t("Yang baru.", "What’s new.") }}</h1></section>
  <section class="!pt-0 flex flex-col gap-4">
    <p v-if="state === 'loading'" class="text-center">…</p>
    <p v-else-if="!releases.length" class="text-center">{{ t("Daftar rilis belum bisa ditampilkan.", "Releases are not available right now.") }}</p>
    <article v-for="r in releases" :key="r.tag_name" class="card">
      <h2>{{ r.tag_name }}</h2>
      <p class="muted">{{ new Date(r.published_at).toLocaleDateString(t("id-ID", "en-GB"), { dateStyle: "long" }) }}</p>
      <ul v-if="highlights[r.tag_name]" class="list-disc pl-5 mt-3"><li v-for="[id, en] in highlights[r.tag_name]" :key="id">{{ t(id, en) }}</li></ul>
      <p v-else class="whitespace-pre-line mt-3">{{ r.body }}</p>
    </article>
  </section>
</template>

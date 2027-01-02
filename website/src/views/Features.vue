<script setup lang="ts">
import Stage from "../components/Stage.vue";
import { asset, t } from "../site";
</script>
<template>
  <section class="hero"><h1 class="title">{{ t("Semua dalam satu pandangan.", "Everything at a glance.") }}</h1><p class="lead">{{ t("Arahkan kursor, notch terbuka. Geser atau klik panah untuk pindah halaman.", "Hover and the notch opens. Swipe or use the arrows to change pages.") }}</p></section>
  <section class="grid gap-4 md:grid-cols-2">
    <article class="card"><h2>{{ t("Musik", "Music") }}</h2><p>{{ t("Sampul, progres, acak, volume, dan kontrol pemutar sistem atau Spotify.", "Artwork, progress, shuffle, volume and control of your system player or Spotify.") }}</p><Stage kind="music" /></article>
    <article class="card"><h2>{{ t("Lirik tersinkron", "Synced lyrics") }}</h2><p>{{ t("Dari LRCLIB atau file .lrc Anda.", "From LRCLIB or your own .lrc files.") }}</p><Stage kind="lyrics" /></article>
    <article class="card"><h2>{{ t("Catatan", "Notes") }}</h2><p>{{ t("Tekan Ctrl + Alt + N lalu tulis. Tersimpan di komputer Anda.", "Press Ctrl + Alt + N and write. Saved on your computer.") }}</p><Stage kind="notes" /></article>
    <article class="card"><h2>Widget</h2><p>{{ t("Cuaca, shalat berikutnya, tugas, fokus, bulan, jam dunia, dan lainnya.", "Weather, next prayer, tasks, focus, moon, world clock and more.") }}</p><Stage kind="widgets" /></article>
  </section>
  <section><h2 class="h2">{{ t("Tangkapan layar asli", "Real screenshots") }}</h2>
    <div class="grid gap-4 md:grid-cols-2">
      <img class="card !p-0 w-full" :src="asset('island-music.png')" alt="Music" />
      <img class="card !p-0 w-full" :src="asset('island-notifications.png')" alt="Notifications" />
      <img class="card !p-0 w-full md:col-span-2" :src="asset('island-tasks.png')" alt="Tasks and calendar" />
      <img class="card !p-0 w-full md:col-span-2" :src="asset('settings.png')" alt="Settings" />
    </div>
  </section>
  <section><h2 class="h2">{{ t("Baru di 1.2", "New in 1.2") }}</h2>
    <div class="grid gap-6 sm:grid-cols-2 lg:grid-cols-3">
      <div><b>{{ t("Tugas dan kalender", "Tasks and calendar") }}</b><p class="muted">{{ t("Daftar hari ini, pengingat per jam, dan kalender bulanan.", "Today’s list, timed reminders and a month view.") }}</p></div>
      <div><b>{{ t("Tanya AI", "Ask AI") }}</b><p class="muted">{{ t("Tanya, terjemahkan, dan ringkas dengan API key Gemini milik Anda.", "Ask, translate and summarise with your own Gemini key.") }}</p></div>
      <div><b>{{ t("Hitungan dan kurs", "Sums and currency") }}</b><p class="muted">{{ t("Ketik 15% dari 200 atau 100 usd ke idr.", "Type 15% of 200 or 100 usd to idr.") }}</p></div>
      <div><b>{{ t("Rak file", "File shelf") }}</b><p class="muted">{{ t("Seret file ke island, buka lagi kapan saja.", "Drop files on the island and open them later.") }}</p></div>
      <div><b>{{ t("Shalat dan Pomodoro", "Prayer and Pomodoro") }}</b><p class="muted">{{ t("Waktu shalat dihitung di komputer Anda, sesi fokus dicatat.", "Prayer times worked out on your computer, focus sessions counted.") }}</p></div>
      <div><b>{{ t("Lirik melayang", "Floating lyrics") }}</b><p class="muted">{{ t("Baris yang dinyanyikan tampil di bawah layar.", "The current line at the bottom of your screen.") }}</p></div>
    </div>
  </section>
  <section><h2 class="h2">{{ t("Juga ada", "Also included") }}</h2>
    <div class="grid gap-6 sm:grid-cols-2 lg:grid-cols-4">
      <div><b>{{ t("Notifikasi", "Notifications") }}</b><p class="muted">{{ t("Riwayat dan pengelompokan. Notifikasi aplikasi lain di Linux.", "History and grouping. Other apps’ notifications on Linux.") }}</p></div>
      <div><b>{{ t("Status sistem", "System status") }}</b><p class="muted">CPU, RAM, {{ t("baterai, Wi-Fi, volume.", "battery, Wi-Fi, volume.") }}</p></div>
      <div><b>Timer</b><p class="muted">{{ t("Timer, stopwatch, pengingat, kalender .ics.", "Timer, stopwatch, reminders, .ics calendar.") }}</p></div>
      <div><b>{{ t("Pintasan sendiri", "Your shortcuts") }}</b><p class="muted">{{ t("Klik di Pengaturan, tekan tombolnya.", "Click in Settings and press the keys.") }}</p></div>
    </div>
  </section>
</template>

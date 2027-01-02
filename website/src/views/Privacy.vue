<script setup lang="ts">
import { t } from "../site";
</script>
<template>
  <section class="hero"><h1 class="title">{{ t("Milik Anda, di komputer Anda.", "Yours, on your computer.") }}</h1></section>
  <section class="!pt-0 grid gap-4 md:grid-cols-3">
    <article class="card"><h2>{{ t("Tersimpan lokal", "Stored locally") }}</h2><p class="muted">{{ t("Catatan dan pengaturan ada di folder pengguna Anda. Token Spotify dan API key di keychain sistem.", "Notes and settings stay in your user folder. The Spotify token and API key are kept in the system keychain.") }}</p></article>
    <article class="card"><h2>{{ t("Tanpa akun", "No account") }}</h2><p class="muted">{{ t("Tidak ada pendaftaran, pelacakan, atau analitik.", "No sign-up, tracking or analytics.") }}</p></article>
    <article class="card"><h2>{{ t("Opsional", "Opt-in") }}</h2><p class="muted">{{ t("Clipboard, unduhan, screenshot, dan notifikasi aplikasi lain mati secara bawaan.", "Clipboard, downloads, screenshots and other apps’ notifications are off by default.") }}</p></article>
  </section>
  <section><h2 class="h2">{{ t("Data yang keluar dari komputer", "What leaves your computer") }}</h2>
    <ul class="card list-disc !pl-10 flex flex-col gap-2">
      <li>{{ t("Judul dan artis lagu ke LRCLIB saat lirik dibuka.", "Song title and artist to LRCLIB when you open lyrics.") }}</li>
      <li>{{ t("Nama kota ke Open-Meteo jika cuaca diisi.", "City name to Open-Meteo if weather is set.") }}</li>
      <li>{{ t("Teks yang Anda kirim di Tanya atau Ringkas ke Google Gemini, hanya saat tombolnya ditekan.", "Text you send through Ask or Summarise goes to Google Gemini, only when you press the button.") }}</li>
      <li>{{ t("Kode mata uang ke Frankfurter, dan nama kota shalat ke Open-Meteo.", "Currency codes to Frankfurter, and your prayer city to Open-Meteo.") }}</li>
      <li>{{ t("Permintaan ke Spotify, alamat kalender Anda, dan GitHub untuk pembaruan.", "Requests to Spotify, your calendar address and GitHub for updates.") }}</li>
      <li>{{ t("Website ini memuat daftar rilis dari GitHub.", "This website loads the release list from GitHub.") }}</li>
    </ul>
  </section>
  <section><h2 class="h2">{{ t("Keamanan", "Security") }}</h2>
    <p class="card">{{ t("Setiap rilis menyertakan SHA256SUMS. Tidak ada perangkat lunak yang bisa dijamin 100% bebas risiko; kode sumbernya terbuka.", "Every release includes SHA256SUMS. No software can be guaranteed 100% risk free; the source code is open.") }}</p>
  </section>
</template>

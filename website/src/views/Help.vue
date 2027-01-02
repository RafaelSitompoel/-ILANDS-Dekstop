<script setup lang="ts">
import { t } from "../site";
import { REPO } from "../releases";

const install = [
  ["Windows", "Jalankan file -setup.exe. Jika SmartScreen muncul, klik More info lalu Run anyway.", "Run the -setup.exe file. If SmartScreen appears, choose More info, then Run anyway."],
  ["macOS", "Buka .dmg, seret Atol ke Applications. Klik kanan lalu Open pada pertama kali.", "Open the .dmg and drag Atol to Applications. Right-click, then Open the first time."],
  ["Ubuntu / Debian", "sudo apt install ./Atol_*.deb", "sudo apt install ./Atol_*.deb"],
  ["Fedora", "sudo dnf install ./Atol-*.rpm", "sudo dnf install ./Atol-*.rpm"],
  ["Arch", "sudo pacman -U atol-*.pkg.tar.zst", "sudo pacman -U atol-*.pkg.tar.zst"],
  ["AppImage", "chmod +x Atol*.AppImage lalu jalankan.", "chmod +x Atol*.AppImage, then run it."],
  ["Flatpak", "flatpak install --user Atol_*.flatpak", "flatpak install --user Atol_*.flatpak"],
];
const faq = [
  ["Apakah perlu Spotify Premium?", "Tidak untuk pemutar di komputer yang sama. Premium diperlukan untuk mengontrol perangkat lain.", "Do I need Spotify Premium?", "Not for a player on the same computer. Premium is needed to control other devices."],
  ["Mengapa lagu saya tidak ada liriknya?", "Lirik berasal dari basis data komunitas LRCLIB atau file Anda sendiri.", "Why does my song have no lyrics?", "Lyrics come from the LRCLIB community database or your own files."],
  ["Bagaimana membuka Pengaturan?", "Buka notch lalu klik ikon gerigi, atau lewat ikon tray.", "How do I open Settings?", "Open the notch and click the gear, or use the tray icon."],
  ["Apakah berjalan di Wayland?", "Atol memakai XWayland agar bisa menempel di atas layar.", "Does it run on Wayland?", "Atol uses XWayland so it can sit at the top of the screen."],
];
</script>
<template>
  <section class="hero"><h1 class="title">{{ t("Bantuan.", "Help.") }}</h1></section>
  <section class="!pt-0"><h2 class="h2">{{ t("Cara memasang", "Installing") }}</h2>
    <div class="card flex flex-col gap-3"><p v-for="[os, id, en] in install" :key="os"><b>{{ os }}:</b> {{ t(id, en) }}</p></div>
  </section>
  <section><h2 class="h2">FAQ</h2>
    <details v-for="[qi, ai, qe, ae] in faq" :key="qi" class="card !py-4 mb-2"><summary>{{ t(qi, qe) }}</summary><p class="muted mt-2">{{ t(ai, ae) }}</p></details>
    <p class="mt-4"><a class="accent" :href="`https://github.com/${REPO}/issues`">{{ t("Laporkan masalah", "Report a problem") }} ›</a></p>
  </section>
</template>

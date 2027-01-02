<script setup lang="ts">
import { computed, onMounted, ref } from "vue";
import Stage from "../components/Stage.vue";
import { downloads, fetchReleases, REPO, type Release } from "../releases";

const releases = ref<Release[]>([]);
const state = ref<"loading" | "ready" | "error">("loading");
onMounted(() => fetchReleases().then((r) => { releases.value = r; state.value = "ready"; }, () => (state.value = "error")));
const latest = computed(() => releases.value[0]);
const files = computed(() => downloads(latest.value));
const releasesUrl = `https://github.com/${REPO}/releases`;
const shot = (name: string) => `./${name}.png`;

const showcase = [
  ["music", "Musik,", "dari pemutar yang sudah Anda pakai."],
  ["lyrics", "Lirik", "yang menyala baris demi baris."],
  ["notes", "Catatan.", "Tekan Ctrl + Alt + N dan tulis dari mana saja."],
  ["widgets", "Widget,", "dua sekaligus, sesuai pilihan Anda."],
] as const;

const features = [
  ["Catatan dan widget", "Catatan cepat, kalender mingguan, baterai, jam dunia, hitung mundur, dan pengingat minum."],
  ["Musik", "Kontrol Spotify dan pemutar sistem: judul, artis, sampul, progres, acak."],
  ["Lirik tersinkron", "Dari LRCLIB atau file .lrc sendiri, dengan sorotan dan gulir otomatis."],
  ["Notifikasi", "Riwayat, pengelompokan, suara. Cermin notifikasi aplikasi lain di Linux."],
  ["Sistem", "CPU, RAM, baterai, suhu, Wi-Fi, volume, kecerahan sesuai dukungan OS."],
  ["Produktivitas", "Timer, stopwatch, pengingat, kalender .ics, cuaca."],
  ["Aman", "Update bertanda tangan, tanpa hak administrator, fitur privasi mati secara bawaan."],
];
const faq = [
  ["Apakah perlu Spotify Premium?", "Tidak untuk pemutar di komputer yang sama. Premium diperlukan untuk mengontrol perangkat lain lewat Spotify Web API."],
  ["Mengapa lagu saya tidak ada liriknya?", "Lirik berasal dari basis data komunitas LRCLIB atau file Anda. Spotify tidak menyediakan lirik lewat API publik."],
  ["Mengapa Windows atau macOS memberi peringatan saat memasang?", "Rilis yang belum ditandatangani sertifikat berbayar memicu SmartScreen atau Gatekeeper. Cocokkan checksum sebelum melanjutkan."],
  ["Apakah berjalan di Wayland?", "ILANDS memakai XWayland agar bisa menempel di atas layar. Tanpa XWayland, posisi ditentukan oleh compositor."],
];
</script>

<template>
  <section id="home" class="text-center !pt-20">
    <p class="accent font-semibold mb-4">ILANDS {{ latest?.tag_name }}</p>
    <h1 class="headline">Bagian atas layar,<br />kini hidup.</h1>
    <p class="mt-6 mb-8 opacity-70 max-w-xl mx-auto text-lg">Musik, lirik, catatan, widget, dan notifikasi di satu notch kecil. Untuk Windows, macOS, dan Linux.</p>
    <a class="btn" href="#download">Unduh ILANDS</a>
  </section>

  <section aria-label="Pratinjau" class="flex flex-col gap-14">
    <figure v-for="[kind, strong, rest] in showcase" :key="kind">
      <Stage :kind="kind" />
      <figcaption class="text-center mt-4 text-lg opacity-80"><b>{{ strong }}</b> <span class="opacity-70">{{ rest }}</span></figcaption>
    </figure>
    <p class="text-center text-xs opacity-40">Pratinjau di atas adalah ilustrasi. Tangkapan layar asli ada di bawah.</p>
  </section>

  <section id="features"><h2>Fitur</h2>
    <div class="grid gap-4 sm:grid-cols-2 lg:grid-cols-3"><article v-for="[t, d] in features" :key="t" class="glass p-5"><h3 class="font-semibold mb-1">{{ t }}</h3><p class="opacity-70 text-sm">{{ d }}</p></article></div>
  </section>

  <section id="screenshots"><h2>Screenshots</h2>
    <div class="grid gap-4 md:grid-cols-2">
      <img class="glass w-full" :src="shot('island-music')" alt="Pemutar musik di island" />
      <img class="glass w-full" :src="shot('island-notifications')" alt="Riwayat notifikasi" />
      <img class="glass w-full md:col-span-2" :src="shot('settings')" alt="Settings Center" />
    </div>
  </section>

  <section id="download"><h2>Download</h2>
    <p v-if="state === 'loading'">Memuat daftar rilis…</p>
    <p v-else-if="state === 'error'">Daftar rilis tidak bisa dimuat. Lihat <a class="underline" :href="releasesUrl">halaman rilis GitHub</a>.</p>
    <p v-else-if="!files.length">Belum ada file rilis. Tombol unduh akan muncul otomatis setelah rilis pertama terbit.</p>
    <template v-else>
      <p class="mb-4 opacity-70">Versi {{ latest!.tag_name }} · {{ new Date(latest!.published_at).toLocaleDateString("id-ID") }}</p>
      <div class="grid gap-3 sm:grid-cols-2">
        <a v-for="f in files" :key="f.label" class="glass p-4 flex justify-between hover:border-orange-400" :href="f.asset.browser_download_url"><b>{{ f.label }}</b><span class="opacity-60">{{ (f.asset.size / 1048576).toFixed(1) }} MB</span></a>
      </div>
    </template>
  </section>

  <section id="requirements"><h2>Kebutuhan sistem</h2>
    <ul class="glass p-5 list-disc pl-10 opacity-80"><li>Windows 10 1809 atau Windows 11, dengan WebView2</li><li>macOS 11 atau lebih baru</li><li>Linux dengan WebKitGTK 4.1 (Ubuntu 22.04+, Debian 12+, Fedora 39+, Arch), sesi X11 atau XWayland</li></ul>
  </section>

  <section id="documentation"><h2>Panduan instalasi</h2>
    <div class="glass p-5 text-sm flex flex-col gap-2">
      <p><b>Windows:</b> jalankan file .exe. Tidak perlu hak administrator.</p>
      <p><b>macOS:</b> buka .dmg lalu seret ILANDS ke Applications.</p>
      <p><b>Ubuntu/Debian:</b> <code>sudo apt install ./ILANDS_*.deb</code></p>
      <p><b>Fedora:</b> <code>sudo dnf install ./ILANDS-*.rpm</code></p>
      <p><b>Arch:</b> <code>sudo pacman -U ilands-*.pkg.tar.zst</code></p>
      <p><b>AppImage:</b> <code>chmod +x ILANDS*.AppImage && ./ILANDS*.AppImage</code></p>
      <p><b>Flatpak:</b> <code>flatpak install --user ILANDS.flatpak</code></p>
      <a class="underline" :href="`https://github.com/${REPO}/tree/main/docs`">Dokumentasi lengkap</a>
    </div>
  </section>

  <section id="changelog"><h2>Changelog</h2>
    <p v-if="!releases.length" class="opacity-70">Belum ada rilis yang diterbitkan.</p>
    <article v-for="r in releases" :key="r.tag_name" class="glass p-5 mb-3"><h3 class="font-semibold">{{ r.name || r.tag_name }}</h3><p class="whitespace-pre-line text-sm opacity-70">{{ r.body }}</p></article>
  </section>

  <section id="security"><h2>Keamanan</h2>
    <div class="glass p-5 text-sm flex flex-col gap-2 opacity-85">
      <p>Paket update ditandatangani dan diverifikasi aplikasi sebelum dipasang. Setiap rilis menyertakan file SHA256SUMS. Dependency diaudit di CI.</p>
      <p>Tidak ada perangkat lunak yang bisa dijamin 100% bebas risiko. Kode sumbernya terbuka untuk diperiksa.</p>
    </div>
  </section>

  <section id="faq"><h2>FAQ</h2><details v-for="[q, a] in faq" :key="q" class="glass p-4 mb-2"><summary>{{ q }}</summary><p class="mt-2 opacity-70">{{ a }}</p></details></section>
</template>

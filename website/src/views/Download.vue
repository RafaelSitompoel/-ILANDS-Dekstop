<script setup lang="ts">
import { page, t } from "../site";
import { REPO } from "../releases";
import { useReleases } from "../useReleases";

const { state, latest, files } = useReleases();
</script>
<template>
  <section class="hero"><h1 class="title">{{ t("Unduh Atol.", "Get Atol.") }}</h1>
    <p class="lead">{{ latest ? `${t("Versi", "Version")} ${latest.tag_name} · ${new Date(latest.published_at).toLocaleDateString(t("id-ID", "en-GB"))}` : t("Pilih sistem operasi Anda.", "Choose your operating system.") }}</p>
  </section>
  <section class="!pt-0">
    <p v-if="state === 'loading'" class="text-center">{{ t("Memuat daftar rilis…", "Loading releases…") }}</p>
    <p v-else-if="state === 'error'" class="text-center">{{ t("Daftar rilis tidak bisa dimuat.", "Could not load releases.") }} <a class="underline" :href="`https://github.com/${REPO}/releases`">GitHub Releases</a></p>
    <p v-else-if="!files.length" class="text-center">{{ t("Belum ada file rilis.", "No release files yet.") }}</p>
    <div v-else class="grid gap-3 sm:grid-cols-2">
      <a v-for="f in files" :key="f.label" class="card flex justify-between !py-4 hover:border-white/40" :href="f.asset.browser_download_url"><b>{{ f.label }}</b><span class="opacity-50">{{ (f.asset.size / 1048576).toFixed(1) }} MB</span></a>
    </div>
    <p class="text-center mt-6"><a class="accent" :href="page('bantuan')">{{ t("Cara memasang", "Install help") }} ›</a></p>
  </section>
  <section><h2 class="h2">{{ t("Kebutuhan sistem", "System requirements") }}</h2>
    <ul class="card list-disc !pl-10"><li>Windows 10 (1809+) / Windows 11, WebView2</li><li>macOS 11+</li><li>Linux: WebKitGTK 4.1 (Ubuntu 22.04+, Debian 12+, Fedora 39+, Arch), X11 / XWayland</li></ul>
  </section>
</template>

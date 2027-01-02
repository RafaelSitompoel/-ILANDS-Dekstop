<script setup lang="ts">
import type { Component } from "vue";
import { asset, lang, page, t } from "./site";
import { REPO } from "./releases";

defineProps<{ view: Component; name: string }>();
const links = [
  ["features", "fitur", "Fitur", "Features"],
  ["news", "yang-baru", "Yang baru", "What’s new"],
  ["help", "bantuan", "Bantuan", "Help"],
  ["privacy", "privasi", "Privasi", "Privacy"],
] as const;
</script>
<template>
  <header class="topbar">
    <nav class="wrap flex items-center gap-4 h-14">
      <a :href="page('')" class="flex items-center gap-2 font-bold mr-auto"><img :src="asset('icon.png')" alt="" class="size-7" />Atol</a>
      <div class="links">
        <a v-for="[id, folder, idText, enText] in links" :key="id" :href="page(folder)" :class="{ here: name === id }">{{ t(idText, enText) }}</a>
      </div>
      <div class="langs" role="group" aria-label="Language">
        <button :class="{ on: lang === 'en' }" @click="lang = 'en'">EN</button>
        <button :class="{ on: lang === 'id' }" @click="lang = 'id'">ID</button>
      </div>
      <a :href="page('download')" class="btn !py-1.5 !px-4 text-sm whitespace-nowrap">{{ t("Unduh", "Get Atol") }}</a>
    </nav>
  </header>
  <main class="wrap min-h-[70vh]"><component :is="view" /></main>
  <footer class="wrap footer">
    <span>© 2027 Atol · {{ t("Lirik dari", "Lyrics by") }} <a href="https://lrclib.net">LRCLIB</a> · {{ t("Cuaca dari", "Weather by") }} <a href="https://open-meteo.com">Open-Meteo</a></span>
    <span class="flex gap-4"><a :href="page('privasi')">{{ t("Privasi", "Privacy") }}</a><a :href="page('bantuan')">{{ t("Bantuan", "Help") }}</a><a :href="page('download')">Download</a><a :href="`https://github.com/${REPO}`">GitHub</a></span>
  </footer>
</template>

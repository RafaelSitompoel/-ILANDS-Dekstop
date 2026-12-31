<script setup lang="ts">
import Home from "./views/Home.vue";
import { REPO } from "./releases";
const links = ["Home", "Features", "Screenshots", "Download", "Changelog", "Documentation"];
</script>
<template>
  <header class="sticky top-0 z-10 px-4 py-3">
    <nav class="glass max-w-5xl mx-auto flex items-center gap-4 px-5 py-2 text-sm overflow-x-auto">
      <b class="mr-auto">ILANDS</b>
      <a v-for="l in links" :key="l" :href="`#${l.toLowerCase()}`" class="opacity-70 hover:opacity-100">{{ l }}</a>
      <a :href="`https://github.com/${REPO}`" class="opacity-70 hover:opacity-100">GitHub</a>
    </nav>
  </header>
  <main class="max-w-5xl mx-auto px-4"><Home /></main>
  <footer class="text-center text-xs opacity-50 py-8">ILANDS · MIT · Tidak berafiliasi dengan Apple atau Spotify.</footer>
</template>

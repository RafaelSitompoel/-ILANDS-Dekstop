<script setup lang="ts">
import Stage from "../components/Stage.vue";
import { page, t } from "../site";
import { useReleases } from "../useReleases";

const { latest, files } = useReleases();
</script>
<template>
  <section class="hero">
    <a :href="page('yang-baru')" class="accent font-semibold">Atol {{ latest?.tag_name }} · {{ t("Lihat yang baru", "See what’s new") }} ›</a>
    <h1 class="headline mt-4">{{ t("Bagian atas layar,", "The top of your screen,") }}<br />{{ t("kini hidup.", "now alive.") }}</h1>
    <p class="lead">{{ t("Musik, lirik, catatan, widget, dan harimu di satu notch kecil.", "Music, lyrics, notes, widgets and your day in one small notch.") }}</p>
    <div class="flex justify-center gap-3 flex-wrap">
      <a class="btn" :href="page('download')">{{ t("Unduh Atol", "Download Atol") }}</a>
      <a class="btn ghost" :href="page('fitur')">{{ t("Jelajahi fitur", "Explore features") }}</a>
    </div>
    <p v-if="files.length" class="mt-4 text-xs opacity-50">{{ t("Gratis · Windows, macOS, Linux", "Free · Windows, macOS, Linux") }}</p>
  </section>

  <section class="flex flex-col gap-14">
    <figure v-for="[kind, idStrong, idRest, enStrong, enRest] in ([
      ['music', 'Musik,', 'dari pemutar yang sudah Anda pakai.', 'Music,', 'with the player you already use.'],
      ['lyrics', 'Lirik', 'yang menyala baris demi baris.', 'Lyrics', 'that light up line by line.'],
      ['notes', 'Catatan.', 'Ctrl + Alt + N, dari mana saja.', 'Notes.', 'Ctrl + Alt + N, from anywhere.'],
      ['widgets', 'Widget,', 'dua sekaligus.', 'Widgets,', 'two at a glance.'],
    ] as const)" :key="kind">
      <Stage :kind="kind" />
      <figcaption class="text-center mt-4 text-lg"><b>{{ t(idStrong, enStrong) }}</b> <span class="opacity-60">{{ t(idRest, enRest) }}</span></figcaption>
    </figure>
    <p class="text-center text-xs opacity-40">{{ t("Pratinjau di atas adalah ilustrasi.", "The previews above are illustrations.") }}</p>
  </section>
</template>

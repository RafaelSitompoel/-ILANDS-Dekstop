<script setup lang="ts">
defineProps<{ name: string; size?: number }>();
const paths: Record<string, string> = {
  play: "M7 4v16l13-8z",
  pause: "M6 4h4v16H6zM14 4h4v16h-4z",
  next: "M2 6l10 6-10 6zM12 6l10 6-10 6z",
  prev: "M22 6l-10 6 10 6zM12 6L2 12l10 6z",
  shuffle: "M3 6h4l10 12h2v-3l4 4-4 4v-3h-4L5 8H3zM3 16h2l3-3 1.5 1.8L7 18H3zM12 10l3-4h4V3l4 4-4 4V8h-3l-2.5 3z",
  lyrics: "M4 5h16v2H4zM4 11h11v2H4zM4 17h14v2H4z",
  home: "M12 3l9 8h-3v9h-4v-6h-4v6H6v-9H3z",
  bell: "M12 2a6 6 0 016 6v5l2 3H4l2-3V8a6 6 0 016-6zM9.5 18h5a2.5 2.5 0 01-5 0z",
  timer: "M9 2h6v2H9zM12 5a8.5 8.5 0 110 17 8.5 8.5 0 010-17zm-1 4v6h2V9z",
  gear: "M10 2h4l.5 3 2 1 3-1.500 2 3.500-2.500 2v4l2.500 2-2 3.500-3-1.500-2 1-.500 3h-4l-.500-3-2-1-3 1.500-2-3.500L5 14v-4L2.500 8l2-3.500 3 1.500 2-1zM12 9a3 3 0 100 6 3 3 0 000-6z",
  volume: "M3 9h4l5-4v14l-5-4H3zM15 8.5a5 5 0 010 7v-2a3 3 0 000-3zM17 5a9 9 0 010 14v-2a7 7 0 000-10z",
  grid: "M4 4h7v7H4zM13 4h7v7h-7zM4 13h7v7H4zM13 13h7v7h-7z",
  note: "M5 3h10l4 4v14H5zM8 10h8v2H8zM8 14h8v2H8z",
  close: "M6 4l6 6 6-6 2 2-6 6 6 6-2 2-6-6-6 6-2-2 6-6-6-6z",
};
</script>
<template>
  <svg :width="size ?? 18" :height="size ?? 18" viewBox="0 0 24 24" fill="currentColor" aria-hidden="true">
    <path :d="paths[name]" fill-rule="evenodd" />
  </svg>
</template>

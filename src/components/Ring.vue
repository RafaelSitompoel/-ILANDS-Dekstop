<script setup lang="ts">
defineProps<{ value: number; size?: number }>();
</script>
<template>
  <svg :width="size ?? 22" :height="size ?? 22" viewBox="0 0 18 18" aria-hidden="true">
    <circle cx="9" cy="9" r="7" fill="none" stroke="rgb(48 209 88 / .28)" stroke-width="3" />
    <circle v-if="value > 0" cx="9" cy="9" r="7" fill="none" stroke="#30d158" stroke-width="3" stroke-linecap="round" pathLength="100" :stroke-dasharray="`${value * 100} 100`" transform="rotate(-90 9 9)" />
  </svg>
</template>

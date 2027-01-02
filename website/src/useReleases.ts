import { computed, onMounted, ref } from "vue";
import { downloads, fetchReleases, type Release } from "./releases";

export function useReleases() {
  const releases = ref<Release[]>([]);
  const state = ref<"loading" | "ready" | "error">("loading");
  onMounted(() => fetchReleases().then((r) => { releases.value = r; state.value = "ready"; }, () => (state.value = "error")));
  const latest = computed(() => releases.value[0]);
  const files = computed(() => downloads(latest.value));
  return { releases, state, latest, files };
}

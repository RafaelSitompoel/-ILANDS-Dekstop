import { ref } from "vue";
import { listen } from "@tauri-apps/api/event";
import { api, type UpdateInfo } from "../services/api";

export function useUpdater() {
  const info = ref<UpdateInfo | null>(null);
  const status = ref("");
  const progress = ref<number | null>(null);
  const busy = ref(false);

  async function check(silent = false) {
    if (busy.value) return;
    busy.value = true;
    if (!silent) status.value = "Memeriksa pembaruan…";
    try {
      info.value = await api.checkUpdate();
      status.value = info.value ? "" : silent ? "" : "ILANDS sudah versi terbaru.";
    } catch (e) {
      if (!silent) status.value = `Gagal memeriksa pembaruan: ${e}`;
    } finally {
      busy.value = false;
    }
  }

  async function install() {
    if (busy.value) return;
    busy.value = true;
    status.value = "Mengunduh dan memverifikasi…";
    const stop = await listen<[number, number | null]>("update-progress", (e) => {
      const [received, total] = e.payload;
      progress.value = total ? Math.min(100, Math.round((received / total) * 100)) : null;
    });
    try {
      await api.installUpdate(); // restarts the app on success
    } catch (e) {
      status.value = `Pembaruan gagal: ${e}`;
    } finally {
      stop();
      busy.value = false;
      progress.value = null;
    }
  }

  return { info, status, progress, busy, check, install };
}

export const releasePage = "https://github.com/RafaelSitompoel/-ILANDS-Dekstop/releases";

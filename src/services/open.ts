import { invoke } from "@tauri-apps/api/core";

/** Open an https link in the user's browser through the opener plugin. */
export const openUrl = (url: string) => invoke("plugin:opener|open_url", { url });

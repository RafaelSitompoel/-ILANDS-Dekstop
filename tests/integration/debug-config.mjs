// Prints a TAURI_CONFIG override that opens a remote debugging port in the island webview.
import { readFileSync } from "node:fs";

const { app } = JSON.parse(readFileSync("src-tauri/tauri.conf.json", "utf8"));
app.windows[0].additionalBrowserArgs =
  "--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection --remote-debugging-port=9222";
console.log(`TAURI_CONFIG=${JSON.stringify({ app: { windows: app.windows } })}`);

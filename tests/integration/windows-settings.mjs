// Windows smoke test: start the real app, click the gear in the island and make sure
// the Settings window renders content (it once opened as a blank white window).
// Usage: node tests/integration/windows-settings.mjs path\to\ilands.exe
import { spawn } from "node:child_process";
import assert from "node:assert/strict";
import { chromium } from "playwright-core";

const port = 9222;
// The binary must be built with the TAURI_CONFIG printed by debug-config.mjs.
const app = spawn(process.argv[2], [], { stdio: "inherit" });
app.on("exit", (code) => console.log(`app exited with code ${code}`));
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

async function until(what, fn, timeout = 60_000) {
  const end = Date.now() + timeout;
  while (Date.now() < end) {
    const value = await fn().catch(() => null);
    if (value) return value;
    await sleep(500);
  }
  throw new Error(`timed out waiting for ${what}`);
}

// A hung main thread would otherwise stall the job instead of failing it.
const watchdog = setTimeout(() => {
  console.log("::error::Windows smoke test hung");
  app.kill();
  process.exit(1);
}, 150_000);

try {
  const browser = await until("the webview", () => chromium.connectOverCDP(`http://127.0.0.1:${port}`));
  const pages = () => browser.contexts().flatMap((c) => c.pages());
  const island = await until("the island", async () => pages().find((p) => !p.url().includes("view=settings")));
  const errors = [];
  island.on("pageerror", (e) => errors.push(e.message));

  await island.locator(".island button").first().click();
  await island.getByTitle("Pengaturan").click();
  console.log("ok: clicked the gear");

  const settings = await until("the settings window", async () => pages().find((p) => p.url().includes("view=settings")), 20_000);
  await settings.getByRole("heading", { name: "Umum" }).waitFor({ timeout: 20_000 });
  assert.equal(await settings.locator("aside button").count(), 18);
  await settings.getByRole("button", { name: "Tampilan" }).click();
  await settings.getByRole("heading", { name: "Tampilan" }).waitFor({ timeout: 5_000 });
  console.log("::notice::Windows: Settings window renders all 18 categories");

  // A third window opened from a setting must not deadlock WebView2 either.
  await settings.getByRole("button", { name: "Lirik", exact: true }).click();
  const floating = settings.locator("label", { hasText: "Lirik melayang di layar" }).locator("input");
  await floating.check();
  const lyrics = await until("the floating lyrics window", async () => pages().find((p) => p.url().includes("view=lyrics")), 20_000);
  await lyrics.locator(".floating").waitFor({ timeout: 20_000 });
  await floating.uncheck();
  await until("the floating lyrics to close", async () => !pages().some((p) => p.url().includes("view=lyrics")), 10_000);
  console.log("::notice::Windows: floating lyrics window opens and closes");

  // The AI key round-trips through the Windows credential store.
  await settings.getByRole("button", { name: "AI & Terjemahan" }).click();
  await settings.getByLabel("API key Gemini").fill("smoke-test-not-a-real-key");
  await settings.getByRole("button", { name: "Simpan key" }).click();
  await settings.getByText("Tersimpan di brankas kredensial").waitFor({ timeout: 10_000 });
  await settings.getByRole("button", { name: "Hapus key" }).click();
  await settings.getByText("Belum diisi").waitFor({ timeout: 10_000 });
  console.log("::notice::Windows: API key is saved and removed");

  // The main thread must still be responsive after creating the window.
  await island.getByTitle("Ciutkan").click();
  await island.getByTitle("Ciutkan").waitFor({ state: "detached", timeout: 10_000 });
  assert.deepEqual(errors, []);
  console.log("PASS");
} catch (error) {
  console.log(`::error::Windows smoke test failed: ${String(error.message).split("\n")[0]}`);
  process.exitCode = 1;
} finally {
  clearTimeout(watchdog);
  app.kill();
  process.exit(process.exitCode ?? 0);
}

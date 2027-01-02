import { resolve } from "node:path";
import { defineConfig } from "vite";
import vue from "@vitejs/plugin-vue";
import tailwind from "@tailwindcss/vite";

// One HTML file per page. Relative base so it works under any GitHub Pages path.
const pages = ["", "fitur", "download", "yang-baru", "bantuan", "privasi"];

export default defineConfig({
  base: "./",
  plugins: [vue(), tailwind()],
  build: {
    rollupOptions: {
      input: Object.fromEntries(pages.map((p) => [p || "home", resolve(__dirname, p, "index.html")])),
    },
  },
});

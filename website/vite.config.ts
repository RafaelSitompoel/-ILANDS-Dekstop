import { defineConfig } from "vite";
import vue from "@vitejs/plugin-vue";
import tailwind from "@tailwindcss/vite";

// Relative base so the build works on GitHub Pages under any repository name.
export default defineConfig({ base: "./", plugins: [vue(), tailwind()] });

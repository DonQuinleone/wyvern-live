import { defineConfig } from "vite";
import { svelte } from "@sveltejs/vite-plugin-svelte";

export default defineConfig({
  plugins: [svelte()],
  clearScreen: false,
  server: { port: 1440, strictPort: true, proxy: { "/api": "http://127.0.0.1:1441" } },
  build: { target: "safari16", outDir: "dist", rollupOptions: { input: ["index.html", "screen.html"] } },
});

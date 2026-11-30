import { defineConfig } from "vite";

export default defineConfig({
  clearScreen: false,
  server: {
    port: 1420,
    strictPort: true,
    watch: { ignored: /[\\/](target|src-tauri|\.superpowers|docs)([\\/]|$)/ },
  },
  build: {
    target: "es2022",
    outDir: "dist",
    rollupOptions: { input: { island: "index.html", settings: "settings.html" } },
  },
});

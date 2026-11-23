import { defineConfig } from "vite";

// Dua halaman: index.html (jendela utama) + mini.html (widget melayang).
export default defineConfig({
  clearScreen: false,
  server: {
    port: 1420,
    strictPort: true,
    watch: {
      // Jangan watch output Rust — exe sedang di-lock saat compile
      // menyebabkan EBUSY di Windows (vite chokidar vs cargo).
      ignored: ["**/src-tauri/**", "**/target/**", "**/node_modules/**"],
    },
  },
  envPrefix: ["VITE_", "TAURI_"],
  build: {
    target: process.env.TAURI_ENV_PLATFORM === "windows" ? "chrome105" : "safari13",
    minify: !process.env.TAURI_ENV_DEBUG ? "esbuild" : false,
    sourcemap: !!process.env.TAURI_ENV_DEBUG,
    rollupOptions: {
      input: { main: "index.html", mini: "mini.html" },
    },
  },
});

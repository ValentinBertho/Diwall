import { defineConfig } from "vitest/config";
import vue from "@vitejs/plugin-vue";

// Configuration recommandée par Tauri : port fixe, pas d'écran effacé,
// variables TAURI_ exposées, cible WebView2 (Chromium récent).
export default defineConfig({
  plugins: [vue()],
  clearScreen: false,
  server: { port: 1420, strictPort: true, watch: { ignored: ["**/src-tauri/**", "**/crates/**"] } },
  envPrefix: ["VITE_", "TAURI_ENV_"],
  build: {
    target: "chrome110",
    // Une seule feuille de style et un seul script : moins de fichiers embarqués.
    cssCodeSplit: false,
    sourcemap: false,
  },
  test: {
    include: ["src/**/*.test.ts"],
  },
});

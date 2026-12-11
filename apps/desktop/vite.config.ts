import { defineConfig } from "vite";

// Tauri は devUrl (tauri.conf.json) の固定ポートに接続するため、ポートを固定する
export default defineConfig({
  clearScreen: false,
  server: {
    port: 1420,
    strictPort: true,
    watch: {
      ignored: ["**/src-tauri/**"],
    },
  },
});

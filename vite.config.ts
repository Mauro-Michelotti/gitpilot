import { defineConfig, type Plugin } from "vite";
import react from "@vitejs/plugin-react";
import { version } from "./package.json";

const host = process.env.TAURI_DEV_HOST;

/** Version of the splash screen in index.html, written at build time (it shows before the bundle loads). */
const htmlVersion = (): Plugin => ({
  name: "gitpilot-html-version",
  transformIndexHtml: (html) => html.replaceAll("%GITPILOT_VERSION%", version),
});

// https://v2.tauri.app/start/frontend/vite/
export default defineConfig({
  plugins: [react(), htmlVersion()],
  clearScreen: false,
  server: {
    port: 1420,
    strictPort: true,
    host: host || false,
    hmr: host ? { protocol: "ws", host, port: 1421 } : undefined,
    watch: { ignored: ["**/src-tauri/**", "**/crates/**", "**/target/**"] },
  },
  envPrefix: ["VITE_", "TAURI_ENV_*"],
  build: {
    target: process.env.TAURI_ENV_PLATFORM === "windows" ? "chrome105" : "safari15",
    minify: !process.env.TAURI_ENV_DEBUG,
    sourcemap: !!process.env.TAURI_ENV_DEBUG,
  },
});

import react from "@vitejs/plugin-react";
import { readdirSync, rmSync } from "node:fs";
import { defineConfig, type Plugin } from "vite";

/** Empty `dist` before a build, except for the file that keeps the folder in git. */
const clean: Plugin = {
  name: "clean",
  apply: "build",
  buildStart() {
    for (const f of readdirSync("dist")) if (f !== ".gitignore") rmSync(`dist/${f}`, { recursive: true });
  },
};

export default defineConfig({
  plugins: [clean, react()],
  // The page's policy allows no inline script and no data: script.
  build: { emptyOutDir: false, assetsInlineLimit: 0, modulePreload: { polyfill: false }, target: "es2022" },
  // `npm run dev` beside a running asd-server.
  server: { proxy: { "/api": "http://127.0.0.1:7337" } },
});

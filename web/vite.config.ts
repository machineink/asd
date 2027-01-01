import react from "@vitejs/plugin-react";
import { existsSync, readFileSync, readdirSync, rmSync } from "node:fs";
import { join } from "node:path";
import { defineConfig, type Plugin } from "vite";

/** Empty `dist` before a build, except for the file that keeps the folder in git. */
const clean: Plugin = {
  name: "clean",
  apply: "build",
  buildStart() {
    for (const f of readdirSync("dist")) if (f !== ".gitignore") rmSync(`dist/${f}`, { recursive: true });
  },
};

/** The licence of every package that is in the result, as their terms ask. */
const licenses: Plugin = {
  name: "licenses",
  apply: "build",
  generateBundle() {
    const all = new Map<string, string>();
    for (const id of this.getModuleIds()) {
      const dir = /^.*\/node_modules\/(?:@[^/]+\/)?[^/]+(?=\/)/.exec(id.replace(/^\0/, ""))?.[0];
      if (!dir || !existsSync(join(dir, "package.json"))) continue;
      const p = JSON.parse(readFileSync(join(dir, "package.json"), "utf8"));
      const file = readdirSync(dir).find((f) => /^licen[cs]e/i.test(f));
      if (!file && !p.license) this.error(`${p.name} has no licence`);
      const text = file ? readFileSync(join(dir, file), "utf8").trim() : "";
      all.set(p.name, `${p.name} ${p.version} (${p.license})\n\n${text}\n`);
    }
    const source = [...all.entries()].sort().map(([, t]) => t).join(`\n${"-".repeat(72)}\n\n`);
    this.emitFile({ type: "asset", fileName: "licenses.txt", source });
  },
};

export default defineConfig({
  plugins: [clean, react(), licenses],
  // The page's policy allows no inline script and no data: script.
  build: { emptyOutDir: false, assetsInlineLimit: 0, modulePreload: { polyfill: false }, target: "es2022" },
  // `npm run dev` beside a running asd-server.
  server: { proxy: { "/api": "http://127.0.0.1:7337" } },
});

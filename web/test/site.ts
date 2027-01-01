import { test as base, expect } from "@playwright/test";
import { type ChildProcess, execFileSync, spawn } from "node:child_process";
import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

/** The folder with `asd` and `asd-server`, built after the web view was. */
const BIN = process.env.ASD_BIN ?? join(import.meta.dirname, "../../target/debug");
const SAMPLE = join(import.meta.dirname, "../../scripts/sample-project.py");

export interface Site {
  url: string;
  ids: Record<string, string>;
  asd(...args: string[]): Record<string, unknown>;
  stop(): void;
}
/** A sample project of its own, with a server. */
async function start(): Promise<Site & { clean(): void }> {
  const top = mkdtempSync(join(tmpdir(), "asd-web-"));
  const dir = join(top, "sample");
  const env = { ...process.env, ASD_ACTOR: "agent:test" };
  const ids = JSON.parse(execFileSync("python3", [SAMPLE, join(BIN, "asd"), dir], { encoding: "utf8" }));
  const server: ChildProcess = spawn(join(BIN, "asd-server"), ["--port", "0"], { cwd: dir, stdio: ["ignore", "pipe", "inherit"] });
  const url = await new Promise<string>((ok, no) => {
    server.stdout!.on("data", (b) => {
      const m = /http:\S+/.exec(String(b));
      if (m) ok(m[0]);
    });
    server.on("exit", () => no(new Error("asd-server stopped")));
  });
  return {
    url,
    ids,
    asd: (...args) => JSON.parse(execFileSync(join(BIN, "asd"), args, { cwd: dir, env, encoding: "utf8" })),
    stop: () => server.kill(),
    clean: () => {
      server.kill();
      rmSync(top, { recursive: true, force: true });
    },
  };
}

/** `site` is shared by a worker's tests. `own` is for a test that changes things. */
export const test = base.extend<{ own: Site; quiet: void }, { site: Site }>({
  site: [
    // biome-ignore lint: Playwright needs the empty pattern.
    async ({}, use) => {
      const s = await start();
      await use(s);
      s.clean();
    },
    { scope: "worker" },
  ],
  own: async ({}, use) => {
    const s = await start();
    await use(s);
    s.clean();
  },
  /** No page may say anything in the console, or ask anyone else for anything. */
  quiet: [
    async ({ page }, use, info) => {
      const said: string[] = [];
      page.on("console", (m) => said.push(`${m.type()}: ${m.text()}`));
      page.on("pageerror", (e) => said.push(String(e)));
      page.on("dialog", (d) => {
        said.push(`dialog: ${d.message()}`);
        void d.dismiss();
      });
      page.on("request", (r) => {
        if (!/^(http:\/\/127\.0\.0\.1:|data:)/.test(r.url())) said.push(`asked ${r.url()}`);
      });
      await use();
      if (!info.tags.includes("@loud")) expect(said).toEqual([]);
    },
    { auto: true },
  ],
});
export { expect };

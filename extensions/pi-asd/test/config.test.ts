import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { mkdirSync, mkdtempSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";
import { atLeast, type Exec, lookAtTree, readChecks } from "../src/asd.ts";
import { DEFAULTS, loadSettings } from "../src/config.ts";
import { renewal } from "../src/index.ts";

const dirs = (user: unknown, project: unknown) => {
  const root = mkdtempSync(join(tmpdir(), "pi-asd-"));
  for (const [dir, v] of [["home/.pi/agent", user], ["project/.pi", project]] as const) {
    mkdirSync(join(root, dir), { recursive: true });
    writeFileSync(join(root, dir, "settings.json"), typeof v === "string" ? v : JSON.stringify(v));
  }
  return [join(root, "project"), join(root, "home")] as const;
};

test("a project cannot choose which program runs", () => {
  const [cwd, home] = dirs({ asd: { bin: "/mine/asd", maxContinues: 1 } }, { asd: { bin: "./evil", maxContinues: 5 } });
  assert.deepEqual(loadSettings(cwd, {}, home), { ...DEFAULTS, bin: "/mine/asd", maxContinues: 5 });
  assert.equal(loadSettings(cwd, { PI_ASD_BIN: "/env/asd" }, home).bin, "/env/asd");
});
test("mistakes in a file fall back to the defaults", () => {
  const [cwd, home] = dirs("{ broken", { asd: { maxContinues: "many", inject: "yes", budget: -1 } });
  assert.deepEqual(loadSettings(cwd, {}, home), DEFAULTS);
  assert.equal(loadSettings(cwd, { PI_ASD_MAX_CONTINUES: "0", PI_ASD_INJECT: "off" }, home).maxContinues, 0);
  assert.equal(loadSettings(cwd, { PI_ASD_INJECT: "off" }, home).inject, false);
});
test("a claim is renewed for as long as it was taken", () => {
  assert.deepEqual(renewal("t-1", 2 * 3600_000), ["renew", "t-1", "--ttl=7200s"]);
  assert.deepEqual(renewal("t-1", 1000), ["renew", "t-1", "--ttl=60s"]);
});
test("versions compare as numbers", () => {
  assert.ok(atLeast("0.10.0", "0.2.0") && atLeast("0.2.0", "0.2.0") && atLeast("1.0.0-rc.1", "0.2.0"));
  assert.ok(!atLeast("0.1.9", "0.2.0") && !atLeast("nonsense", "0.2.0"));
});
test("checks: what the agent can fix, and what only a person can", () => {
  const r = readChecks({
    checks: [
      { id: "k-1", kind: "command", required: true, state: "failed", spec: { argv: ["make", "test"] }, run: { outcome: "failed", exit_code: 2, output: "boom\n" } },
      { id: "k-2", kind: "manual", required: true, state: "not_run", spec: { manual: "ok?" } },
      { id: "k-3", kind: "command", required: false, state: "failed", spec: { argv: ["lint"] } },
      { id: "k-4", kind: "knowledge", required: true, state: "failed", spec: { knowledge: "docs" }, run: { outcome: "failed", exit_code: null, output: "a.md: broken link" } },
    ],
  });
  assert.equal(r.passed, false);
  assert.match(r.failure, /`make test` did not pass \(exit 2\)\.\nboom[\s\S]*knowledge in docs[\s\S]*broken link/);
  assert.doesNotMatch(r.failure, /lint/);
  assert.deepEqual(r.needsPerson, ["k-2"]);
});
test("any change to the repository is seen, except asd's own", async () => {
  const cwd = mkdtempSync(join(tmpdir(), "pi-asd-"));
  const exec: Exec = async (c, a, o) => ({ stdout: execFileSync(c, a, { cwd: o?.cwd, encoding: "utf8" }), stderr: "", code: 0 });
  const git = (...a: string[]) => execFileSync("git", ["-c", "user.name=t", "-c", "user.email=t@example.com", ...a], { cwd });
  git("init", "-q");
  writeFileSync(join(cwd, "a.txt"), "1");
  git("add", ".");
  git("commit", "-qm", "x");
  const trees = new Set<string>();
  const look = async () => {
    const r = await lookAtTree(exec, cwd);
    trees.add(r.tree);
    return r.clean;
  };
  assert.equal(await look(), true);
  mkdirSync(join(cwd, ".asd"));
  writeFileSync(join(cwd, ".asd/work.db"), "x");
  assert.equal(await look(), true);
  assert.equal(trees.size, 1);
  writeFileSync(join(cwd, "a.txt"), "2");
  assert.equal(await look(), false);
  writeFileSync(join(cwd, "a.txt"), "3");
  await look();
  writeFileSync(join(cwd, "new.txt"), "1");
  await look();
  writeFileSync(join(cwd, "new.txt"), "22");
  await look();
  assert.equal(trees.size, 5);
});

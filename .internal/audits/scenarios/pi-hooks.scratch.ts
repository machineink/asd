// Audit scratch: drive the extension's hooks with a stand-in pi API and a real asd. Not part of the suite.
import assert from "node:assert/strict";
import { execFileSync, spawnSync } from "node:child_process";
import { mkdtempSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { test } from "node:test";
import { createExtension, DEFAULTS } from "../src/index.ts";

const BIN = resolve(process.env.ASD_BIN!);
const env = { ...process.env, GIT_AUTHOR_NAME: "t", GIT_AUTHOR_EMAIL: "t@e", GIT_COMMITTER_NAME: "t", GIT_COMMITTER_EMAIL: "t@e" };
delete process.env.ASD_ACTOR;
const PERSON = `
import os, pty, sys
pid, fd = pty.fork()
if pid == 0: os.execv(sys.argv[1], sys.argv[1:-1])
seen = b""
while True:
    try: got = os.read(fd, 4096)
    except OSError: break
    if not got: break
    seen += got
    if b"to confirm: " in seen: os.write(fd, sys.argv[-1].encode() + b"\\n"); seen = b""
sys.exit(os.waitstatus_to_exitcode(os.waitpid(pid, 0)[1]))
`;
function project(approve = true, tasks = 1) {
  const cwd = mkdtempSync("/tmp/audit/pi/p-");
  const run = (c: string, ...a: string[]) => execFileSync(c, a, { cwd, env, encoding: "utf8" });
  const asd = (...a: string[]) => JSON.parse(run(BIN, "--actor", "process:test", "--json", ...a));
  run("git", "init", "-q"); asd("init");
  const plan = { asd: 1, plan: "p", missions: [{ key: "m", title: "M", goals: [{ key: "g", title: "G", checks: ["test -f done.txt"], tasks: Array.from({ length: tasks }, (_, n) => ({ key: `t${n}`, title: `T${n}` })) }] }] };
  writeFileSync(join(cwd, "plan.json"), JSON.stringify(plan)); run("git", "add", "-A"); run("git", "commit", "-qm", "s");
  const ids = asd("plan", "apply", "plan.json").items.map((i: any) => i.id);
  if (approve) spawnSync("python3", ["-c", PERSON, BIN, "approve", ids[0], ids[0]], { cwd, env });
  return { cwd, asd, run, mission: ids[0], goal: ids[1], tasks: ids.slice(2) };
}
function fakePi(cwd: string, o: { exec?: any; tools?: string[] } = {}) {
  const on: Record<string, any> = {}; const cmds: Record<string, any> = {}; const mcp: any[] = []; const seen: string[] = [];
  const pi: any = {
    on: (e: string, f: any) => (on[e] = f), registerCommand: (n: string, c: any) => (cmds[n] = c), registerMcpServer: (n: string, c: any) => mcp.push([n, c]),
    getAllTools: () => (o.tools ?? []).map((name) => ({ name })),
    exec: o.exec ?? (async (c: string, a: string[], opt: any) => { const r = spawnSync(c, a, { cwd: opt?.cwd ?? cwd, env, encoding: "utf8", timeout: opt?.timeout }); return { stdout: r.stdout, stderr: r.stderr, code: r.status }; }),
  };
  const ctx: any = { cwd, hasUI: true, signal: undefined, sessionManager: { getSessionId: () => "abcdef12-3456" }, ui: { notify: (t: string) => seen.push(`notify: ${t}`), setStatus: (_i: string, t?: string) => seen.push(`status: ${t}`) } };
  createExtension({ settings: () => ({ ...DEFAULTS, bin: BIN }) })(pi);
  return { on, cmds, mcp, seen, ctx };
}

test("P01/P02: start registers asd mcp; an old asd is reported once", async () => {
  const p = project(); const f = fakePi(p.cwd);
  await f.on.session_start({}, f.ctx);
  assert.equal(f.mcp[0][0], "asd"); assert.deepEqual(f.mcp[0][1].args.slice(0, 3), ["--actor", "agent:pi-abcdef12", "mcp"]);
  assert.equal(process.env.ASD_ACTOR, "agent:pi-abcdef12");
  await f.on.session_shutdown({ reason: "quit" }, f.ctx); assert.equal(process.env.ASD_ACTOR, undefined);
  const old = fakePi(p.cwd, { exec: async (c: string, a: string[]) => a.includes("version") ? { stdout: '{"name":"asd","version":"0.0.9"}', stderr: "", code: 0 } : { stdout: "{}", stderr: "", code: 0 } });
  await old.on.session_start({}, old.ctx); await old.on.session_start({}, old.ctx);
  console.log("P02 old:", JSON.stringify(old.seen));
});
test("P04: renews at half the claim's life; P05: compact adds prime again", async () => {
  const p = project(); const f = fakePi(p.cwd);
  await f.on.session_start({}, f.ctx);
  const actor = "agent:pi-abcdef12";
  JSON.parse(execFileSync(BIN, ["--actor", actor, "--json", "claim", p.tasks[0], "--ttl", "70s"], { cwd: p.cwd, env, encoding: "utf8" }));
  const before = p.asd("status").claims[0].expires_at;
  await f.on.turn_end({ message: { usage: { input: 5, output: 3 }, model: "m" } }, f.ctx);
  const mid = p.asd("status").claims[0].expires_at; console.log("P04 after first turn_end:", before, "->", mid);
  await new Promise((r) => setTimeout(r, 36_000));
  await f.on.turn_end({ message: { usage: { input: 5, output: 3 }, model: "m" } }, f.ctx);
  const after = p.asd("status").claims[0].expires_at; console.log("P04 after half-life turn_end:", after);
  assert.ok(Date.parse(after) > Date.parse(before), "renewed");
  const a = await f.on.before_agent_start({ messageType: "user", prompt: "go" }, f.ctx);
  const b = await f.on.before_agent_start({ messageType: "user", prompt: "go" }, f.ctx);
  f.on.session_compact({}, f.ctx);
  const c = await f.on.before_agent_start({ messageType: "user", prompt: "go" }, f.ctx);
  console.log("P03/P05 prime added:", !!a, "again unchanged:", !!b, "after compact:", !!c);
  assert.ok(a && !b && c);
  console.log("P11 footer:", f.seen.filter((s) => s.startsWith("status")).slice(-2));
});
test("P08/P09: /asd and /goal", async () => {
  const p = project(); const f = fakePi(p.cwd);
  await f.cmds.asd.handler("", f.ctx);
  await f.on.session_start({}, f.ctx);
  await f.cmds.asd.handler("", f.ctx);
  await f.cmds.goal.handler("", f.ctx); await f.cmds.goal.handler(p.tasks[0], f.ctx); await f.cmds.goal.handler("g-zzzzz", f.ctx); await f.cmds.goal.handler(p.goal, f.ctx); await f.cmds.goal.handler("", f.ctx);
  console.log("P08/P09:", JSON.stringify(f.seen.filter((s) => s.startsWith("notify")).map((s) => s.slice(0, 110))));
});
test("P06: an unapproved check tells the person and does not loop", async () => {
  const p = project(false); const f = fakePi(p.cwd);
  // Work is not ready before approval, so hold nothing and choose the goal.
  await f.on.session_start({}, f.ctx); await f.cmds.goal.handler(p.goal, f.ctx);
  await f.on.before_agent_start({ messageType: "user", prompt: "go" }, f.ctx);
  writeFileSync(join(p.cwd, "done.txt"), "x");
  const r = await f.on.agent_before_settle({ outcome: "completed", entries: [] }, f.ctx);
  console.log("P06 unapproved:", JSON.stringify(r), JSON.stringify(f.seen.filter((s) => s.startsWith("notify"))));
});
test("F4: two claims held by one session", async () => {
  const p = project(true, 2); const f = fakePi(p.cwd);
  await f.on.session_start({}, f.ctx);
  const actor = "agent:pi-abcdef12";
  for (const t of p.tasks) execFileSync(BIN, ["--actor", actor, "claim", t, "--ttl", "60s"], { cwd: p.cwd, env });
  await new Promise((r) => setTimeout(r, 31_000));
  await f.on.turn_end({ message: {} }, f.ctx);
  const claims = p.asd("status").claims.map((c: any) => [c.item, c.expires_at]);
  console.log("F4 after turn_end past half-life:", JSON.stringify(claims));
});

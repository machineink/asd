// A real pi session, a real asd and a real repository. Only the model is scripted.
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { existsSync, mkdtempSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { test } from "node:test";
import { fauxAssistantMessage, fauxProvider, fauxText, fauxToolCall } from "@earendil-works/pi-ai/providers/faux";
import { createAgentSession, createMcpExtension, DefaultResourceLoader, ModelRuntime, SessionManager } from "@earendil-works/pi-coding-agent";
import { createExtension, DEFAULTS, type Settings } from "../src/index.ts";

process.env.PI_OFFLINE = "1";
delete process.env.ASD_ACTOR;
const BIN = resolve(process.env.ASD_BIN ?? "../../target/debug/asd");
const env = { ...process.env, GIT_AUTHOR_NAME: "t", GIT_AUTHOR_EMAIL: "t@example.com", GIT_COMMITTER_NAME: "t", GIT_COMMITTER_EMAIL: "t@example.com" };
Object.assign(process.env, env);

/** A person approves at a terminal, which only a pseudo-terminal can stand in for. */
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

function project(tasks = ["Make done.txt"]) {
  const cwd = mkdtempSync(join(tmpdir(), "pi-asd-loop-"));
  const run = (c: string, ...a: string[]) => execFileSync(c, a, { cwd, env, encoding: "utf8" });
  const asd = (...a: string[]) => JSON.parse(run(BIN, "--actor", "process:test", "--json", ...a));
  run("git", "init", "-q", "-b", "main");
  asd("init");
  asd("knowledge", "init");
  const plan = {
    asd: 1,
    plan: "p",
    missions: [{ key: "m", title: "M", goals: [{ key: "g", title: "done.txt exists", checks: ["test -f done.txt"], tasks: tasks.map((title, n) => ({ key: `t${n}`, title, priority: n })) }] }],
  };
  writeFileSync(join(cwd, "plan.json"), JSON.stringify(plan));
  run("git", "add", "-A");
  run("git", "commit", "-qm", "start");
  const ids = asd("plan", "apply", "plan.json").items.map((i: any) => i.id) as string[];
  run("python3", "-c", PERSON, BIN, "approve", ids[0]!, ids[0]!);
  const [mission, goal, ...rest] = ids as [string, string, ...string[]];
  return { cwd, run, asd, mission, goal, tasks: rest };
}

const says = (t: string) => fauxAssistantMessage([fauxText(t)]);
const calls = (name: string, args: object) => fauxAssistantMessage([fauxToolCall(name, args as any)], { stopReason: "toolUse" });
const tool = (name: string, args: object = {}) => calls(`mcp__asd__asd_${name}`, args);
const shell = (command: string) => calls("bash", { command });

/** Run one prompt against scripted answers. Returns what the model was shown. */
async function pi(cwd: string, script: any[], o: { settings?: Partial<Settings>; prompts?: string[]; more?: (pi: any) => void; during?: (s: any) => void; ui?: object } = {}) {
  const agentDir = mkdtempSync(join(tmpdir(), "pi-asd-agent-"));
  const faux = fauxProvider({ provider: "faux", models: [{ id: "scripted" }] });
  const shown: any[][] = [];
  faux.setResponses(
    script.map((r) => (ctx: any) => {
      shown.push(ctx.messages);
      return typeof r === "function" ? r(ctx) : r;
    }),
  );
  const settings = () => ({ ...DEFAULTS, bin: BIN, ...o.settings });
  const resourceLoader = new DefaultResourceLoader({
    cwd,
    agentDir,
    extensionFactories: [
      createMcpExtension() as any,
      (pi: any) => {
        pi.registerProvider(faux.provider);
        o.more?.(pi);
        createExtension({ settings })(pi);
      },
    ],
  });
  await resourceLoader.reload();
  const modelRuntime = await ModelRuntime.create({ agentDir } as any);
  modelRuntime.registerNativeProvider(faux.provider as any);
  const { session } = await createAgentSession({ cwd, agentDir, resourceLoader, modelRuntime, model: faux.getModel(), sessionManager: SessionManager.inMemory() } as any);
  const errors: string[] = [];
  await session.bindExtensions({ uiContext: o.ui, onError: (e: any) => errors.push(e.error ?? String(e)) } as any);
  o.during?.(session);
  for (const p of o.prompts ?? ["Do the next task"]) await session.prompt(p);
  const left = faux.getPendingResponseCount();
  await (session as any).extensionRunner?.emit?.({ type: "session_shutdown", reason: "quit" });
  session.dispose();
  assert.deepEqual(errors, []);
  const texts = shown.map((m) => JSON.stringify(m));
  return { texts, last: texts.at(-1) ?? "", left };
}

test("said done, check failed, fixed it, and left a lesson", async () => {
  const p = project();
  const [task] = p.tasks as [string];
  const r = await pi(p.cwd, [
    tool("claim"),
    says("All done."),
    calls("write", { path: "done.txt", content: "x" }),
    says("Now it is."),
    shell("git add -A && git commit -qm done"),
    tool("close", { id: task, learned: "The check looks for done.txt at the top\nA copy in a folder does not count." }),
    shell("git add -A && git commit -qm lesson"),
    tool("check", { goal: p.goal }),
    tool("close", { id: p.goal }),
    says("Finished."),
  ]);
  assert.equal(r.left, 0);
  assert.match(r.texts[0]!, /# Working with asd/);
  assert.match(r.texts[0]!, new RegExp(task));
  assert.match(r.texts[2]!, /not met yet[\s\S]*test -f done\.txt[\s\S]*attempt 1 of 3/);
  assert.match(r.texts[4]!, /uncommitted changes[\s\S]*attempt 2 of 3/);
  assert.equal(p.asd("show", p.goal).state, "closed");
  assert.equal(p.asd("show", task).state, "closed");
  const [lesson] = readdirSync(join(p.cwd, "knowledge/memories")).filter((f) => f.startsWith("lesson-"));
  assert.match(readFileSync(join(p.cwd, "knowledge/memories", lesson!), "utf8"), /by: pi-[0-9a-f]{8}\/agent/);
  assert.equal(p.run("git", "status", "--porcelain"), "");
  // The next session starts with it.
  const next = await pi(p.cwd, [says("Yes.")], { prompts: ["Does the check look for done.txt in a folder?"] });
  assert.match(next.texts[0]!, /The check looks for done\.txt at the top/);
});
test("the footer shows when promised work is due", async () => {
  const p = project();
  writeFileSync(join(p.cwd, "levels.toml"), '[[sla]]\nid = "client"\ncustomer = "c"\nrespond = "1h"\nresolve = "24h"\n');
  p.run("python3", "-c", PERSON, BIN, "levels", "apply", "levels.toml", "apply");
  const bug = p.asd("bug", "new", "It breaks", "--severity", "P1").id;
  const seen: string[] = [];
  const ui = { setStatus: (_id: string, text?: string) => void (text && seen.push(text)), notify: (text: string) => void seen.push(`notified: ${text}`) };
  await pi(p.cwd, [tool("claim", { id: bug }), says("On it.")], { ui, settings: { maxContinues: 0 } });
  assert.ok(seen.some((s) => s.includes(bug) && /due in 2[34]h/.test(s)), JSON.stringify(seen));
});
test("it stops when nothing changes, and says why on the task", async () => {
  const p = project();
  const [task] = p.tasks as [string];
  const r = await pi(p.cwd, [tool("claim"), says("Done."), says("Really done.")]);
  assert.equal(r.left, 0);
  const i = p.asd("show", task);
  assert.equal(i.state, "waiting");
  assert.match(JSON.stringify(i.history), /changed nothing/);
});
test("it gives up after the last attempt", async () => {
  const p = project();
  const [task] = p.tasks as [string];
  const tries = [1, 2].flatMap((n) => [calls("write", { path: `try${n}.txt`, content: "x" }), says("Done.")]);
  const r = await pi(p.cwd, [tool("claim"), says("Done."), ...tries], { settings: { maxContinues: 2 } });
  assert.equal(r.left, 0);
  assert.match(JSON.stringify(p.asd("show", task).history), /after 2 more attempts/);
});
test("with other tasks left, it only asks to close its own", async () => {
  const p = project(["First", "Second"]);
  const [first] = p.tasks as [string, string];
  const r = await pi(p.cwd, [tool("claim"), says("Done."), tool("close", { id: first }), says("Closed.")]);
  assert.equal(r.left, 0);
  assert.match(r.texts[2]!, new RegExp(`still hold ${first}`));
  assert.doesNotMatch(r.texts[2]!, /not met yet/);
  assert.equal(p.asd("check", "list", p.goal).checks[0].state, "not_run");
});
test("a question is just answered", async () => {
  const p = project();
  const r = await pi(p.cwd, [tool("claim"), says("Done."), tool("release", { id: p.tasks[0] }), says("Gave it back."), says("It is Tuesday.")], {
    prompts: ["Do the next task", "What day is it?"],
  });
  assert.equal(r.left, 0);
  // The same rules and work are not added a second time unless something changed.
  assert.equal(p.asd("status").claims.length, 0);
});
test("work that was not started is given back, and used tokens are recorded either way", async () => {
  const p = project();
  await pi(p.cwd, [tool("claim"), says("I will do it later.")], { settings: { maxContinues: 0 } });
  assert.equal(p.asd("show", p.tasks[0]!).state, "open");
  await pi(p.cwd, [tool("claim"), shell("echo x > half.txt"), says("Half done.")], { settings: { maxContinues: 0 } });
  const i = p.asd("show", p.tasks[0]!);
  assert.equal(i.state, "in_progress");
  const used = i.history.filter((e: any) => e.type === "usage").map((e: any) => e.data);
  assert.equal(used.length, 2, JSON.stringify(i.history));
  assert.ok(used.every((u: any) => u.model === "scripted" && u.input + u.cache_read + u.cache_write > 0 && u.output > 0));
  assert.equal(i.usage.tokens, used.flatMap((u: any) => [u.input, u.output, u.cache_read, u.cache_write]).reduce((a: number, b: number) => a + b, 0));
});
test("a closed task keeps the tokens of the turn that closed it", async () => {
  const p = project(["First", "Second"]);
  const [first, second] = p.tasks as [string, string];
  await pi(p.cwd, [tool("claim"), tool("close", { id: first }), tool("claim"), says("Later.")], { settings: { maxContinues: 0 } });
  const of = (id: string) => p.asd("show", id).history.filter((e: any) => e.type === "usage").length;
  assert.equal(of(first), 1);
  assert.equal(of(second), 1);
  assert.ok(p.asd("show", p.goal).usage.tokens > 0);
});
test("escape always stops it", async () => {
  const p = project();
  let session: any;
  const r = await pi(
    p.cwd,
    [
      tool("claim"),
      () => {
        session.abort();
        return says("Done.");
      },
      says("must not run"),
    ],
    { during: (s) => (session = s) },
  );
  assert.equal(r.left, 1);
  assert.equal(p.asd("show", p.tasks[0]!).history.some((e: any) => e.type === "wait"), false);
});
test("pi works normally without asd, and without a project", async () => {
  const p = project();
  const seen: string[] = [];
  const error = console.error;
  console.error = (m: string) => void seen.push(String(m));
  try {
    assert.equal((await pi(p.cwd, [says("Hi.")], { settings: { bin: "/no/such/asd" } })).left, 0);
    assert.equal(seen.filter((m) => m.startsWith("asd:")).length, 1, seen.join("\n"));
    seen.length = 0;
    const empty = mkdtempSync(join(tmpdir(), "pi-asd-empty-"));
    const r = await pi(empty, [says("Hi.")]);
    assert.doesNotMatch(r.texts[0]!, /Working with asd/);
    assert.equal(seen.filter((m) => m.startsWith("asd:")).length, 0, seen.join("\n"));
    assert.ok(!existsSync(join(empty, ".asd")));
  } finally {
    console.error = error;
  }
});
test("with akb's own extension, knowledge is not added twice", async () => {
  const p = project();
  p.asd("learn", p.goal, "The moon is made of basalt");
  const about = { prompts: ["Is the moon made of basalt?"] };
  assert.match((await pi(p.cwd, [says("Yes.")], about)).texts[0]!, /already known/);
  const more = (pi: any) =>
    pi.registerTool({ name: "akb_knowledge_search", label: "x", description: "x", parameters: { type: "object", properties: {} }, execute: async () => ({ content: [], details: {} }) });
  assert.doesNotMatch((await pi(p.cwd, [says("Yes.")], { ...about, more })).texts[0]!, /already known/);
});

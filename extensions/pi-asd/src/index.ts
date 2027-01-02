// pi-asd: asd for pi.
//
// - Registers asd's MCP server, so the model has its tools directly.
// - Before each prompt, adds the rules, the work this session holds, and what is already known.
// - Renews the session's claim while it works.
// - When the agent stops too early, sends it back with what is missing, a few times at most.
// - Leaves work as it should be when pi exits.
//
// Anything that goes wrong here is shown once and never stops pi.

import type { ExtensionAPI, ExtensionContext } from "@earendil-works/pi-coding-agent";
import { Asd, AsdError, atLeast, type Exec, lookAtTree, readChecks } from "./asd.ts";
import { loadSettings, type Settings } from "./config.ts";
import { lasts } from "./due.ts";
import { decide, type Loop, type Seen } from "./settle.ts";

export { DEFAULTS, loadSettings, type Settings } from "./config.ts";
export { decide, type Loop, type Next, type Seen } from "./settle.ts";
export { atLeast, lookAtTree, readChecks } from "./asd.ts";

/** The oldest asd this works with. */
const NEEDS = "0.1.0";
/** How often used tokens are recorded. Each turn would fill the log. */
const USAGE_MS = 60_000;
/** Longest a goal's checks may take before pi stops waiting. asd has its own limit for each. */
const CHECKS_MS = 60 * 60_000;

/** Renew a claim for as long as it was taken: the project's default could cut a longer one short. */
export function renewal(item: string, ttlMs: number): string[] {
  return ["renew", item, `--ttl=${Math.max(60, Math.round(ttlMs / 1000))}s`];
}

/** Work this session holds, as last seen. */
interface Held {
  item: string;
  goal?: string;
  expires: number;
  /** When an SLA says it must be done. */
  due?: number;
  ttl: number;
  /** The repository when it was claimed. */
  tree: string;
}
interface Session {
  asd: Asd;
  settings: Settings;
  /** Chosen with /goal, or the goal of the last claimed work. */
  goal?: string;
  held?: Held;
  lastPrime?: string;
  loop: Loop;
  loopGoal?: string;
  /** The project when the prompt arrived. If nothing moved, the prompt was not about work. */
  before?: string;
  /** Tokens not recorded yet, by item and model. */
  used: Map<string, Used>;
  recorded: number;
}
interface Used {
  item: string;
  model: string;
  input: number;
  output: number;
  cacheRead: number;
  cacheWrite: number;
  cost: number;
}

export interface Deps {
  exec?: Exec;
  settings?: (cwd: string) => Settings;
}

export function createExtension(deps: Deps = {}) {
  return function (pi: ExtensionAPI) {
    const exec: Exec =
      deps.exec ??
      (async (command, args, options) => {
        const r = await pi.exec(command, args, options);
        return { stdout: r.stdout, stderr: r.stderr, code: r.code };
      });
    let s: Session | undefined;
    let warned = false;
    let ownEnv = false;

    const warn = (ctx: ExtensionContext, message: string) => {
      if (warned) return;
      warned = true;
      if (ctx.hasUI) ctx.ui.notify(`asd: ${message}`, "warning");
      else console.error(`asd: ${message}`);
    };
    /** Run part of the extension. A failure is shown, and pi goes on without it. */
    const guard = async <T>(ctx: ExtensionContext, f: () => Promise<T>): Promise<T | undefined> => {
      try {
        return await f();
      } catch (e) {
        if (!ctx.signal?.aborted) warn(ctx, (e as Error).message);
        return undefined;
      }
    };

    /** See what this session holds now. The model may have claimed or closed something. */
    const refresh = async (x: Session) => {
      const v = await x.asd.json(["status"]);
      const c = (v.claims ?? []).find((c: any) => c.actor === x.asd.actor);
      if (!c) {
        x.held = undefined;
        return;
      }
      const expires = Date.parse(c.expires_at);
      const due = c.due ? Date.parse(c.due) : undefined;
      if (x.held?.item === c.item) {
        x.held!.expires = expires;
        x.held!.due = due;
        return;
      }
      const i = await x.asd.json(["show", c.item]);
      const { tree } = await lookAtTree(exec, pwd);
      const parent = typeof i.parent === "string" && i.parent.startsWith("g-") ? i.parent : undefined;
      x.held = { item: c.item, goal: parent, expires, due, ttl: Math.max(expires - Date.now(), 60_000), tree };
      if (parent) x.goal = parent;
    };
    let pwd = process.cwd();

    /** Count what a turn used for the item it worked on. */
    const count = (x: Session, item: string | undefined, message: any) => {
      const u = message?.usage;
      if (!item || !u) return;
      // asd takes plain names only, and a provider can call a model anything.
      const model = String(message.model ?? "unknown").replace(/[^A-Za-z0-9._:/@-]/g, "-").slice(0, 64) || "unknown";
      const key = `${item} ${model}`;
      const t = x.used.get(key) ?? { item, model, input: 0, output: 0, cacheRead: 0, cacheWrite: 0, cost: 0 };
      for (const k of ["input", "output", "cacheRead", "cacheWrite"] as const) t[k] += Math.max(0, Math.round(u[k] ?? 0));
      t.cost += Math.max(0, u.cost?.total ?? 0);
      x.used.set(key, t);
    };
    const record = async (x: Session) => {
      const all = [...x.used.values()];
      // Cleared first: recording twice would be worse than losing a minute.
      x.used.clear();
      x.recorded = Date.now();
      for (const t of all) {
        if (t.input + t.output + t.cacheRead + t.cacheWrite === 0) continue;
        const args = ["usage", t.item, `--model=${t.model}`, `--input=${t.input}`, `--output=${t.output}`, `--cache-read=${t.cacheRead}`, `--cache-write=${t.cacheWrite}`];
        if (t.cost > 0) args.push(`--cost=${t.cost.toFixed(6)}`);
        await x.asd.json(args);
      }
    };

    const footer = (x: Session, ctx: ExtensionContext, checks?: string) => {
      if (!ctx.hasUI) return;
      const left = x.held ? `${x.held.item} · ${Math.max(0, Math.round((x.held.expires - Date.now()) / 60_000))}m` : undefined;
      const due = x.held?.due === undefined ? undefined : lasts(x.held.due - Date.now());
      const parts = [x.goal && (x.held || checks) ? x.goal : undefined, checks, left, due].filter(Boolean);
      ctx.ui.setStatus("asd", parts.length ? `asd ${parts.join(" · ")}` : undefined);
    };

    /** Something that changes whenever this session gets anywhere. */
    const progress = async (x: Session) => {
      const { tree } = await lookAtTree(exec, pwd);
      return `${tree} ${x.held?.item ?? "-"} ${x.goal ?? "-"}`;
    };

    pi.on("session_start", async (_event, ctx) => {
      s = undefined;
      warned = false;
      pwd = ctx.cwd;
      const settings = (deps.settings ?? loadSettings)(pwd);
      // A name the person chose wins. Otherwise it comes from the session, so that resuming one
      // finds its claim and two at once never share one.
      const given = process.env.ASD_ACTOR ?? "";
      const actor = !ownEnv && /^(agent|process):\S/.test(given) ? given : `agent:pi-${ctx.sessionManager.getSessionId().replaceAll("-", "").slice(0, 8)}`;
      const asd = new Asd(exec, settings.bin, actor, pwd);
      await guard(ctx, async () => {
        const v = await asd.json(["version"]).catch((e: Error) => {
          throw new Error(`${e.message}. Install asd, or remove this extension: https://github.com/machineink/asd#install`);
        });
        if (!atLeast(String(v.version), NEEDS)) throw new Error(`this extension needs asd ${NEEDS} or later, and found ${v.version}`);
        const x: Session = { asd, settings, loop: { tries: 0 }, used: new Map(), recorded: Date.now() };
        try {
          await refresh(x);
        } catch (e) {
          // Not an asd project: nothing to do, and nothing to say.
          if (e instanceof AsdError && e.reason === "noProject") return;
          throw e;
        }
        // The same name for asd in the model's shell.
        if (!given || ownEnv) {
          process.env.ASD_ACTOR = actor;
          ownEnv = true;
        }
        pi.registerMcpServer("asd", {
          command: settings.bin,
          args: ["--actor", actor, "mcp", "--project", pwd],
          description: "Plan, claim, verify and close this project's work",
          // The default would hide the tools behind scripts.
          exposure: "direct",
          timeout: 900,
        });
        s = x;
        footer(x, ctx);
      });
    });

    pi.on("before_agent_start", async (event, ctx) => {
      const x = s;
      if (!x || event.messageType !== "user") return;
      return guard(ctx, async () => {
        await refresh(x);
        x.loop = { tries: 0 };
        x.before = await progress(x);
        if (!x.settings.inject) return;
        const args = ["prime", `--budget=${x.settings.budget}`, `--about=${event.prompt.slice(0, 2000)}`];
        if (!x.held && x.goal) args.push(`--goal=${x.goal}`);
        // That extension searches the same bundle, so adding it here would show it twice.
        if (pi.getAllTools().some((t) => t.name === "akb_knowledge_search")) args.push("--no-knowledge");
        const content = await x.asd.text(args);
        if (content === x.lastPrime) return;
        x.lastPrime = content;
        return { message: { customType: "asd-prime", content, display: false } };
      });
    });

    pi.on("turn_end", async (event, ctx) => {
      const x = s;
      if (!x) return;
      await guard(ctx, async () => {
        const before = x.held?.item;
        await refresh(x);
        // The turn that closes a task belongs to that task, and so does the one that claims it.
        count(x, before ?? x.held?.item, event.message);
        if (Date.now() - x.recorded >= USAGE_MS || (before && before !== x.held?.item)) await record(x);
        const h = x.held;
        if (h && h.expires - Date.now() < h.ttl / 2) {
          const v = await x.asd.json(renewal(h.item, h.ttl));
          h.expires = Date.parse(v.expires_at);
        }
        footer(x, ctx);
      });
    });

    // What was added before is gone from the context.
    pi.on("session_compact", () => {
      if (s) s.lastPrime = undefined;
    });

    pi.on("agent_before_settle", async (event, ctx) => {
      const x = s;
      if (!x || x.settings.maxContinues === 0 || event.outcome !== "completed" || event.continue) return;
      return guard(ctx, async () => {
        await refresh(x);
        const goal = x.held ? x.held.goal : x.goal;
        // A question, or work that has nothing to do with asd.
        if ((await progress(x)) === x.before && x.loop.tries === 0) return;
        if (!goal && !x.held) return;
        if (x.loopGoal !== (goal ?? x.held?.item)) {
          x.loop = { tries: 0 };
          x.loopGoal = goal ?? x.held?.item;
        }
        const now = await look(x, goal, ctx);
        if (!now || ctx.signal?.aborted) return;
        const next = decide(x.loop, now, x.settings.maxContinues);
        x.loop = { tries: x.loop.tries + 1, last: now };
        if (next.do === "continue") {
          const content = `${next.say}\n\n(asd, attempt ${x.loop.tries} of ${x.settings.maxContinues})`;
          return { entries: [...event.entries, { type: "custom_message" as const, customType: "asd-continue", content, display: true }], continue: true };
        }
        if (next.do === "wait") {
          await x.asd.json(["wait", now.held!, `--reason=${next.reason.slice(0, 4000)}`]);
          x.held = undefined;
          footer(x, ctx);
          if (ctx.hasUI) ctx.ui.notify(`asd: ${now.held} is waiting. ${next.reason.split("\n")[0]}`, "warning");
        } else if (next.tell && ctx.hasUI) ctx.ui.notify(`asd: ${next.tell.split("\n")[0]}`, "info");
        return undefined;
      });
    });

    /** Look at the goal, and run its checks if they could pass by now. */
    const look = async (x: Session, goal: string | undefined, ctx: ExtensionContext): Promise<Seen | undefined> => {
      const at = await lookAtTree(exec, pwd);
      const held = x.held?.item;
      // A bug that sits directly under a mission has no goal to check.
      if (!goal) return { goal: held!, held, others: 1, closed: false, ...at };
      const g = await x.asd.json(["show", goal]);
      const done = (state: string) => state === "closed" || state === "cancelled";
      const others = (g.children ?? []).filter((c: any) => !done(c.state) && c.id !== held).length;
      const seen: Seen = { goal, held, others, closed: done(g.state), ...at };
      if (others > 0 || seen.closed || !(g.checks ?? []).length) {
        // Without checks there is nothing to prove, so only the held work matters.
        if (!(g.checks ?? []).length) seen.others = Math.max(1, others);
        return seen;
      }
      if (ctx.hasUI) footer(x, ctx, "checking");
      try {
        const v = await x.asd.json(["check", "run", goal], { timeout: CHECKS_MS, signal: ctx.signal });
        seen.checks = readChecks(v);
        const need = (v.checks ?? []).filter((c: any) => c.required);
        footer(x, ctx, `${need.filter((c: any) => c.state === "passed" || c.state === "preliminary").length}/${need.length} checks`);
      } catch (e) {
        // Only a person can fix this, so the agent is not sent back.
        if (e instanceof AsdError && e.reason === "checkNotApproved") {
          if (ctx.hasUI) ctx.ui.notify(`asd: a person must run asd approve ${goal} before its checks can run here`, "warning");
          return undefined;
        }
        throw e;
      }
      return seen;
    };

    pi.on("session_shutdown", async (event, ctx) => {
      const x = s;
      s = undefined;
      if (ownEnv) {
        delete process.env.ASD_ACTOR;
        ownEnv = false;
      }
      if (!x || event.reason === "reload") return;
      await guard(ctx, async () => {
        await refresh(x);
        await record(x);
        const h = x.held;
        // Nothing was done, so somebody else can have it now instead of when the claim runs out.
        if (h && (await lookAtTree(exec, pwd)).tree === h.tree) {
          const i = await x.asd.json(["show", h.item]);
          const claimed = (i.history ?? []).findIndex((e: any) => e.type === "claim");
          const since = (i.history ?? []).slice(0, Math.max(0, claimed));
          if (!since.some((e: any) => e.type === "note")) {
            await x.asd.json(["release", h.item]);
          }
        }
      });
    });

    pi.registerCommand("asd", {
      description: "Show this project's work: progress, claims and what needs a person",
      handler: async (_args, ctx) => {
        if (!s) return ctx.ui.notify("asd is not active here. Is this an asd project?", "info");
        const text = await s.asd.text(["status"]).catch((e: Error) => e.message);
        ctx.ui.notify(text.trim(), "info");
      },
    });
    pi.registerCommand("goal", {
      description: "Work on a goal, such as /goal g-7k2qd. Without an ID, shows the current one",
      handler: async (args, ctx) => {
        const x = s;
        if (!x) return ctx.ui.notify("asd is not active here. Is this an asd project?", "info");
        const id = args.trim();
        if (!id) return ctx.ui.notify(x.goal ? `Working on ${x.goal}` : "No goal chosen. /asd shows what there is.", "info");
        try {
          const g = await x.asd.json(["show", id]);
          if (g.kind !== "goal") return ctx.ui.notify(`${id} is a ${g.kind}, not a goal`, "warning");
          x.goal = id;
          x.lastPrime = undefined;
          ctx.ui.notify(`Working on ${id}: ${g.title}`, "info");
        } catch (e) {
          ctx.ui.notify(`asd: ${(e as Error).message}`, "warning");
        }
      },
    });
  };
}

export default createExtension();

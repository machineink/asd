import type { Happened, Kind, State } from "./api.ts";

/** A length of time as its two largest units, such as `2d 4h`. */
export function lasting(ms: number): string {
  let left = Math.round(Math.abs(ms) / 60_000);
  if (left === 0) return "under a minute";
  const out: string[] = [];
  for (const [n, u] of [[1440, "d"], [60, "h"], [1, "m"]] as const) {
    const k = Math.floor(left / n);
    left %= n;
    if (k > 0) out.push(`${k}${u}`);
    else if (out.length > 0) break;
    if (out.length === 2) break;
  }
  return out.join(" ");
}
export function due(at: string, now: number): string {
  const ms = Date.parse(at) - now;
  return ms < 0 ? `late by ${lasting(ms)}` : `due in ${lasting(ms)}`;
}
export function ago(at: string, now: number): string {
  const ms = now - Date.parse(at);
  return ms < 60_000 ? "just now" : `${lasting(ms)} ago`;
}
export function many(n: number, one: string, more = `${one}s`): string {
  return `${n.toLocaleString("en")} ${n === 1 ? one : more}`;
}
export const STATES: Record<State, string> = {
  draft: "draft",
  open: "open",
  in_progress: "in progress",
  waiting: "waiting",
  closed: "closed",
  cancelled: "cancelled",
};
/** Campaigns and missions have a page of their own. */
export function path(i: { id: string; kind?: Kind }): string {
  const plan = i.kind === "mission" || i.kind === "campaign";
  return `/${plan ? "missions" : "items"}/${encodeURIComponent(i.id)}`;
}
export function cost(u: { tokens: number; cost_usd: number | null }): string {
  const t = `${u.tokens.toLocaleString("en")} tokens`;
  return u.cost_usd === null ? t : `${t}, $${u.cost_usd.toFixed(2)}`;
}

const DID: Record<string, string> = {
  created: "wrote it",
  imported: "imported it",
  approve: "approved it",
  claim: "claimed it",
  release: "gave it back",
  wait: "set it to waiting",
  resume: "resumed it",
  close: "closed it",
  cancel: "cancelled it",
  reopen: "reopened it",
  edit: "changed it",
  note: "noted",
  "check-added": "added a check",
  "check-removed": "removed a check",
  "check-run": "ran a check",
  usage: "used tokens",
};
/** What someone did, and the words they gave with it. Both come from the log, as plain text. */
export function happened(e: Happened): { did: string; said?: string } {
  const d = e.data;
  const inner = (d.data ?? {}) as Record<string, unknown>;
  const input = (inner.input ?? inner) as Record<string, unknown>;
  const text = (v: unknown) => (typeof v === "string" && v !== "" ? v : undefined);
  const did = DID[e.type] ?? e.type;
  switch (e.type) {
    case "check-run":
      return { did: `${did}, which ${d.outcome === "passed" ? "passed" : "did not pass"}` };
    case "usage":
      return { did: `used ${cost({ tokens: total(d), cost_usd: typeof d.cost_usd === "number" ? d.cost_usd : null })}`, said: text(d.model) };
    case "edit": {
      const set = Object.entries(d).filter(([, v]) => v !== null && v !== undefined);
      const short = set.filter(([k]) => k !== "body").map(([k, v]) => `${k}: ${String(v)}`);
      return { did: `changed ${set.map(([k]) => k).join(", ") || "it"}`, said: short.join("\n") || undefined };
    }
    default:
      return { did, said: text(d.text) ?? text(input.reason) ?? text(input.evidence) ?? text(d.reason) };
  }
}
function total(d: Record<string, unknown>): number {
  return ["input", "output", "cache_read", "cache_write"].reduce((n, k) => n + (typeof d[k] === "number" ? (d[k] as number) : 0), 0);
}

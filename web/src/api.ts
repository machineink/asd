import { useEffect, useState } from "react";

export type State = "draft" | "open" | "in_progress" | "waiting" | "closed" | "cancelled";
export type Kind = "campaign" | "mission" | "goal" | "task" | "bug";
export interface Brief {
  id: string;
  kind: Kind;
  title: string;
  state: State;
  priority: number;
  severity: string | null;
  owner: string | null;
}
export interface Claim {
  actor: string;
  expires_at: string;
  due?: string;
  level?: string;
}
export interface Check {
  id: string;
  kind: string;
  what: string;
  required: boolean;
  state: "passed" | "failed" | "stale" | "preliminary" | "not_run";
  approved_here: boolean;
}
export interface Work extends Brief {
  blocked_by: string[];
  claim: Claim | null;
}
export interface Plan {
  id: string;
  kind: Kind;
  title: string;
  state: State;
  goals_met: number;
  goals: number;
  open_bugs: number;
}
export type Clock = { state: "running" | "missed"; due: string } | { state: "paused"; left_ms: number } | { state: "met" };
export interface SlaItem {
  item: string;
  title: string | null;
  respond?: Clock;
  resolve?: Clock;
  due: string | null;
  late: boolean;
  at_risk: boolean;
  done: boolean;
}
export interface Sla {
  id: string;
  customer: string;
  words: string;
  covered: number;
  breaches: number;
  items: SlaItem[];
}
export interface Slo {
  id: string;
  words: string;
  total: number;
  missed: number;
  allowed: number;
  min_events: number;
  budget: "too_few" | "healthy" | "at_risk" | "spent";
  misses: string[];
}
export type To = { item: string } | { level: string };
export interface Overview {
  at: string;
  project: string;
  answer: {
    state: "no_levels" | "too_early" | "on_target" | "at_risk" | "off_target";
    because: { text: string; to: To }[];
  };
  ready: number;
  work: Record<Exclude<State, "draft">, number>;
  needs_person: number;
  plans: Plan[];
  done: Plan[];
  done_total: number;
  slos: Slo[];
  slas: Sla[];
}
export interface Usage {
  tokens: number;
  cost_usd: number | null;
}
export interface Mission extends Brief {
  body: string;
  trail: Brief[];
  missions: Brief[];
  goals: (Work & { checks: Check[]; tasks: Work[] })[];
  tasks: Work[];
  bugs: Work[];
  usage: Usage | null;
}
export interface Happened {
  at: string;
  actor: string;
  type: string;
  data: Record<string, unknown>;
}
export interface Item extends Brief {
  body: string;
  created_at: string;
  closed_at: string | null;
  trail: Brief[];
  blocked_by: Brief[];
  blocks: Brief[];
  links: { from: Brief; to: Brief; type: string }[];
  children: Brief[];
  checks?: Check[];
  claim: Claim | null;
  usage?: Usage;
  due: { at: string; level: string } | null;
  history: Happened[];
}
export interface Agents {
  claims: (Claim & { item: Brief | null })[];
  expired: (Claim & { item: Brief | null })[];
  elsewhere: Brief[];
  needs_person: { need: "approve" | "accept" | "unblock"; item: Brief | null; reason?: string | null; command: string }[];
}
export interface Week {
  start: string;
  bugs_filed: number;
  bugs_escaped: number;
  bugs_closed: number;
  tasks_closed: number;
  tasks_reopened: number;
  lead_time_ms: number | null;
}
export interface Quality {
  open_bugs: Record<string, number>;
  weeks: Week[];
}

export interface Answer<T> {
  data?: T;
  /** Why there is no newer data. */
  error?: string;
  /** The server answered, and it has no such thing. */
  missing?: boolean;
}

/** Times and deadlines change without any event. */
const AGAIN = 30_000;
/** With many agents at work, changes come in quick succession. */
const AT_MOST = 1_000;

/** Ask for a page's data, and again after every change. What was there stays until then. */
export function useApi<T>(path: string): Answer<T> {
  const [answer, set] = useState<Answer<T> & { path: string }>({ path });
  useEffect(() => {
    let over = false;
    let wait: number | undefined;
    let last = 0;
    let stream: EventSource | undefined;
    const ask = async () => {
      last = Date.now();
      try {
        const r = await fetch(`/api/v1${path}`, { headers: { accept: "application/json" } });
        const v = await r.json();
        if (over) return;
        if (r.ok) set({ path, data: v as T });
        else {
          const error = String(v?.error?.message ?? r.statusText);
          set((a) => ({ path, error, missing: r.status === 404, data: r.status === 404 || a.path !== path ? undefined : a.data }));
        }
      } catch {
        if (!over) set((a) => ({ path, error: "asd-server is not answering", data: a.path === path ? a.data : undefined }));
      }
    };
    const soon = () => {
      if (wait !== undefined) return;
      wait = window.setTimeout(() => {
        wait = undefined;
        void ask();
      }, Math.max(0, last + AT_MOST - Date.now()));
    };
    // A browser keeps few connections to one server, so a tab nobody looks at gives its own back.
    const follow = () => {
      stream?.close();
      stream = undefined;
      if (document.hidden) return;
      stream = new EventSource("/api/v1/events");
      // It also speaks up when it connects, so nothing is missed in between.
      stream.addEventListener("changed", soon);
    };
    void ask();
    follow();
    document.addEventListener("visibilitychange", follow);
    const timer = window.setInterval(() => !document.hidden && soon(), AGAIN);
    return () => {
      over = true;
      stream?.close();
      window.clearTimeout(wait);
      window.clearInterval(timer);
      document.removeEventListener("visibilitychange", follow);
    };
  }, [path]);
  return answer.path === path ? answer : {};
}

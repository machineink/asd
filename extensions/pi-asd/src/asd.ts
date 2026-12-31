// Runs the asd program, and looks at the repository.

import { createHash } from "node:crypto";
import { lstatSync } from "node:fs";
import { join } from "node:path";

export interface ExecOptions {
  cwd?: string;
  timeout?: number;
  signal?: AbortSignal;
}
export type Exec = (
  command: string,
  args: string[],
  options?: ExecOptions,
) => Promise<{ stdout: string; stderr: string; code: number | null }>;

/** What went wrong, from asd's own envelope when there is one. */
export class AsdError extends Error {
  readonly reason: string;
  readonly code: number | null;
  constructor(reason: string, message: string, code: number | null) {
    super(message);
    this.reason = reason;
    this.code = code;
  }
}

export class Asd {
  private readonly exec: Exec;
  private readonly bin: string;
  private readonly cwd: string;
  readonly actor: string;
  constructor(exec: Exec, bin: string, actor: string, cwd: string) {
    this.exec = exec;
    this.bin = bin;
    this.actor = actor;
    this.cwd = cwd;
  }

  private async run(args: string[], o: ExecOptions) {
    try {
      return await this.exec(this.bin, ["--actor", this.actor, ...args], { cwd: this.cwd, timeout: 30_000, ...o });
    } catch (e) {
      throw new AsdError("notRunning", `could not run ${this.bin}: ${(e as Error).message}`, null);
    }
  }
  /** A command's JSON. Exit 6 is an answer too: a check ran and did not pass. */
  async json(args: string[], o: ExecOptions = {}): Promise<any> {
    const r = await this.run(["--json", ...args], o);
    let v: any;
    try {
      v = JSON.parse(r.stdout);
    } catch {
      throw new AsdError("notRunning", (r.stderr || `${this.bin} gave no answer`).trim().slice(0, 500), r.code);
    }
    if (v?.error) throw new AsdError(v.error.reason ?? "unknown", v.error.message ?? "failed", r.code);
    return v;
  }
  async text(args: string[], o: ExecOptions = {}): Promise<string> {
    const r = await this.run(["--text", ...args], o);
    if (r.code !== 0) throw new AsdError("failed", r.stderr.trim().slice(0, 500), r.code);
    return r.stdout;
  }
}

/** Is version `have` at least `want`? */
export function atLeast(have: string, want: string): boolean {
  const n = (v: string) => v.split(/[.-]/).slice(0, 3).map((x) => Number.parseInt(x, 10) || 0);
  const [a, b] = [n(have), n(want)];
  for (let i = 0; i < 3; i++) if (a[i] !== b[i]) return (a[i] ?? 0) > (b[i] ?? 0);
  return true;
}

/** The commit and everything uncommitted, as one short text. asd's own files do not count. */
export async function lookAtTree(exec: Exec, cwd: string): Promise<{ tree: string; clean: boolean }> {
  const git = async (...args: string[]) => {
    const r = await exec("git", args, { cwd, timeout: 30_000 }).catch(() => undefined);
    return r && r.code === 0 ? r.stdout : "";
  };
  const only = ["--", ":(top)", ":(exclude,top).asd"];
  const [head, top, status, diff, untracked] = await Promise.all([
    git("rev-parse", "HEAD"),
    git("rev-parse", "--show-toplevel"),
    git("status", "--porcelain", ...only),
    git("diff", "HEAD", ...only),
    git("ls-files", "--others", "--exclude-standard", "--full-name", "-z", ...only),
  ]);
  const h = createHash("sha256").update(status).update("\0").update(diff);
  // Git shows an untracked file's name and nothing about its content.
  for (const f of untracked.split("\0").filter(Boolean)) {
    try {
      const s = lstatSync(join(top.trim(), f));
      h.update(`${f}\0${s.size}\0${s.mtimeMs}\0`);
    } catch {
      h.update(`${f}\0gone\0`);
    }
  }
  return { tree: `${head.trim()}+${h.digest("hex").slice(0, 16)}`, clean: status === "" };
}

/** What a check run means for an agent. Questions for a person are kept apart: it cannot fix those. */
export function readChecks(v: any): { passed: boolean; failure: string; needsPerson: string[] } {
  const failed: string[] = [];
  const needsPerson: string[] = [];
  for (const c of v.checks ?? []) {
    if (!c.required || c.state === "passed" || c.state === "preliminary") continue;
    if (c.kind === "manual") {
      needsPerson.push(c.id);
      continue;
    }
    const what = c.spec?.argv ? c.spec.argv.join(" ") : `knowledge in ${c.spec?.knowledge}`;
    const out = String(c.run?.output ?? "").trim();
    const how = c.run?.outcome === "timed_out" ? "ran out of time" : c.run?.exit_code != null ? `exit ${c.run.exit_code}` : c.state;
    // The end of the output is where failures are reported.
    failed.push(`Check \`${what}\` did not pass (${how}).${out ? `\n${out.slice(-2000)}` : ""}`);
  }
  return { passed: failed.length === 0, failure: failed.join("\n\n"), needsPerson };
}

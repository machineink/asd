// Settings, later wins:
//   defaults
//   < ~/.pi/agent/settings.json "asd"
//   < <project>/.pi/settings.json "asd"
//   < environment (PI_ASD_*).
// A project cannot set `bin`: a cloned repository must not choose which program runs.

import { existsSync, readFileSync } from "node:fs";
import { homedir } from "node:os";
import { join } from "node:path";

export interface Settings {
  /** The `asd` program. */
  bin: string;
  /** How many times to send the agent back to work on one goal. 0 turns it off. */
  maxContinues: number;
  /** Add the rules, the current work and what is known before each prompt. */
  inject: boolean;
  /** Rough limit for that, in tokens. */
  budget: number;
}

export const DEFAULTS: Settings = { bin: "asd", maxContinues: 3, inject: true, budget: 2000 };

function layer(dir: string, project: boolean): Partial<Settings> {
  const path = join(dir, "settings.json");
  if (!existsSync(path)) return {};
  let v: any;
  try {
    v = JSON.parse(readFileSync(path, "utf8"))?.asd;
  } catch {
    return {};
  }
  if (!v || typeof v !== "object") return {};
  const out: Partial<Settings> = {};
  // Only what has the right type, so a mistake in the file falls back to the default.
  if (!project && typeof v.bin === "string" && v.bin) out.bin = v.bin;
  if (Number.isInteger(v.maxContinues) && v.maxContinues >= 0) out.maxContinues = v.maxContinues;
  if (typeof v.inject === "boolean") out.inject = v.inject;
  if (Number.isInteger(v.budget) && v.budget > 0) out.budget = v.budget;
  return out;
}

export function loadSettings(cwd: string, env: NodeJS.ProcessEnv = process.env, home = homedir()): Settings {
  const s = {
    ...DEFAULTS,
    ...layer(env.PI_CODING_AGENT_DIR || join(home, ".pi", "agent"), false),
    ...layer(join(cwd, ".pi"), true),
  };
  if (env.PI_ASD_BIN) s.bin = env.PI_ASD_BIN;
  const n = Number(env.PI_ASD_MAX_CONTINUES || NaN);
  if (Number.isInteger(n) && n >= 0) s.maxContinues = n;
  if (env.PI_ASD_INJECT) s.inject = !["0", "false", "no", "off"].includes(env.PI_ASD_INJECT.toLowerCase());
  return s;
}

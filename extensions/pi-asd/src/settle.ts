// What to do when the agent stops. No I/O, so every case can be tested.

/** What the project looks like now. */
export interface Seen {
  /** The goal being worked on. */
  goal: string;
  /** The task or bug this session still holds. */
  held?: string;
  /** Other unfinished work under the goal. While there is some, its checks are not expected to pass. */
  others: number;
  /** The goal is closed or cancelled. */
  closed: boolean;
  /** The commit, and a hash of everything uncommitted. */
  tree: string;
  /** Nothing is uncommitted. */
  clean: boolean;
  /** The goal's checks. Absent if they were not run, because other work remains. */
  checks?: { passed: boolean; failure: string; needsPerson: string[] };
}
export interface Loop {
  /** How many times the agent was sent back for this goal. */
  tries: number;
  last?: Seen;
}
export type Next =
  | { do: "settle"; tell?: string }
  | { do: "continue"; say: string }
  | { do: "wait"; reason: string };

const same = (a: Seen | undefined, b: Seen) =>
  a !== undefined &&
  a.goal === b.goal &&
  a.held === b.held &&
  a.tree === b.tree &&
  a.others === b.others &&
  a.checks?.failure === b.checks?.failure;

export function decide(loop: Loop, now: Seen, max: number): Next {
  if (now.closed && !now.held) return { do: "settle" };
  // Finished its own part. The rest is for whoever claims it.
  if (!now.held && now.others > 0) return { do: "settle" };
  if (!now.held && now.checks && now.checks.passed && now.clean && now.checks.needsPerson.length > 0) {
    return { do: "settle", tell: `${now.goal} needs a person: ${now.checks.needsPerson.map((k) => `asd check pass ${now.goal} ${k}`).join(", ")}` };
  }
  const problem = describe(now);
  if (loop.tries >= max) return stop(now, `still not finished after ${max} more attempts. ${problem.short}`);
  if (same(loop.last, now)) return stop(now, `the last attempt changed nothing. ${problem.short}`);
  return { do: "continue", say: problem.say };
}

/** Only claimed work can wait. Otherwise a person is told. */
function stop(now: Seen, why: string): Next {
  return now.held ? { do: "wait", reason: why } : { do: "settle", tell: `${now.goal}: ${why}` };
}

function describe(now: Seen): { say: string; short: string } {
  const c = now.checks;
  if (c && !c.passed) {
    return {
      say: `The goal ${now.goal} is not met yet.\n\n${c.failure}\n\nFix the cause. Do not weaken the check. If you cannot, use asd_wait and say why.`,
      short: c.failure,
    };
  }
  if (!now.clean) {
    const then = now.held ? `close ${now.held}` : `run asd_check on ${now.goal} again and close it`;
    return {
      say: `${c ? "The checks pass, but there" : "There"} are uncommitted changes, and results count only for a commit. Commit them, then ${then}.`,
      short: "Uncommitted changes remain.",
    };
  }
  if (now.held) {
    return {
      say: `You still hold ${now.held}. If it is done, close it with asd_close, and add \`learned\` if the next agent needs to know something. If it is not, carry on. If you are stuck, use asd_wait and say why.`,
      short: `${now.held} was not closed.`,
    };
  }
  return { say: `Every check of ${now.goal} passes. Close it with asd_close.`, short: `${now.goal} was not closed.` };
}

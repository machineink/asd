import { ActionIcon, CopyButton } from "@mantine/core";
import { type ReactNode, useEffect, useRef, useState } from "react";
import type { Answer, Brief, Check, Claim, State, Work } from "./api.ts";
import { To } from "./route.tsx";
import { STATES, due, path } from "./words.ts";

/** The time, which moves on by itself. */
export function useNow(): number {
  const [now, set] = useState(Date.now);
  useEffect(() => {
    const t = window.setInterval(() => set(Date.now()), 15_000);
    return () => window.clearInterval(t);
  }, []);
  return now;
}

/** Characters that are not seen but change what is, such as those that turn the reading direction
 * around. asd's command line replaces the same ones. */
const HIDDEN = /[\u0000-\u0008\u000b-\u001f\u007f-\u009f\u202a-\u202e\u2066-\u2069]/g;
const plain = (s: string) => s.replace(HIDDEN, "\ufffd");

/** Text that a person or an agent wrote. Always plain, and kept from changing the direction of
 * the text around it. */
export function Said({ children }: { children: string }) {
  return <bdi>{plain(children)}</bdi>;
}

/** The folder's name, to tell one project's tab from another's. */
export const PROJECT = document.querySelector<HTMLMetaElement>('meta[name="project"]')?.content ?? "asd";

/** The title of a page. It takes the focus when the page opens, so that a screen reader says it. */
export function Heading({ title, children }: { title: string; children?: ReactNode }) {
  const ref = useRef<HTMLHeadingElement>(null);
  useEffect(() => {
    document.title = `${plain(title)} (${PROJECT})`;
  }, [title]);
  useEffect(() => ref.current?.focus({ preventScroll: true }), []);
  return (
    <h1 ref={ref} tabIndex={-1} className="title">
      {children ?? <Said>{title}</Said>}
    </h1>
  );
}

/** Waits for an answer, and says so when the server stopped giving any. */
export function Show<T>({ answer, what, children }: { answer: Answer<T>; what: string; children: (v: T) => ReactNode }) {
  if (answer.missing) {
    return (
      <>
        <Heading title={`No such ${what}`} />
        <p>
          It may be in another project, or on another machine that has not synced. <To to="/">See everything here</To>.
        </p>
      </>
    );
  }
  return (
    <>
      {answer.error && (
        <p className="notice" role="alert">
          <strong>{answer.error}.</strong> {answer.data ? "This is the last answer. " : ""}Trying again by itself.
        </p>
      )}
      {answer.data ? children(answer.data) : !answer.error && <p className="quiet">Loading</p>}
    </>
  );
}

/** Things counted one by one, as far as the eye can. The words beside it say the same. */
export function Pips({ full, of, tone }: { full: number; of: number; tone?: "late" | "risk" | "good" }) {
  if (of === 0) return null;
  if (of > 24) {
    return (
      <svg className={`pips ${tone ?? ""}`} width="120" height="12" aria-hidden="true">
        <rect className="empty" x="0.75" y="0.75" width="118.5" height="10.5" />
        <rect className="full" width={(120 * Math.min(full, of)) / of} height="12" />
      </svg>
    );
  }
  return (
    <svg className={`pips ${tone ?? ""}`} width={of * 11 - 3} height="12" aria-hidden="true">
      {Array.from({ length: of }, (_, n) =>
        n < full ? <rect key={n} className="full" x={n * 11} width="8" height="12" /> : <rect key={n} className="empty" x={n * 11 + 0.75} y="0.75" width="6.5" height="10.5" />,
      )}
    </svg>
  );
}

export function Id({ children }: { children: string }) {
  return <span className="id">{children}</span>;
}
export function Name({ of }: { of: Brief }) {
  return (
    <span className="name">
      <To to={path(of)}>
        <Said>{of.title}</Said>
      </To>{" "}
      <Id>{of.id}</Id>
    </span>
  );
}
export function Stat({ state }: { state: State }) {
  return <span className={`state ${state}`}>{STATES[state]}</span>;
}

/** Who has it and what stops it. */
function aside(w: Work, now: number): ReactNode {
  if (w.claim) {
    return (
      <>
        <Said>{w.claim.actor}</Said>
        {w.claim.due ? `, ${due(w.claim.due, now)}` : ""}
      </>
    );
  }
  if (w.blocked_by.length > 0) {
    return (
      <>
        blocked by{" "}
        {w.blocked_by.map((b, n) => (
          <span key={b}>
            {n > 0 && ", "}
            <To to={path({ id: b })}>
              <Id>{b}</Id>
            </To>
          </span>
        ))}
      </>
    );
  }
  return null;
}
export function Rows({ items }: { items: Work[] }) {
  const now = useNow();
  return (
    <ul className="rows">
      {items.map((i) => (
        <li key={i.id}>
          <Name of={i} />
          <span className="quiet">{aside(i, now)}</span>
          <span className="end">
            {i.severity && <span className="severity">{i.severity}</span>} <Stat state={i.state} />
          </span>
        </li>
      ))}
    </ul>
  );
}

const CHECKED: Record<Check["state"], [string, string]> = {
  passed: ["good", "passed"],
  failed: ["late", "failed"],
  stale: ["risk", "passed on another commit"],
  preliminary: ["risk", "passed, with changes not committed"],
  not_run: ["", "not run yet"],
};
export function Checks({ checks }: { checks: Check[] }) {
  return (
    <ul className="checks">
      {checks.map((c) => (
        <li key={c.id}>
          <span className={`what ${c.kind}`}>
            <Said>{c.what}</Said>
          </span>{" "}
          <span className={`verdict ${CHECKED[c.state][0]}`}>{CHECKED[c.state][1]}</span>
          {!c.required && <span className="quiet">, optional</span>}
          {!c.approved_here && <span className="quiet">, not approved on this machine</span>}
        </li>
      ))}
    </ul>
  );
}

/** A command for a person to run. The web view cannot run it. */
export function Run({ command }: { command: string }) {
  return (
    <span className="run">
      <code>{command}</code>
      <CopyButton value={command}>
        {({ copied, copy }) => (
          <ActionIcon variant="subtle" size="sm" color="gray" onClick={copy} aria-label={copied ? "Copied" : `Copy ${command}`}>
            {copied ? (
              <svg viewBox="0 0 16 16" width="14" aria-hidden="true">
                <path d="M2.500 8.500l3.500 3.500 7-8" fill="none" stroke="currentColor" strokeWidth="1.800" />
              </svg>
            ) : (
              <svg viewBox="0 0 16 16" width="14" aria-hidden="true">
                <path d="M5.500 5.500h8v8h-8zM10.500 5.500v-3h-8v8h3" fill="none" stroke="currentColor" strokeWidth="1.400" />
              </svg>
            )}
          </ActionIcon>
        )}
      </CopyButton>
    </span>
  );
}

export function Trail({ of }: { of: Brief[] }) {
  if (of.length === 0) return null;
  return (
    <nav aria-label="Where this belongs" className="trail">
      <ol>
        {of.map((i) => (
          <li key={i.id}>
            <To to={path(i)}>
              <Said>{i.title}</Said>
            </To>
          </li>
        ))}
      </ol>
    </nav>
  );
}
export function Held({ claim, now }: { claim: Claim; now: number }) {
  return (
    <>
      Claimed by <Said>{claim.actor}</Said>, for {due(claim.expires_at, now).replace("due in ", "another ")}.
    </>
  );
}

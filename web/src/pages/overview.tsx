import { Fragment } from "react";
import { type Clock, type Overview as Data, type Plan, type Sla, type SlaItem, type Slo, type To as Target, useApi } from "../api.ts";
import { Heading, Id, Pips, Said, Show, Stat, useNow } from "../parts.tsx";
import { To } from "../route.tsx";
import { due, lasting, many, path } from "../words.ts";

const HEAD: Record<Data["answer"]["state"], [string, string]> = {
  on_target: ["On target.", "good"],
  at_risk: ["On target, but not safely.", "risk"],
  off_target: ["Not on target.", "late"],
  too_early: ["Too early to say.", ""],
  no_levels: ["No targets are set.", ""],
};
const REST: Partial<Record<Data["answer"]["state"], string>> = {
  on_target: "Every target is met and nothing promised is late.",
  too_early: "There is not enough finished work to measure yet.",
};
/** As many reasons as one sentence can hold. */
const REASONS = 4;

function link(to: Target): string {
  return "item" in to ? path({ id: to.item }) : `#level-${to.level}`;
}
function Sentence({ answer }: { answer: Data["answer"] }) {
  const [head, tone] = HEAD[answer.state];
  const shown = answer.because.slice(0, REASONS);
  const more = answer.because.length - shown.length;
  return (
    <div className="answer" role="status">
      <Heading title={head.replace(/\.$/, "")}>
        <span className={tone}>{head}</span>
      </Heading>
      {answer.state === "no_levels" ? (
        <p>
          So nobody can say whether delivery is on time. A person sets them with <code>asd levels new levels.toml</code> and then{" "}
          <code>asd levels apply levels.toml</code>.
        </p>
      ) : shown.length > 0 ? (
        <p>
          {shown.map((b, n) => (
            <Fragment key={b.text}>
              {n > 0 && (n === shown.length - 1 && more === 0 ? ", and " : ", ")}
              <To to={link(b.to)}>
                <Said>{b.text}</Said>
              </To>
            </Fragment>
          ))}
          {more > 0 && `, and ${more} more below`}.
        </p>
      ) : (
        <p>{REST[answer.state]}</p>
      )}
    </div>
  );
}

function Plans({ plans }: { plans: Plan[] }) {
  return (
    <ul className="rows">
      {plans.map((p) => (
        <li key={p.id}>
          <span className="name">
            <To to={path(p)}>
              <Said>{p.title}</Said>
            </To>{" "}
            <Id>{p.id}</Id>
          </span>
          <span className="count">
            <Pips full={p.goals_met} of={p.goals} />
            <span>{p.goals === 0 ? "no goals" : `${p.goals_met} of ${many(p.goals, "goal")} met`}</span>
          </span>
          <span className="end">{p.open_bugs > 0 ? many(p.open_bugs, "open bug") : p.state === "open" ? "" : <Stat state={p.state} />}</span>
        </li>
      ))}
    </ul>
  );
}

const BUDGET: Record<Slo["budget"], [string, "late" | "risk" | "good" | undefined]> = {
  too_few: ["too early to say", undefined],
  healthy: ["on target", "good"],
  at_risk: ["at risk", "risk"],
  spent: ["missed", "late"],
};
function TargetRow({ slo }: { slo: Slo }) {
  const [word, tone] = BUDGET[slo.budget];
  const few = slo.budget === "too_few";
  return (
    <li id={`level-${slo.id}`} tabIndex={-1}>
      <span className="name">
        <strong>{slo.id}</strong> <span className={`verdict ${tone ?? ""}`}>{word}</span>
        <span className="quiet block">{slo.words}</span>
      </span>
      <span className="count">
        {!few && <Pips full={slo.missed} of={Math.max(slo.allowed, slo.missed)} tone={tone} />}
        <span>{few ? `${slo.total} of the ${slo.min_events} it needs` : `${slo.missed} of ${slo.total} missed, ${slo.allowed} allowed`}</span>
      </span>
      <span className="end wide">
        {slo.misses.slice(0, 5).map((m, n) => (
          <Fragment key={m}>
            {n > 0 && ", "}
            <To to={path({ id: m })}>
              <Id>{m}</Id>
            </To>
          </Fragment>
        ))}
        {slo.misses.length > 5 && ` and ${slo.misses.length - 5} more`}
      </span>
    </li>
  );
}

function clock(name: string, c: Clock | undefined, now: number): string | undefined {
  if (!c) return undefined;
  switch (c.state) {
    case "met":
      return name === "claim" ? "Claimed in time" : "Closed in time";
    case "paused":
      return `${lasting(c.left_ms)} left to ${name}, paused`;
    case "missed":
      return `Time to ${name} ran out ${lasting(now - Date.parse(c.due))} ago`;
    case "running":
      return `${lasting(Date.parse(c.due) - now)} left to ${name}`;
  }
}
function standing(i: SlaItem, now: number): [string, string] {
  if (i.done) return ["done, too late", ""];
  if (i.late && i.due) return [due(i.due, now), "late"];
  if (i.at_risk && i.due) return [due(i.due, now), "risk"];
  return [i.due ? due(i.due, now) : "paused", ""];
}
/** Work still to do, and how much of what is over to show. */
const OVER = 5;
function Promise_({ sla }: { sla: Sla }) {
  const now = useNow();
  const open = sla.items.filter((i) => !i.done);
  const over = sla.items.filter((i) => i.done);
  return (
    <section id={`level-${sla.id}`} tabIndex={-1} className="promise">
      <h3>
        <Said>{sla.customer}</Said> <Id>{sla.id}</Id>
      </h3>
      <p className="quiet">
        {sla.words}. {many(sla.covered, "bug")} covered so far, {sla.breaches === 0 ? "none" : sla.breaches} missed a deadline.
      </p>
      <ul className="rows">
        {[...open, ...over.slice(0, OVER)].map((i) => {
          const [word, tone] = standing(i, now);
          return (
            <li key={i.item}>
              <span className="name">
                <To to={path({ id: i.item })}>
                  <Said>{i.title ?? i.item}</Said>
                </To>{" "}
                <Id>{i.item}</Id>
              </span>
              <span className="quiet">{[clock("claim", i.respond, now), clock("close", i.resolve, now)].filter(Boolean).join(". ")}</span>
              <span className={`end verdict ${tone}`}>{word}</span>
            </li>
          );
        })}
      </ul>
      {over.length > OVER && <p className="quiet">And {over.length - OVER} more that are done.</p>}
    </section>
  );
}

export function Overview() {
  const answer = useApi<Data>("/overview");
  return (
    <Show answer={answer} what="project">
      {(d) => (
        <>
          <Sentence answer={d.answer} />
          <p className="tally">
            {d.ready.toLocaleString("en")} ready, {d.work.in_progress} in progress, {d.work.waiting} waiting.{" "}
            {d.needs_person > 0 && <To to="/agents">{d.needs_person === 1 ? "1 thing needs a person" : `${d.needs_person} things need a person`}</To>}
          </p>
          <section>
            <h2>Under way</h2>
            {d.plans.length > 0 ? <Plans plans={d.plans} /> : <p className="quiet">No open missions. Write one with <code>asd plan new plan.toml</code>.</p>}
          </section>
          {d.slas.length > 0 && (
            <section>
              <h2>Promises</h2>
              {d.slas.map((s) => (
                <Promise_ key={s.id} sla={s} />
              ))}
            </section>
          )}
          {d.slos.length > 0 && (
            <section>
              <h2>Targets</h2>
              <ul className="rows">
                {d.slos.map((s) => (
                  <TargetRow key={s.id} slo={s} />
                ))}
              </ul>
            </section>
          )}
          {d.done.length > 0 && (
            <section>
              <h2>Finished</h2>
              <Plans plans={d.done} />
              {d.done_total > d.done.length && <p className="quiet">And {d.done_total - d.done.length} earlier.</p>}
            </section>
          )}
        </>
      )}
    </Show>
  );
}

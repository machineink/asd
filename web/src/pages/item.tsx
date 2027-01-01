import { type Brief, type Item as Data, useApi } from "../api.ts";
import { Checks, Heading, Held, Id, Name, Said, Show, Stat, Trail, useNow } from "../parts.tsx";
import { To } from "../route.tsx";
import { ago, cost, due, happened } from "../words.ts";

function List({ title, items }: { title: string; items: Brief[] }) {
  if (items.length === 0) return null;
  return (
    <section>
      <h2>{title}</h2>
      <ul className="rows">
        {items.map((i) => (
          <li key={i.id}>
            <Name of={i} />
            <span className="end">
              <Stat state={i.state} />
            </span>
          </li>
        ))}
      </ul>
    </section>
  );
}
const LINKED: Record<string, [string, string]> = {
  "caused-by": ["Caused by", "Bugs this caused"],
  "discovered-from": ["Found while working on", "Found while working on this"],
};

export function Item({ id }: { id: string }) {
  const answer = useApi<Data>(`/items/${encodeURIComponent(id)}`);
  const now = useNow();
  return (
    <Show answer={answer} what="item">
      {(i) => {
        const related = new Map<string, Brief[]>();
        for (const l of i.links) {
          const [out, back] = LINKED[l.type] ?? [`Linked: ${l.type}`, `Linked: ${l.type}`];
          const mine = l.from.id === i.id;
          const key = mine ? out : back;
          related.set(key, [...(related.get(key) ?? []), mine ? l.to : l.from]);
        }
        const late = i.due !== null && Date.parse(i.due.at) < now;
        return (
          <>
            <Trail of={i.trail} />
            <Heading title={i.title} />
            <p className="facts">
              <Id>{i.id}</Id>
              <span>
                {i.severity ? `${i.severity} ` : ""}
                {i.kind}, priority {i.priority}
              </span>
              <Stat state={i.state} />
              {i.owner && (
                <span>
                  owned by <Said>{i.owner}</Said>
                </span>
              )}
              {i.usage && <span>{cost(i.usage)}</span>}
            </p>
            {i.due && (
              <p>
                <strong className={late ? "late" : ""}>{due(i.due.at, now).replace(/^./, (c) => c.toUpperCase())}</strong>, as promised in{" "}
                <To to="/">{i.due.level}</To>.
              </p>
            )}
            {i.claim && (
              <p>
                <Held claim={i.claim} now={now} />
              </p>
            )}
            {i.body ? (
              <div className="body">
                <Said>{i.body}</Said>
              </div>
            ) : (
              <p className="quiet">No description.</p>
            )}
            {i.checks && i.checks.length > 0 && (
              <section>
                <h2>Checks</h2>
                <Checks checks={i.checks} />
              </section>
            )}
            <List title="Blocked by" items={i.blocked_by} />
            <List title="Blocks" items={i.blocks} />
            {[...related].map(([t, v]) => (
              <List key={t} title={t} items={v} />
            ))}
            <List title="Made of" items={i.children} />
            <section>
              <h2>History</h2>
              <ol className="history">
                {i.history.map((e, n) => {
                  const { did, said } = happened(e);
                  return (
                    <li key={`${e.at} ${n}`}>
                      <time dateTime={e.at}>
                        {new Date(e.at).toLocaleString("en-GB", { dateStyle: "medium", timeStyle: "short" })}
                        <span className="quiet block">{ago(e.at, now)}</span>
                      </time>
                      <div>
                        <Said>{e.actor}</Said> {did}
                        {said && (
                          <div className="said">
                            <Said>{said}</Said>
                          </div>
                        )}
                      </div>
                    </li>
                  );
                })}
              </ol>
            </section>
          </>
        );
      }}
    </Show>
  );
}

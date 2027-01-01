import { type Agents as Data, type Brief, type Claim, useApi } from "../api.ts";
import { Heading, Name, Run, Said, Show, Stat, useNow } from "../parts.tsx";
import { ago, due, lasting } from "../words.ts";

const NEED = { approve: "Review and approve", accept: "Accept", unblock: "Unblock" } as const;

function Claims({ of, over }: { of: (Claim & { item: Brief | null })[]; over?: boolean }) {
  const now = useNow();
  return (
    <ul className="rows">
      {of.map((c) => (
        <li key={`${c.actor} ${c.expires_at} ${c.item?.id}`}>
          <span className="name">
            <strong>
              <Said>{c.actor}</Said>
            </strong>
            <span className="block">{c.item && <Name of={c.item} />}</span>
          </span>
          <span className="quiet">{c.due && `${due(c.due, now)} under ${c.level}`}</span>
          <span className="end">{over ? `ran out ${ago(c.expires_at, now)}` : `${lasting(Date.parse(c.expires_at) - now)} left`}</span>
        </li>
      ))}
    </ul>
  );
}

export function Agents() {
  const answer = useApi<Data>("/agents");
  return (
    <Show answer={answer} what="page">
      {(a) => (
        <>
          <Heading title="Agents" />
          <section>
            <h2>Needs a person</h2>
            {a.needs_person.length === 0 && <p className="quiet">Nothing. Agents can carry on.</p>}
            <ul className="rows needs">
              {a.needs_person.map((n) => (
                <li key={`${n.need} ${n.command}`}>
                  <span className="name">
                    {NEED[n.need]} {n.item && <Name of={n.item} />}
                    {n.reason && (
                      <span className="said block">
                        <Said>{n.reason}</Said>
                      </span>
                    )}
                  </span>
                  <span className="end">
                    <Run command={n.command} />
                  </span>
                </li>
              ))}
            </ul>
          </section>
          <section>
            <h2>Working now</h2>
            {a.claims.length > 0 ? <Claims of={a.claims} /> : <p className="quiet">No live claims on this machine.</p>}
          </section>
          {a.expired.length > 0 && (
            <section>
              <h2>Stopped without finishing</h2>
              <p className="quiet">The claim ran out. Another agent can take the work.</p>
              <Claims of={a.expired} over />
            </section>
          )}
          {a.elsewhere.length > 0 && (
            <section>
              <h2>Claimed on another machine</h2>
              <ul className="rows">
                {a.elsewhere.map((i) => (
                  <li key={i.id}>
                    <Name of={i} />
                    <span className="end">
                      <Stat state={i.state} />
                    </span>
                  </li>
                ))}
              </ul>
            </section>
          )}
        </>
      )}
    </Show>
  );
}

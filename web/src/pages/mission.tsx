import { type Mission as Data, useApi } from "../api.ts";
import { Checks, Heading, Id, Name, Pips, Rows, Said, Show, Stat, Trail } from "../parts.tsx";
import { cost, many } from "../words.ts";

export function Mission({ id }: { id: string }) {
  const answer = useApi<Data>(`/missions/${encodeURIComponent(id)}`);
  return (
    <Show answer={answer} what="mission">
      {(m) => {
        const met = m.goals.filter((g) => g.state === "closed").length;
        const open = m.bugs.filter((b) => b.state !== "closed" && b.state !== "cancelled").length;
        return (
          <>
            <Trail of={m.trail} />
            <Heading title={m.title} />
            <p className="facts">
              <Id>{m.id}</Id> <Stat state={m.state} />
              <span className="count">
                <Pips full={met} of={m.goals.length} /> {met} of {many(m.goals.length, "goal")} met
              </span>
              <span>{many(open, "open bug")}</span>
              <span>{m.usage ? cost(m.usage) : "No token use recorded"}</span>
            </p>
            {m.body && (
              <div className="body">
                <Said>{m.body}</Said>
              </div>
            )}
            {m.missions.length > 0 && (
              <section>
                <h2>Missions</h2>
                <ul className="rows">
                  {m.missions.map((c) => (
                    <li key={c.id}>
                      <Name of={c} />
                      <span className="end">
                        <Stat state={c.state} />
                      </span>
                    </li>
                  ))}
                </ul>
              </section>
            )}
            <section>
              <h2>Goals</h2>
              {m.goals.length === 0 && <p className="quiet">None yet. A mission is done when its goals are met.</p>}
              {m.goals.map((g) => (
                <article key={g.id} className="goal">
                  <h3>
                    <Name of={g} /> <Stat state={g.state} />
                  </h3>
                  {g.checks.length > 0 ? <Checks checks={g.checks} /> : <p className="quiet">No checks, so nothing proves it yet.</p>}
                  {g.tasks.length > 0 && <Rows items={g.tasks} />}
                </article>
              ))}
            </section>
            {m.tasks.length > 0 && (
              <section>
                <h2>Other tasks</h2>
                <Rows items={m.tasks} />
              </section>
            )}
            <section>
              <h2>Bugs</h2>
              {m.bugs.length > 0 ? <Rows items={m.bugs} /> : <p className="quiet">None filed here or caused by this.</p>}
            </section>
          </>
        );
      }}
    </Show>
  );
}

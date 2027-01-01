import { Table, Tooltip } from "@mantine/core";
import { type Quality as Data, type Week, useApi } from "../api.ts";
import { Heading, Show } from "../parts.tsx";
import { lasting, many } from "../words.ts";

const DAY = 86_400_000;
const date = (w: Week) => new Date(`${w.start}T00:00:00Z`).toLocaleDateString("en-GB", { day: "numeric", month: "short", timeZone: "UTC" });

/** The next round number, so that the axis ends on one. */
function round(max: number): number {
  if (max <= 4) return 4;
  const p = 10 ** Math.floor(Math.log10(max));
  return [1, 2, 4, 5, 10].map((n) => n * p).find((n) => n >= max) ?? max;
}

interface Series {
  name: string;
  of: (w: Week) => number | null;
}
/** Columns by week. The table below holds every number, so these only have to show a direction. */
function Columns({ title, note, weeks, series, show, top }: { title: string; note: string; weeks: Week[]; series: Series[]; show: (n: number) => string; top?: (max: number) => number }) {
  const all = weeks.flatMap((w) => series.map((s) => s.of(w) ?? 0));
  const max = (top ?? round)(Math.max(...all));
  const empty = all.every((n) => n === 0);
  return (
    <figure className="chart">
      <figcaption>
        <h2>{title}</h2>
        <p className="quiet">{note}</p>
        {series.length > 1 && (
          <p className="legend">
            {series.map((s, n) => (
              <span key={s.name}>
                <i className={`s${n + 1}`} />
                {s.name}
              </span>
            ))}
          </p>
        )}
      </figcaption>
      {empty ? (
        <p className="quiet">Nothing in the last {weeks.length} weeks.</p>
      ) : (
        <div className="plot" aria-hidden="true">
          <div className="axis">
            <span>{show(max)}</span>
            <span>{show(max / 2)}</span>
            <span>0</span>
          </div>
          <div className="weeks">
            {weeks.map((w) => (
              <Tooltip
                key={w.start}
                label={
                  <>
                    Week of {date(w)}
                    {series.map((s) => {
                      const v = s.of(w);
                      return (
                        <span className="block" key={s.name}>
                          {s.name}: {v === null ? "none" : show(v)}
                        </span>
                      );
                    })}
                  </>
                }
              >
                <div className="week">
                  <div className="bars">
                    {series.map((s, k) => (
                      <i key={s.name} className={`s${k + 1}`} style={{ height: `${(100 * (s.of(w) ?? 0)) / max}%`, minHeight: s.of(w) ? 2 : 0 }} />
                    ))}
                  </div>
                  <span className="when">{date(w)}</span>
                </div>
              </Tooltip>
            ))}
          </div>
        </div>
      )}
    </figure>
  );
}

const count = (n: number) => n.toLocaleString("en");
/** Whole days or hours on the axis. */
const time = (ms: number) => (ms >= 2 * DAY ? `${Math.round(ms / DAY)}d` : ms >= DAY / 12 ? `${Math.round(ms / 3_600_000)}h` : `${Math.round(ms / 60_000)}m`);
function roundTime(max: number): number {
  const H = DAY / 24;
  return [H / 2, H, 4 * H, 8 * H, DAY, 2 * DAY, 4 * DAY, 8 * DAY, 14 * DAY, 30 * DAY, 60 * DAY, 120 * DAY, 360 * DAY].find((n) => n >= max) ?? max;
}

export function Quality() {
  const answer = useApi<Data>("/quality");
  return (
    <Show answer={answer} what="page">
      {(q) => {
        const open = Object.entries(q.open_bugs).sort(([a], [b]) => a.localeCompare(b));
        const total = open.reduce((n, [, v]) => n + v, 0);
        return (
          <>
            <Heading title="Quality" />
            <p className="tally">
              {many(total, "open bug")}
              {total > 0 && `: ${open.map(([s, n]) => `${n} ${s === "none" ? "without a severity" : s}`).join(", ")}`}. Weeks start on Monday, UTC.
            </p>
            <div className="charts">
              <Columns
                title="Bugs"
                note="More filed than closed means the pile grows."
                weeks={q.weeks}
                show={count}
                series={[
                  { name: "Filed", of: (w) => w.bugs_filed },
                  { name: "Closed", of: (w) => w.bugs_closed },
                ]}
              />
              <Columns
                title="Tasks"
                note="A reopened task is work done twice."
                weeks={q.weeks}
                show={count}
                series={[
                  { name: "Finished", of: (w) => w.tasks_closed },
                  { name: "Reopened", of: (w) => w.tasks_reopened },
                ]}
              />
              <Columns
                title="Lead time"
                note="From writing a task to finishing it. Half took longer."
                weeks={q.weeks}
                show={time}
                top={roundTime}
                series={[{ name: "Median", of: (w) => w.lead_time_ms }]}
              />
            </div>
            <section>
              <h2>By week</h2>
              <Table.ScrollContainer minWidth={620} type="native" tabIndex={0} role="region" aria-label="Numbers by week">
                <Table>
                  <Table.Thead>
                    <Table.Tr>
                      {["Week of", "Bugs filed", "Found after acceptance", "Bugs closed", "Tasks finished", "Reopened", "Lead time"].map((h) => (
                        <Table.Th key={h} scope="col">
                          {h}
                        </Table.Th>
                      ))}
                    </Table.Tr>
                  </Table.Thead>
                  <Table.Tbody>
                    {q.weeks.toReversed().map((w) => (
                      <Table.Tr key={w.start}>
                        <Table.Th scope="row">{date(w)}</Table.Th>
                        {[w.bugs_filed, w.bugs_escaped, w.bugs_closed, w.tasks_closed, w.tasks_reopened].map((n, k) => (
                          <Table.Td key={k}>{count(n)}</Table.Td>
                        ))}
                        <Table.Td>{w.lead_time_ms === null ? "none" : lasting(w.lead_time_ms)}</Table.Td>
                      </Table.Tr>
                    ))}
                  </Table.Tbody>
                </Table>
              </Table.ScrollContainer>
            </section>
          </>
        );
      }}
    </Show>
  );
}

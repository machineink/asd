/** How long until work is due, or since it was. */
export function lasts(ms: number): string {
  const m = Math.round(Math.abs(ms) / 60_000);
  const t = m < 60 ? `${m}m` : m < 48 * 60 ? `${Math.floor(m / 60)}h` : `${Math.floor(m / 1440)}d`;
  return ms < 0 ? `late by ${t}` : `due in ${t}`;
}

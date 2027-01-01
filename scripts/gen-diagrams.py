#!/usr/bin/env python3
"""Generate the README diagram in docs/diagrams/crates.svg.

    python3 scripts/gen-diagrams.py            # write the SVG
    python3 scripts/gen-diagrams.py --check    # exit 1 if the crate edges drifted from Cargo

The edges are the transitive reduction of the workspace's internal (non-dev) dependencies, as in
akb. Output is deterministic, and colours follow the viewer's light or dark preference.
"""

from __future__ import annotations

import json
import subprocess
import sys
from pathlib import Path
from xml.sax.saxutils import escape

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "docs" / "diagrams" / "crates.svg"

FONT = "-apple-system, BlinkMacSystemFont, 'Segoe UI', Helvetica, Arial, sans-serif"
MONO = "ui-monospace, SFMono-Regular, Menlo, Consolas, monospace"
STYLE = f"""
  <style>
    .bg {{ fill: #ffffff; }}
    .title {{ font: 600 18px {FONT}; fill: #1f2328; }}
    .sub, .desc {{ font: 13px {FONT}; fill: #59636e; }}
    .name {{ font: 600 15px {MONO}; fill: #1f2328; }}
    .ext {{ font: 12px {MONO}; fill: #59636e; }}
    .wasm {{ fill: #ddf4ff; stroke: #0969da; }}
    .native {{ fill: #f6f8fa; stroke: #8c959f; }}
    .bin {{ fill: #fff8c5; stroke: #9a6700; }}
    .line {{ stroke: #59636e; stroke-width: 1.5; fill: none; }}
    .arrow {{ fill: #59636e; }}
    @media (prefers-color-scheme: dark) {{
      .bg {{ fill: #0d1117; }}
      .title, .name {{ fill: #f0f6fc; }}
      .sub, .desc, .ext {{ fill: #9198a1; }}
      .wasm {{ fill: #0c2d6b; stroke: #4493f8; }}
      .native {{ fill: #151b23; stroke: #656c76; }}
      .bin {{ fill: #3d2e00; stroke: #d29922; }}
      .line {{ stroke: #9198a1; }}
      .arrow {{ fill: #9198a1; }}
    }}
  </style>
  <defs>
    <marker id="arrow" viewBox="0 0 10 10" refX="9" refY="5" markerWidth="7" markerHeight="7" orient="auto-start-reverse">
      <path class="arrow" d="M0,0 L10,5 L0,10 z"/>
    </marker>
  </defs>"""

W, H, GAP = 260, 80, 32
# Rows from the top. Each crate: name, kind, description, main external crates.
ROWS = [
    [("asd", "bin", "command line", "clap")],
    [("asd-mcp", "native", "13 tools for agents", "rmcp · tokio"), ("asd-server", "bin", "read-only web view", "axum · react")],
    [("asd-ops", "native", "what each command does", "")],
    [("asd-knowledge", "native", "recall, lessons, one graph", "akb · oxigraph"), ("asd-telemetry", "native", "metrics, spans, export", "ureq · prost")],
    [("asd-store", "native", "items, events, claims, sync", "doltlite or rusqlite")],
    [("asd-check", "native", "runs approved checks", "sha2 · regex"), ("asd-core", "wasm", "rules, with no I/O", "")],
]
# name: (x, y, kind, description, external)
CRATES = {
    name: (90 + 320 * n if len(row) > 1 else 250, 90 + r * (H + GAP), *rest)
    for r, row in enumerate(ROWS)
    for n, (name, *rest) in enumerate(row)
}
HEIGHT = 90 + len(ROWS) * (H + GAP)
EDGES = [
    ("asd", "asd-mcp"),
    ("asd-server", "asd-ops"),
    ("asd-mcp", "asd-ops"),
    ("asd-ops", "asd-knowledge"),
    ("asd-ops", "asd-telemetry"),
    ("asd-knowledge", "asd-store"),
    ("asd-telemetry", "asd-store"),
    ("asd-store", "asd-check"),
    ("asd-store", "asd-core"),
]


def cargo_edges() -> set[tuple[str, str]]:
    out = subprocess.run(
        ["cargo", "metadata", "--format-version", "1", "--no-deps"],
        cwd=ROOT, capture_output=True, text=True, check=True,
    ).stdout
    packages = json.loads(out)["packages"]
    names = {p["name"] for p in packages}
    graph = {
        p["name"]: {d["name"] for d in p["dependencies"] if d["name"] in names and d["kind"] is None}
        for p in packages
    }

    def reach(n: str) -> set[str]:
        return set().union(*({d} | reach(d) for d in graph[n]))

    return {
        (n, d) for n in graph for d in graph[n]
        if not any(d in reach(o) for o in graph[n] if o != d)
    }


def svg() -> str:
    parts = []

    def text(x, y, s, cls, anchor="middle"):
        parts.append(f'  <text x="{x}" y="{y}" class="{cls}" text-anchor="{anchor}">{escape(s)}</text>')

    text(40, 40, "asd workspace: crates and dependencies", "title", "start")
    text(40, 62, "An arrow means “uses directly”. Yellow is a binary; blue has no I/O and builds for WebAssembly.", "sub", "start")
    for a, b in EDGES:
        (ax, ay, *_), (bx, by, *_) = CRATES[a], CRATES[b]
        x1, y1, x2, y2 = ax + W / 2, ay + H, bx + W / 2, by
        mid = (y1 + y2) / 2
        parts.append(f'  <path d="M{x1},{y1} C{x1},{mid} {x2},{mid} {x2},{y2 - 2}" class="line" marker-end="url(#arrow)"/>')
    for name, (x, y, kind, desc, ext) in CRATES.items():
        parts.append(f'  <rect x="{x}" y="{y}" width="{W}" height="{H}" rx="8" stroke-width="1.5" class="{kind}"/>')
        top = y + (30 if ext else 38)
        text(x + W / 2, top, name, "name")
        text(x + W / 2, top + 20, desc, "desc")
        if ext:
            text(x + W / 2, top + 38, ext, "ext")
    body = "\n".join(parts)
    return (
        f'<svg xmlns="http://www.w3.org/2000/svg" width="760" height="{HEIGHT}" viewBox="0 0 760 {HEIGHT}" role="img" aria-labelledby="t d">\n'
        '  <title id="t">asd crate dependency graph</title>\n'
        '  <desc id="d">The asd binary uses asd-mcp, which uses asd-ops. The asd-server binary uses asd-ops directly. asd-ops uses asd-knowledge and asd-telemetry, then asd-store, then asd-check and asd-core.</desc>'
        f'{STYLE}\n  <rect class="bg" width="100%" height="100%"/>\n{body}\n</svg>\n'
    )


def main() -> int:
    if "--check" in sys.argv:
        want = cargo_edges()
        if want != set(EDGES):
            print(f"docs/diagrams is out of date.\n  in Cargo only: {sorted(want - set(EDGES))}\n  in the diagram only: {sorted(set(EDGES) - want)}", file=sys.stderr)
            return 1
        return 0
    OUT.parent.mkdir(parents=True, exist_ok=True)
    OUT.write_text(svg(), encoding="utf-8")
    return 0


if __name__ == "__main__":
    sys.exit(main())

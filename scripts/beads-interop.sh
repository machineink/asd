#!/usr/bin/env bash
# Moves issues through the real beads CLI in both directions and compares them.
# Usage: ASD=path/to/asd BD=path/to/bd scripts/beads-interop.sh
set -euo pipefail
asd=$(realpath "${ASD:-target/debug/asd}")
bd=$(realpath "$(command -v "${BD:-bd}")")
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
unset BEADS_DIR
export ASD_ACTOR=process:interop
new() {
  mkdir "$work/$1" && cd "$work/$1"
  git init -q && git config user.name t && git config user.email t@example.com
}
# One line per issue: title, type, status, priority, parent and blockers, by title.
shape() {
  python3 -c '
import json, sys
rows = [json.loads(l) for l in open(sys.argv[1]) if l.strip()]
name = {r["id"]: r["title"] for r in rows}
for r in sorted(rows, key=lambda r: r["title"]):
    deps = sorted((d["type"], name[d["depends_on_id"]]) for d in r.get("dependencies", []))
    print(r["title"], r["issue_type"], r["status"], r["priority"], deps)' "$1"
}

new source
"$bd" init --quiet --prefix demo > /dev/null
epic=$("$bd" create "Epic" -t epic --silent)
first=$("$bd" create "First" -t task --parent "$epic" -d "Do it" --silent)
second=$("$bd" create "Second" -t feature -p 1 --parent "$epic" --silent)
"$bd" dep add "$second" "$first" > /dev/null
bug=$("$bd" create "Bug" -t bug -p 0 --silent)
"$bd" close "$bug" --reason fixed > /dev/null
"$bd" export -o "$work/before.jsonl" > /dev/null

new middle
"$asd" init > /dev/null
"$asd" import beads "$work/before.jsonl" > /dev/null
"$asd" export --format beads --out "$work/asd.jsonl" > /dev/null

new target
"$bd" init --quiet --prefix demo > /dev/null
"$bd" import "$work/asd.jsonl" > /dev/null
"$bd" export -o "$work/after.jsonl" > /dev/null

diff <(shape "$work/before.jsonl") <(shape "$work/after.jsonl")
echo "beads interop passed: $(wc -l < "$work/after.jsonl") issues"

#!/usr/bin/env bash
# Exercises an asd binary in a new repository. Usage: ASD=path/to/asd scripts/smoke-test.sh
# Approval needs a person at a terminal, so the approved path is covered by `cargo test -p asd`.
set -euo pipefail
asd=$(realpath "${ASD:-target/debug/asd}")
dir=$(mktemp -d)
trap 'rm -rf "$dir"' EXIT
cd "$dir"
export ASD_ACTOR=agent:smoke
field() { python3 -c 'import json,sys; v=json.load(sys.stdin)
for k in sys.argv[1].split("."): v=v[int(k)] if k.isdigit() else v[k]
print(v)' "$1"; }
expect() { # expect CODE command...
  local want=$1 got=0
  shift
  "$@" > /dev/null 2>&1 || got=$?
  [ "$got" = "$want" ] || { echo "expected exit $want, got $got: $*" >&2; exit 1; }
}

git init -q -b main
"$asd" version
expect 1 "$asd" ready   # no project: noProject, exit 1
"$asd" init > /dev/null
cat > plan.toml <<'T'
asd = 1
plan = "smoke"
[[missions]]
key = "m"
title = "Smoke"
[[missions.goals]]
key = "g"
title = "It works"
checks = ["true"]
[[missions.goals.tasks]]
key = "t"
title = "Try it"
T
"$asd" plan diff plan.toml > /dev/null
[ "$("$asd" status | field items)" = 0 ]
goal=$("$asd" plan apply plan.toml | tee plan.json | field items.1.id)
mission=$(field items.0.id < plan.json)
"$asd" plan apply plan.toml > /dev/null # again: updates, never duplicates
[ "$("$asd" status | field items)" = 3 ]
[ "$("$asd" ready | field total)" = 0 ]
expect 1 "$asd" approve "$mission"
expect 1 "$asd" check run "$goal"
expect 5 "$asd" claim "$(field items.2.id < plan.json)"
"$asd" note "$goal" "hello" > /dev/null
"$asd" prime | grep -q 'You are agent:smoke'
expect 1 "$asd" learn "$goal" "Releases need a clean tree"   # no bundle: noKnowledge, exit 1
"$asd" knowledge init > /dev/null
[ "$("$asd" learn "$goal" "Releases need a clean tree" | field lesson.status)" = written ]
"$asd" prime --about "does a release need a clean tree" | grep -q 'Releases need a clean tree'
[ "$("$asd" query 'ASK { ?l a asd:Lesson ; asd:learnedFrom ?g . ?g a asd:Goal }' | field boolean)" = True ]
"$asd" export --out .asd/export/work.jsonl > /dev/null
echo broken > .asd/work.db
expect 1 "$asd" doctor
"$asd" doctor --fix > /dev/null
[ "$("$asd" status | field items)" = 3 ]
if [ "$("$asd" version | field engine)" = doltlite ]; then
  "$asd" sync --remote "file://$dir/remote" > /dev/null
  mkdir clone && (cd clone && git init -q && [ "$("$asd" init --remote "file://$dir/remote" | field items)" = 3 ])
fi
echo "smoke test passed"

#!/usr/bin/env bash
# C56, C70-C74: metrics, SLOs, SLAs, the metric check and ready order.
source "$(dirname "$0")/lib.sh"
P=$(repo); cd "$P"; a init >/dev/null; MAX=6
a mission new M; M=$(j "['id']"); a goal new G --parent "$M" --check true; G=$(j "['id']")
a task new T --parent "$G" --priority 1; T=$(j "['id']"); person "$M" approve "$M" >/dev/null
a bug new "P1 bug" --severity P1 --parent "$G" --priority 3; B1=$(j "['id']"); a bug new "P3 bug" --severity P3 --parent "$G"; B3=$(j "['id']")
echo "== C72"; a levels new; expect 0 C72-new-stdout; a levels new lv.toml; expect 0 C72-new-file
a levels apply lv.toml; echo "agent apply -> $rc"; person yes levels apply lv.toml; echo "person apply (wrong answer) -> $rc"; printf '%s\n' "$out" | tail -4
person apply levels apply lv.toml; expect 0 C72-apply
a bug new "P1 after" --severity P1 --parent "$G"; B2=$(j "['id']")
echo "== C73"; a slo; expect 0 C73-slo; a sla; expect 0 C73-sla; MAX=20; a sla --text; MAX=6
echo "== C74 ready order"; a ready --text; MAX=10; printf '%s\n' "$out"; MAX=6
echo "== C56 metric check"; a check add "$G" --metric p1-fix-time; expect 0 C56-add; person "$G" approve "$G" >/dev/null; a check run "$G"; echo "metric check run -> $rc"; "$ASD" check list "$G" | python3 -c "import json,sys;[print(' ',c['kind'],c['state']) for c in json.load(sys.stdin)['checks']]"
a check add "$G" --metric nope; echo "unknown SLO -> $rc"
echo "== C70"; for f in plain otlp prometheus; do a metrics show --format $f; echo "format $f -> $rc"; done; MAX=30; a metrics show --format prometheus; printf '%s\n' "$out" | grep -v '^#' | head -20; MAX=6
echo "== C71"; a metrics push; echo "push without endpoint -> $rc"; printf '%s\n' "$out" | grep -E 'message|hint'
OTEL_EXPORTER_OTLP_ENDPOINT=http://127.0.0.1:9 a metrics push; echo "push to closed port -> $rc"; printf '%s\n' "$out" | grep -E 'message|hint'
echo "== C72 remove"; a levels remove client-p1; echo "agent remove -> $rc"; person client-p1 levels remove client-p1; echo "person remove -> $rc"; a levels remove nope; echo "remove unknown -> $rc"

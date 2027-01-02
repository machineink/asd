#!/usr/bin/env bash
# C14-C20 plan files, C23 approve success, C30-C35 reading.
source "$(dirname "$0")/lib.sh"
P=$(repo); cd "$P"; a init >/dev/null; MAX=5
echo "== C14"; a plan new; expect 0 C14-stdout; a plan new p.toml; expect 0 C14-file; a plan new p.toml; expect 2 C14-exists
a plan new p.yaml; expect 0 C14-yaml; a plan new p.json; expect 0 C14-json; a plan new x.txt --format yaml; expect 0 C14-format
a plan new y.toml --format yaml; expect 4 C14-mismatch
echo "== C15"; a plan diff p.toml; expect 0 C15; a status; echo "items after diff: $(j "['items']")"
cat p.yaml | { out=$("$ASD" plan diff - 2>&1); echo "$out" | tail -2; }
echo "== C16"; a plan apply p.toml; expect 0 C16; M=$(j "['approve'][0]")
a plan apply p.yaml; expect 0 C16-same-plan-other-format; echo "changes: $(j "[ i['change'] for i in v['items'] ]")"
sed -i 's/title = "Send the email"/title = "Send the reset email"/' p.toml
a plan apply p.toml; echo "changes: $(j "[ i['change'] for i in v['items'] ]")"
python3 - <<'PY'
s=open('p.toml').read(); i=s.index('[[missions.goals.tasks]]\nkey = "email"'); open('p.toml','w').write(s[:i])
PY
a plan apply p.toml; echo "left alone: $(j "['left_alone']")"
echo "== C20 bad files"; printf 'asd: 1\nplan: x\nplan: y\n' > bad.yaml; a plan apply bad.yaml; expect 1 C20-yaml-dup
printf '{"asd":1,"plan":"x","missions":[{"key":"m","titel":"M"}]}' > bad.json; a plan apply bad.json; expect 1 C20-json-typo
printf 'asd = 1\nplan = "x"\n' > empty.toml; a plan apply empty.toml; expect 1 C20-empty
echo "== C19"; a plan schema; expect 0 C19
echo "== C23 approve ok"; G=$(j "['items'][1]['id']" 2>/dev/null)
person "$M" approve "$M"; expect 0 C23
echo "== C17 agent edits approved goal via file"; sed -i 's/title = "Reset works end to end"/title = "Reset works"/' p.toml; a plan apply p.toml; expect 1 C17
echo "== C18"; for k in mission goal task; do :; done
ID=$("$ASD" list --kind mission | python3 -c "import json,sys;print(json.load(sys.stdin)['items'][0]['id'])")
for f in e.toml e.yaml e.json; do a plan export "$ID" --out $f; a plan diff $f; echo "export $f: $(j "[ i['change'] for i in v['items'] ]")"; done
echo "== C30-C34"; T=$("$ASD" list --kind task | python3 -c "import json,sys;print(json.load(sys.stdin)['items'][0]['id'])")
a show "$T"; expect 0 C30; a show t-zzzzz; expect 1 C30-unknown
a list --kind task --state open; expect 0 C31; a list --under "$ID"; expect 0 C31-under; a list --state nonsense; expect 4 C31-bad
a status; expect 0 C32; a status "$ID"; expect 0 C32-id
a ready --limit 1; expect 0 C34
a prime; expect 0 C33; a prime --mode plan --budget 600; expect 0 C33-plan; a prime --goal t-zzzzz; expect 1 C33-bad-goal
a prime --about "token table" --no-knowledge; expect 0 C33-about
echo "== C35"; a query 'SELECT (COUNT(*) AS ?n) WHERE { ?s ?p ?o }'; expect 0 C35

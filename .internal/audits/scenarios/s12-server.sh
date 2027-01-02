#!/usr/bin/env bash
# S01-S11: asd-server routes, SSE, security, a replaced database.
source "$(dirname "$0")/lib.sh"
SRV=${SRV:-/home/jbellone/orca/workspaces/asd/audit/target/debug/asd-server}
P=$(repo); cd "$P"; a init >/dev/null; MAX=3
a mission new M >/dev/null; M=$(j "['id']"); a goal new G --parent "$M" --check true >/dev/null; G=$(j "['id']"); a task new T --parent "$G" >/dev/null; T=$(j "['id']"); person "$M" approve "$M" >/dev/null; as agent:a claim "$T" >/dev/null
echo "== S10 outside a project"; (cd /tmp && "$SRV" --port 0; echo "[exit $?]") 2>&1 | tail -3
echo "== S01 hosts"; "$SRV" --host 0.0.0.0; echo "[exit $?] other host"; "$SRV" --host example.com --port 0; echo "[exit $?] name"
"$SRV" --port 0 > srv.out 2>&1 & PID=$!; sleep 2; cat srv.out; URL=$(grep -o 'http://[^ ]*' srv.out); echo "URL=$URL"
c() { echo "\$ curl $*"; curl -s -o /tmp/audit/body -w '%{http_code} %{content_type}\n' "$@"; head -c 220 /tmp/audit/body; echo; }
echo "== S02"; c "$URL/healthz"
echo "== S03"; for r in overview agents quality; do c "$URL/api/v1/$r"; done
echo "== S04"; c "$URL/api/v1/missions/$M"; c "$URL/api/v1/items/$T"; c "$URL/api/v1/items/t-zzzzz"; c "$URL/api/v1/nonsense"; c "$URL/api/v1/missions/$T"
echo "== S06"; c "$URL/metrics"; grep -c '^asd_' /tmp/audit/body | sed 's/^/prometheus series lines: /'
echo "== S07"; c "$URL/"; grep -o 'nonce="[a-f0-9]*"' /tmp/audit/body | head -1; A=$(grep -o '/assets/[^"]*\.js' /tmp/audit/body | head -1); c "$URL$A"; c "$URL/missions/$M"; c "$URL/nope.png"
echo "== S08 security"; c -H "Host: evil.example" "$URL/api/v1/overview"; c -X POST "$URL/api/v1/overview"; c -X DELETE "$URL/healthz"; curl -s -D - -o /dev/null "$URL/healthz" | grep -iE "content-security|x-content|referrer|cross-origin|cache-control"
c -H "Host: localhost:1" "$URL/healthz"; c -H "Host: 127.0.0.1.evil.example" "$URL/healthz"
echo "== S05 SSE"; (curl -sN --max-time 6 "$URL/api/v1/events" > /tmp/audit/sse.txt &) ; sleep 1.5; as agent:a note "$T" "progress" >/dev/null; sleep 2; as agent:a note "$T" "more" >/dev/null; sleep 3; cat /tmp/audit/sse.txt
echo "== S09 replaced database"; mkdir -p .asd/export; "$ASD" export --out .asd/export/work.jsonl >/dev/null; head -c 4096 /dev/urandom | dd of=.asd/work.db bs=1 seek=8192 conv=notrunc 2>/dev/null; c "$URL/api/v1/overview"; "$ASD" doctor --fix >/dev/null; echo "doctor --fix: $?"; sleep 1; c "$URL/api/v1/overview"; c "$URL/healthz"
kill $PID; wait $PID 2>/dev/null; echo "server exit after SIGTERM: $?"

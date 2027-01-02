#!/usr/bin/env bash
# C05, C80-C83: sync between two clones over a file:// remote, conflicts, a merge that would make a cycle.
source "$(dirname "$0")/lib.sh"
R=/tmp/audit/remote.$$.$RANDOM; A1=$(repo); A2=$(repo); MAX=5
cd "$A1"; a init >/dev/null; a mission new M; M=$(j "['id']"); a goal new G --parent "$M" --check true; G=$(j "['id']")
a task new T1 --parent "$G"; T1=$(j "['id']"); a task new T2 --parent "$G"; T2=$(j "['id']")
echo "== C80"; a sync --remote "file://$R"; expect 0 C80-first
cd "$A2"; a init --remote "file://$R"; expect 0 C05; a list --text; printf '%s\n' "$out" | head -5
echo "== C81 different fields"; cd "$A1"; a edit "$T1" --title "T1 from A1"; cd "$A2"; a edit "$T1" --priority 0; a task new "T3 from A2" --parent "$G"; T3=$(j "['id']")
a sync; expect 0 C81-A2; cd "$A1"; a sync; expect 0 C81-A1; a show "$T1"; echo "A1 sees: title=$(j "['title']") priority=$(j "['priority']")"; a show "$T3"; echo "A1 sees T3: $rc"
cd "$A2"; a sync; a show "$T1"; echo "A2 sees: title=$(j "['title']") priority=$(j "['priority']")"
echo "== C82 same field"; cd "$A1"; a edit "$T2" --title "A1 title"; a sync; cd "$A2"; a edit "$T2" --title "A2 title"; a sync; expect 5 C82-conflict
a conflict list; expect 0 C82-list; MAX=30; printf '%s\n' "$out" | head -25; MAX=5
CID=$("$ASD" conflict list | python3 -c "import json,sys;v=json.load(sys.stdin);print((v.get('conflicts') or v.get('items'))[0]['id'])"); echo "conflict id: $CID"
a conflict resolve "$CID"; echo "resolve without a side -> $rc"; a conflict resolve "$CID" --theirs; expect 0 C82-resolve; a sync; expect 0 C82-sync-after; a show "$T2"; echo "A2 title now: $(j "['title']")"
cd "$A1"; a sync; a show "$T2"; echo "A1 title now: $(j "['title']")"
echo "== C83 cycle across clones"; cd "$A1"; a dep add "$T1" --blocks "$T2"; a sync; cd "$A2"; a dep add "$T2" --blocks "$T1"; echo "A2 local dep (no cycle yet locally?) -> $rc"; a sync; echo "sync with cycle -> $rc"; printf '%s\n' "$out" | grep -E 'reason|message' | head -3
echo "== claims across machines"; cd "$A1"; as agent:x claim "$T3"; a sync; cd "$A2"; a sync; as agent:y ready --text; echo "A2 ready offers T3? $(printf '%s' "$out" | grep -c "$T3")"; as agent:y claim "$T3"; echo "A2 claim of T3 (held on A1) -> $rc"
echo "== status/doctor on both"; cd "$A1"; a doctor; echo "A1 doctor -> $rc"; cd "$A2"; a doctor; echo "A2 doctor -> $rc"

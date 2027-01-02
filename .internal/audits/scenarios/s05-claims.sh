#!/usr/bin/env bash
# C40-C44, C48: claims in detail: expiry handover, one claim per agent, tokens, closing twice.
source "$(dirname "$0")/lib.sh"
P=$(repo); cd "$P"; a init >/dev/null; MAX=3
a mission new M; M=$(j "['id']"); a goal new G --parent "$M" --check true; G=$(j "['id']")
for t in T1 T2 T3; do a task new $t --parent "$G" >/dev/null; done
person "$M" approve "$M" >/dev/null
ids=($("$ASD" list --kind task | python3 -c "import json,sys;print(' '.join(i['id'] for i in json.load(sys.stdin)['items']))")); T1=${ids[0]}; T2=${ids[1]}; T3=${ids[2]}
echo "== C42 expiry handover"; as agent:a claim "$T1" --ttl 2s; expect 0 C42-claim; as agent:a note "$T1" "half done: branch x"; sleep 3
as agent:b ready; echo "ready after expiry includes T1: $(printf '%s' "$out" | grep -c "$T1")"
as agent:b claim "$T1"; expect 0 C42; MAX=40; as agent:b prime; printf '%s' "$out" | grep -c "half done" | sed 's/^/prime shows the old note: /'; MAX=3
as agent:a close "$T1" --evidence late; expect 5 C42-old-holder
echo "== one claim per agent"; as agent:b claim; echo "agent:b claims again while holding $T1 -> exit $rc, got: $(j "['item']['id']" 2>/dev/null)"
as agent:b status; echo "agent:b holds: $(printf '%s' "$out" | python3 -c "import json,sys;v=json.load(sys.stdin);print([c['item'] for c in v['claims'] if c['actor']=='agent:b'])" 2>/dev/null)"
echo "== tokens"; as agent:c claim "$T3"; TOK=$(j "['token']"); as agent:d renew "$T3" --token "$TOK"; echo "renew with someone else's token as agent:d -> $rc"
as agent:c renew "$T3" --token wrongtoken; echo "renew with a wrong token -> $rc"
echo "== C48 close twice"; MAX=12; as agent:b close "$T1" --evidence done; expect 0 C48; as agent:b close "$T1" --evidence done; echo "close twice -> $rc"; printf '%s\n' "$out" | grep -E '"(reason|message)"'
as agent:b check run "$G"; as agent:b close "$G"; echo "close goal with open tasks -> $rc"; printf '%s\n' "$out" | grep -E '"(reason|message)"'

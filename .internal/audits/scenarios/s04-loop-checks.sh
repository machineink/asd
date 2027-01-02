#!/usr/bin/env bash
# C40-C54 agent loop, claims and checks; C25 accept.
source "$(dirname "$0")/lib.sh"
P=$(repo); cd "$P"; a init >/dev/null; MAX=4
printf '#!/bin/sh\ntest -f done.txt\n' > check.sh; printf '#!/bin/sh\nsleep 5\n' > slow.sh; chmod +x check.sh slow.sh; git add -A; git commit -qm checks
a mission new M; M=$(j "['id']"); a goal new G --parent "$M" --check ./check.sh --manual-check "Reads well?"; G=$(j "['id']")
a task new T1 --parent "$G" --priority 1; T1=$(j "['id']"); a task new T2 --parent "$G"; T2=$(j "['id']")
a bug new B --severity P2 --parent "$G"; B=$(j "['id']")
person "$M" approve "$M" >/dev/null
echo "== C40"; as agent:one claim; expect 0 C40; GOT=$(j "['id']" 2>/dev/null || j "['item']"); echo "claimed: $GOT (expected $T1, priority 1)"; TOK=$(j "['token']")
as agent:one claim; echo "second claim by same agent -> exit $rc"
echo "== C41"; as agent:two claim "$T1"; expect 5 C41-claim-taken; as agent:two close "$T1" --evidence x; expect 5 C41-close; as agent:two note "$T1" "hi"; echo "note on other's claim -> exit $rc"
as agent:two renew "$T1"; expect 5 C43-other; as agent:one renew "$T1" --ttl 30m; expect 0 C43
echo "== C42 expiry"; as agent:three claim "$T2" --ttl 2s; as agent:three note "$T2" "half done: see branch x"; sleep 3
as agent:four claim "$T2"; expect 0 C42; as agent:four show "$T2"; printf '%s' "$out" | grep -c "half done" | sed 's/^/notes visible: /'
as agent:three close "$T2" --evidence late; expect 5 C42-old-holder
echo "== C44"; as agent:four release "$T2"; expect 0 C44; as agent:one release "$T2"; echo "release unclaimed -> $rc"
as agent:two claim "$T2"; person yes release "$T2" --force; echo "force as person -> $rc"; as agent:one release "$T2" --force; expect 1 C44-force-agent
echo "== C45"; as agent:one note "$T1" "$(printf 'key AKIA%s' ABCDEFGHIJKLMNOP)"; expect 1 C45-secret; as agent:one note "$T1" "$(head -c 20000 /dev/zero | tr '\0' x)"; expect 1 C45-long
echo "== C46"; as agent:one wait "$T1" --reason "need API key"; expect 0 C46; as agent:one ready; as agent:one resume "$T1"; expect 0 C46-resume
as agent:one wait "$G" --reason x; expect 1 C46-goal; as agent:one wait "$M" --reason x; echo "mission wait -> $rc"; as agent:one resume "$M"
echo "== C47"; as agent:one cancel "$G" --reason x; expect 1 C47-approved-goal; as agent:one cancel "$B" --reason dup; expect 0 C47-bug; as agent:one reopen "$B" --reason notdup; expect 0 C47-reopen
echo "== C51 checks"; as agent:one claim "$T1"; as agent:one check run "$G"; expect 6 C51-fail
touch done.txt; as agent:one check run "$G"; echo "dirty run -> $rc"; printf '%s' "$out" | grep -o 'preliminary' | head -1
git add -A; git commit -qm work; as agent:one check run "$G"; expect 0 C51-pass
as agent:one close "$G"; echo "close goal with manual check pending -> $rc"
echo "== C53"; CK=$("$ASD" check list "$G" | python3 -c "import json,sys;print([c['id'] for c in json.load(sys.stdin)['checks'] if c['kind']=='manual'][0])"); as agent:one check pass "$G" "$CK"; expect 1 C53-agent
person yes check pass "$G" "$CK"; echo "person check pass -> $rc"
echo "== C54"; a check list "$G"; expect 0 C54
echo "new commit makes it stale:"; echo x >> README.md; git commit -qam more; a check list "$G" --text; MAX=8; printf '%s\n' "$out"; MAX=4
echo "== C48"; as agent:one close "$T1" --evidence done; expect 0 C48-task; as agent:one close "$T1" --evidence again; echo "close twice -> $rc"
as agent:one claim "$T2"; as agent:one close "$T2" --evidence done; as agent:one claim "$B"; as agent:one close "$B" --evidence fixed
as agent:one check run "$G"; as agent:one close "$G"; expect 0 C48-goal; as agent:one close "$G"; echo "close goal twice -> $rc"
echo "== C50 adding a check redrafts"; a goal new G2 --parent "$M" --check true; G2=$(j "['id']"); person "$G2" approve "$G2" >/dev/null; as agent:one check add "$G2" --command "false" --optional; a show "$G2"; echo "G2 state: $(j "['state']")"
as agent:one check add "$G2" --command "sleep 5" --timeout 1s; person "$G2" approve "$G2" >/dev/null; as agent:one check run "$G2"; printf '%s' "$out" | grep -o 'timed_out' | head -1
echo "== C49"; as agent:one usage "$T1" --model m1 --input 10 --output 5 --cost 0.01; expect 0 C49; as agent:one usage "$T1" --model "bad model!" --input 1; echo "bad model name -> $rc"
echo "== C52 unapproved check"; a goal new G3 --parent "$M" --check true; G3=$(j "['id']"); as agent:one check run "$G3"; echo "run draft goal check -> $rc $(printf '%s' "$out" | grep -o '"reason": "[a-zA-Z]*"')"
echo "== C25 accept"; person "$M" accept "$M"; echo "accept with drafts G2/G3 open -> $rc"
as agent:one cancel "$G3" --reason x; person yes cancel "$G2" --reason dropped; person "$M" accept "$M"; expect 0 C25

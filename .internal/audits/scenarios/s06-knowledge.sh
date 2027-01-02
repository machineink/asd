#!/usr/bin/env bash
# C55, C60-C64: knowledge bundle, learning, prime, mission summary.
source "$(dirname "$0")/lib.sh"
P=$(repo); cd "$P"; a init >/dev/null; MAX=6
echo "== C60"; a knowledge status; echo "status before init -> $rc"; a knowledge init knowledge; expect 0 C60-init; a knowledge status; expect 0 C60-status; grep -A2 knowledge .asd/config.toml
a knowledge init ../outside; echo "init outside repo -> $rc"
git add -A; git commit -qm bundle
a mission new M; M=$(j "['id']"); a goal new G --parent "$M" --check true; G=$(j "['id']")
echo "== C55 knowledge check"; a check add "$G" --knowledge knowledge; expect 0 C55-add; a task new T --parent "$G"; T=$(j "['id']")
person "$M" approve "$M" >/dev/null
a check run "$G"; echo "knowledge check run -> $rc $(printf '%s' "$out" | head -c 0)"; "$ASD" check list "$G" | python3 -c "import json,sys;[print(' ',c['kind'],c['state']) for c in json.load(sys.stdin)['checks']]"
echo "== C61"; a claim "$T"; a learn "$T" "Reset tokens must be single use" --about security; expect 0 C61
a learn "$T" "Reset tokens must be used only once"; echo "similar lesson -> $rc"; printf '%s\n' "$out" | head -8
a learn "$T" "Reset tokens must be used only once" --anyway; echo "--anyway -> $rc"
a learn "$T" "Tokens may be reused" --contradicts "$(ls knowledge/* -d | head -0)x"; echo "--contradicts bad ref -> $rc"
a learn "$T" "$(printf 'secret ghp_%s' 0123456789abcdefghijABCDEFGHIJ012345)"; expect 1 C61-secret
echo "== C62"; git add -A; git commit -qm lessons -q; a close "$T" --evidence done --learned "Email links expire after 15 minutes"; expect 0 C62
echo "== C63"; MAX=80; a prime --about "reset token email"; printf '%s\n' "$out" | grep -iE "lesson|know|single use|expire" | head -6; MAX=6
echo "== C64"; git add -A; git commit -qm more -q; a check run "$G"; a close "$G"; person "$M" accept "$M"; expect 0 C64-accept
ls knowledge; find knowledge -name '*.md' -newer .asd/config.toml | head; akb validate knowledge --aixf 2>/dev/null | grep -E '"(errors|warnings|valid)"'
a query 'SELECT ?c WHERE { ?c ?p ?o } LIMIT 3'; expect 0 C35-with-bundle

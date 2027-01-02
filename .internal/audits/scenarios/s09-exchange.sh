#!/usr/bin/env bash
# C84-C86: beads import/export, jsonl/beads/turtle export, restore, round trip through bd.
source "$(dirname "$0")/lib.sh"
TD=/home/jbellone/orca/workspaces/asd/audit/testdata/beads/basic.jsonl
P=$(repo); cd "$P"; a init >/dev/null; MAX=12
echo "== C84"; a import beads "$TD"; expect 0 C84; a list --text; MAX=30; printf '%s\n' "$out"; MAX=12
a import beads "$TD"; expect 0 C84-again; echo "$out" | grep -E 'created|updated|unchanged' | head -4
a status; echo "items after 2 imports: $(j "['items']")"
echo "== C85"; a export --out all.jsonl; expect 0 C85-jsonl; wc -l < all.jsonl; a export --format beads --out b.jsonl; expect 0 C85-beads; head -c 300 b.jsonl; echo
a export --format turtle --out w.ttl; expect 0 C85-turtle; head -5 w.ttl; a export --out all.jsonl; echo "export over an existing file -> $rc"
a export --format nonsense; expect 4 C85-bad
echo "== restore into a fresh project (SQLite-style move)"; Q=$(repo); cd "$Q"; a init >/dev/null; a import beads "$P/b.jsonl"; echo "import our own beads export -> $rc"; a status; echo "items: $(j "['items']")"
echo "== C86 bd round trip"; B=$(mktemp -d /tmp/audit/bd.XXXX); cd "$B"; git init -q; bd init --quiet >/dev/null 2>&1 || bd init >/dev/null 2>&1; echo "bd init -> $?"
bd import "$P/b.jsonl" 2>&1 | tail -2; bd list --json 2>/dev/null | python3 -c "import json,sys;v=json.load(sys.stdin);print('bd has', len(v), 'issues')" 2>&1
bd export -o back.jsonl >/dev/null 2>&1; echo "bd export -> $?"; R=$(repo); cd "$R"; a init >/dev/null; a import beads "$B/back.jsonl"; echo "asd import of bd's export -> $rc"; a list --text; MAX=30; printf '%s\n' "$out"

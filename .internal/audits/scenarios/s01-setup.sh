#!/usr/bin/env bash
# C01-C08: version, guide, schema, init, globals, errors.
source "$(dirname "$0")/lib.sh"
P=$(repo); cd "$P"
MAX=6
a version; expect 0 C01
a guide; expect 0 C02-index
for t in work claims checks learning plans people errors measuring service-levels sharing; do "$ASD" guide "$t" >/dev/null 2>&1; rc=$?; expect 0 "C02-topic-$t"; done
a guide claim; expect 0 C02-command
a guide nonsense; expect 4 C02-unknown
a schema; expect 0 C03; a schema claim; expect 0 C03-one; a schema nonsense; expect 4 C03-unknown
echo "== C08 outside a project"; a status; expect 1 C08; a ready; expect 1 C08-ready
a init; expect 0 C04; ls -a .asd; cat .asd/.gitignore
a init; expect 0 C04-again
echo "== C04 worktree shares .asd"; git worktree add -q ../wt-$$ 2>/dev/null; (cd ../wt-$$ && a task new X --parent g-00000; a status); 
echo "== C04 outside git"; D=$(mktemp -d /tmp/audit/nogit.XXXX); (cd "$D" && a init; ls -a)
echo "== C06 output modes"; a version --text; a --json status; MAX=3; echo "-- human without a terminal"; as human:audit task new X; expect 4 C06-human
echo "== C07"; a nonsense; expect 4 C07-cmd; a status --nonsense; expect 4 C07-flag; a show; expect 4 C07-arg; a claim --ttl banana; expect 4 C07-value

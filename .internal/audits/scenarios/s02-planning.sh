#!/usr/bin/env bash
# C10-C25: creating, planning, approving and accepting work.
source "$(dirname "$0")/lib.sh"
P=$(repo); cd "$P"; a init >/dev/null; MAX=4
echo "== C10"; a campaign new "Grow"; C=$(j "['id']"); expect 0 C10-campaign
a mission new "Alone"; M0=$(j "['id']"); expect 0 C10-mission-alone
a mission new "Under" --parent "$C"; M=$(j "['id']"); expect 0 C10-mission-under
a mission new "Bad" --parent "$M"; expect 1 C10-mission-under-mission
a task new "Bad" --parent "$M"; expect 1 C10-task-under-mission
echo "== C11"; a goal new "G" --parent "$M" --check true --manual-check "Good?"; G=$(j "['id']"); expect 0 C11
a goal new "G2" --parent "$M" --check "true && false"; expect 4 C11-shell
a goal new "G3" --parent "$C" --check true; expect 1 C11-goal-under-campaign
a goal new "G4" --parent "$M"; G4=$(j "['id']"); expect 0 C11-no-check
echo "== C12"; a task new "T1" --parent "$G" --priority 1 --owner jane --body "Do it"; T1=$(j "['id']"); expect 0 C12
a task new "T2" --parent "$G" --blocked-by "$T1"; T2=$(j "['id']"); expect 0 C12-blocked
a task new "T3" --parent "$G" --priority 9; expect 4 C12-priority-range
a ready; echo "ready before approval: $(printf '%s' "$out" | head -c 200)"
echo "== C13"; a bug new "B" --severity P1 --parent "$G" --caused-by "$T1"; B=$(j "['id']"); expect 0 C13
a bug new "B2" --severity P9; expect 1 C13-bad-severity
a bug new "B3" --severity P2; expect 0 C13-loose
a bug new "B4" --severity P2 --parent "$M0"; expect 0 C13-under-mission
echo "== C21"; a dep add "$T2" --blocks "$T1"; expect 1 C21-cycle
a dep add "$T1" --blocks "t-zzzzz"; expect 1 C21-unknown
a dep add "$T1" --blocks "$B"; expect 0 C21
echo "== C22"; a edit "$T1" --title "T1 renamed" --priority 0; expect 0 C22; a edit "$T1"; expect 4 C22-nothing
a edit "$B" --severity P0; expect 0 C22-severity; a edit "$B" --severity nonsense; expect 1 C22-bad-severity
echo "== C24 agent approve"; a approve "$M"; expect 1 C24-agent
person "$G4" approve "$G4"; expect 1 C24-no-required-check
echo "== C23 wrong answer"; person "nope" approve "$C"; expect 1 C23-wrong; a show "$M"; echo "state=$(j "['state']")"
person "$C" approve "$C"; expect 0 C23
a show "$M"; echo "mission state after approve: $(j "['state']")"
a ready --text; echo "== C25"; person "$M" accept "$M"; expect 1 C25-open-goals
a accept "$M"; expect 1 C25-agent
person "$T1" accept "$T1"; expect 1 C25-task
echo "state dump:"; a list --text; MAX=40; printf '%s\n' "$out"

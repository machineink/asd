# Shared helpers for the audit scenarios. Source this file.
#   ASD=path/to/asd (default: the audit worktree's debug build)
set -u
ASD=${ASD:-/home/jbellone/orca/workspaces/asd/audit/target/debug/asd}
export ASD_ACTOR=${ASD_ACTOR:-agent:audit}
export GIT_AUTHOR_NAME=audit GIT_AUTHOR_EMAIL=audit@example.com GIT_COMMITTER_NAME=audit GIT_COMMITTER_EMAIL=audit@example.com
# Run asd, print the command, its output (cut at $MAX lines) and the exit code. Sets $rc, $out.
MAX=${MAX:-25}
a() { echo "\$ asd $*"; out=$("$ASD" "$@" 2>&1); rc=$?; printf '%s\n' "$out" | head -n "$MAX"; echo "[exit $rc]"; }
# Same, with an actor.
as() { local who=$1; shift; echo "\$ ASD_ACTOR=$who asd $*"; out=$(ASD_ACTOR=$who "$ASD" "$@" 2>&1); rc=$?; printf '%s\n' "$out" | head -n "$MAX"; echo "[exit $rc]"; }
# A person at a terminal, typing $answer when asked.
person() { local answer=$1; shift; echo "\$ ASD_ACTOR=human:audit asd $*   (typing: $answer)"; out=$( (sleep 1; printf '%s\n' "$answer") | ASD_ACTOR=human:audit script -qec "$ASD $*" /dev/null 2>&1; echo "__rc=${PIPESTATUS[1]}"); rc=${out##*__rc=}; out=$(printf '%s' "${out%__rc=*}" | tr -d '\r'); printf '%s\n' "$out" | tail -n 8; echo "[exit $rc]"; }
# JSON field from the last output.
j() { printf '%s' "$out" | python3 -c "import json,sys; v=json.load(sys.stdin); print(eval('v'+sys.argv[1]))" "$1"; }
# Expect an exit code; report PASS/FAIL with a label.
expect() { if [ "$rc" = "$1" ]; then echo "PASS $2"; else echo "FAIL $2 (wanted exit $1, got $rc)"; fi; }
# A fresh git repository with one commit.
repo() { local d; d=$(mktemp -d /tmp/audit/p.XXXX); git -C "$d" init -q; echo "# x" > "$d/README.md"; git -C "$d" add -A; git -C "$d" commit -qm init; echo "$d"; }

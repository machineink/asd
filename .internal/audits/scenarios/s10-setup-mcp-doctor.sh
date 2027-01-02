#!/usr/bin/env bash
# C90-C92: setup for each harness, the MCP server over stdio, doctor on healthy and damaged projects.
source "$(dirname "$0")/lib.sh"
P=$(repo); cd "$P"; MAX=4
echo "== C90"; for h in pi claude-code codex cursor generic; do a setup $h; echo "setup $h -> $rc"; done; a setup nonsense; expect 4 C90-unknown
a setup claude-code --write; echo "setup claude-code --write -> $rc"; a setup pi --write; expect 0 C90-pi-write; cat .pi/settings.json; a setup pi --write; echo "again: changed=$(j "['changed']")"
echo "== C91 mcp"; a init >/dev/null; a mission new M >/dev/null; M=$(j "['id']"); a goal new G --parent "$M" --check true >/dev/null; G=$(j "['id']"); a task new T --parent "$G" >/dev/null; T=$(j "['id']"); person "$M" approve "$M" >/dev/null
python3 - "$ASD" "$G" "$T" <<'PY'
import json, subprocess, sys
asd, G, T = sys.argv[1:]
def session(args, calls):
    p = subprocess.Popen([asd, "--actor", "agent:mcp", "mcp", *args], stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)
    msgs = [{"jsonrpc":"2.0","id":0,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"audit","version":"0"}}},
            {"jsonrpc":"2.0","method":"notifications/initialized"},
            {"jsonrpc":"2.0","id":1,"method":"tools/list"}]
    for i,(name,a) in enumerate(calls): msgs.append({"jsonrpc":"2.0","id":10+i,"method":"tools/call","params":{"name":name,"arguments":a}})
    out, err = p.communicate("\n".join(json.dumps(m) for m in msgs)+"\n", timeout=120)
    return {r.get("id"): r for r in map(json.loads, filter(None, out.splitlines()))}, err
calls = [("asd_prime",{}),("asd_ready",{}),("asd_show",{"id":T}),("asd_status",{}),("asd_claim",{"id":T}),("asd_note",{"id":T,"note":"mcp note"}),
         ("asd_check",{"goal":G}),("asd_close",{"id":T,"evidence":"done"}),("asd_close",{"id":T,"evidence":"done"}),("asd_bug",{"title":"B","severity":"P2","parent":G}),
         ("asd_create",{"plan":{"asd":1,"plan":"mcp","tasks":[{"key":"x","title":"X","parent":G}]}}),("asd_wait",{"id":T,"reason":"r"}),("asd_release",{"id":T}),("asd_learn",{"id":T,"lesson":"L"}),
         ("asd_approve",{"id":G}),("asd_show",{"id":"../../etc/passwd"})]
r, err = session([], calls)
tools = [t["name"] for t in r[1]["result"]["tools"]]
print("tools:", len(tools), tools)
for i,(name,a) in enumerate(calls):
    x = r.get(10+i, {}); res = x.get("result", {}); e = x.get("error")
    text = (res.get("content") or [{}])[0].get("text","")[:140].replace("\n"," ")
    print(f"{name:12} isError={res.get('isError')} rpcError={e and e.get('message')} :: {text}")
ro, _ = session(["--read-only"], [("asd_claim",{"id":T})])
print("read-only tools:", [t["name"] for t in ro[1]["result"]["tools"]])
print("read-only claim:", ro.get(10,{}).get("error") or ro.get(10,{}).get("result",{}).get("isError"))
PY
echo "== C92 doctor"; a doctor; expect 0 C92-healthy; a export --out .asd/export/work.jsonl >/dev/null; mkdir -p .asd/export; a export --out .asd/export/work.jsonl
cp .asd/work.db /tmp/audit/work.db.bak; head -c 4096 /dev/urandom | dd of=.asd/work.db bs=1 seek=8192 conv=notrunc 2>/dev/null
a status; echo "status on damaged -> $rc"; a doctor; echo "doctor (no fix) on damaged -> $rc"; MAX=12; printf '%s\n' "$out"; a doctor --fix; echo "doctor --fix -> $rc"; printf '%s\n' "$out"; a status; echo "status after fix -> $rc items=$(j "['items']" 2>/dev/null)"

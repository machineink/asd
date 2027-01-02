"""Drive `asd mcp` one request at a time. Usage: mcp_seq.py ASD GOAL TASK"""
import json, subprocess, sys
asd, G, T = sys.argv[1:4]
p = subprocess.Popen([asd, "--actor", "agent:mcp", "mcp"], stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True, bufsize=1)
n = 0
def rpc(method, params=None, notify=False):
    global n
    n += 1
    m = {"jsonrpc": "2.0", "method": method, **({"params": params} if params is not None else {})}
    if not notify: m["id"] = n
    p.stdin.write(json.dumps(m) + "\n"); p.stdin.flush()
    if notify: return None
    while True:
        r = json.loads(p.stdout.readline())
        if r.get("id") == n: return r
def call(name, args):
    r = rpc("tools/call", {"name": name, "arguments": args})
    res = r.get("result", {}); text = (res.get("content") or [{}])[0].get("text", "")
    print(f"{name:12} isError={res.get('isError')} :: {text[:150]}".replace("\n", " "))
    return res
rpc("initialize", {"protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": {"name": "audit", "version": "0"}})
rpc("notifications/initialized", notify=True)
call("asd_claim", {"id": T})
call("asd_note", {"id": T, "text": "mcp note"})
call("asd_check", {"goal": G})
call("asd_learn", {"id": T, "text": "MCP lessons are written too"})
call("asd_close", {"id": T, "evidence": "done"})
call("asd_close", {"id": T, "evidence": "done"})
call("asd_wait", {"id": T, "reason": "r"})
call("asd_create", {"plan": {"asd": 1, "plan": "mcp", "goals": [{"key": "g2", "title": "G2", "parent": "nope"}]}})
call("asd_create", {"plan": {"asd": 1, "plan": "mcp2", "missions": [{"key": "m", "title": "M", "goals": [{"key": "g", "title": "G", "checks": ["true"]}]}]}, "preview": True})
call("asd_show", {"id": T, "extra": 1})
p.stdin.close(); p.wait(timeout=30)

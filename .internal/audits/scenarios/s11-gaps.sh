#!/usr/bin/env bash
# C33 budget, C44 force release, C53 person check pass, C51 stale, C71 push to a listener.
source "$(dirname "$0")/lib.sh"
P=$(repo); cd "$P"; a init >/dev/null; MAX=4
a mission new M >/dev/null; M=$(j "['id']"); a goal new G --parent "$M" --check true --manual-check "Reads well?" >/dev/null; G=$(j "['id']"); a task new T --parent "$G" --body "$(head -c 30000 /dev/zero | tr '\0' y | head -c 15000)" >/dev/null; T=$(j "['id']"); person "$M" approve "$M" >/dev/null
as agent:a claim "$T" >/dev/null; for b in 600 2000; do n=$(ASD_ACTOR=agent:a "$ASD" prime --budget $b | wc -c); echo "C33 prime --budget $b -> $n bytes (limit $((b*4)))"; done
echo "== C44"; person "$T" release "$T" --force; expect 0 C44-force; a show "$T"; echo "state after force release: $(j "['state']")"
echo "== C53"; CK=$("$ASD" check list "$G" | python3 -c "import json,sys;print([c['id'] for c in json.load(sys.stdin)['checks'] if c['kind']=='manual'][0])"); person "$CK" check pass "$G" "$CK"; expect 0 C53-person
a check run "$G"; "$ASD" check list "$G" | python3 -c "import json,sys;[print('  now',c['kind'],c['state']) for c in json.load(sys.stdin)['checks']]"
echo x >> README.md; git commit -qam next; "$ASD" check list "$G" | python3 -c "import json,sys;[print('  after commit',c['kind'],c['state']) for c in json.load(sys.stdin)['checks']]"
echo "== C71"; python3 -c "
import http.server,threading,sys
class H(http.server.BaseHTTPRequestHandler):
    def do_POST(s):
        n=int(s.headers.get('content-length',0)); s.rfile.read(n); print('collector got', s.path, n, 'bytes', flush=True); s.send_response(200); s.send_header('content-type','application/x-protobuf'); s.end_headers()
    def log_message(*a): pass
srv=http.server.HTTPServer(('127.0.0.1',4319),H); t=threading.Thread(target=srv.serve_forever,daemon=True); t.start()
import time; time.sleep(8)" & sleep 1
OTEL_EXPORTER_OTLP_ENDPOINT=http://127.0.0.1:4319 a metrics push; expect 0 C71-push; wait

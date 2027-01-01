#!/usr/bin/env python3
"""What a real OpenTelemetry Collector and Prometheus receive is what the log says.

    scripts/telemetry-test.py path/to/asd        # needs Docker, on Linux

It works a small project, pushes its metrics twice, restores the project from its export into an
empty folder, calculates them again, and compares every series.
"""

import json
import os
import pty
import re
import shutil
import subprocess
import sys
import tempfile
import time
import urllib.parse
import urllib.request

# By digest, so that what ran yesterday runs today.
COLLECTOR = "otel/opentelemetry-collector-contrib:0.159.0@sha256:1f2c54a30e713fac6b3ae77a1ec84010c2007e29ced8ec666214fc2f6739c1cc"
PROMETHEUS = "prom/prometheus:v3.13.7@sha256:51c6c8c4b7866c76507995b1a16559e32ea8e96a75f77aba60d681ff40a973b9"
HERE = os.path.dirname(os.path.abspath(__file__))
ASD = os.path.abspath(sys.argv[1] if len(sys.argv) > 1 else "target/debug/asd")
ENV = {k: v for k, v in os.environ.items() if not k.startswith(("ASD_", "OTEL_"))}
PLAN = """
asd = 1
plan = "telemetry-test"
[[missions]]
key = "m"
title = "Private title"
[[missions.goals]]
key = "g"
title = "Private goal"
checks = ["test -f done.txt"]
[[missions.goals.tasks]]
key = "t"
title = "Private task"
"""


LEVELS = """
[[slo]]
id = "first-time"
events = "goal.closed"
good = "first_pass"
target = 0.9
window = "28d"
min_events = 1
[[sla]]
id = "client"
customer = "Private customer"
respond = "1s"
"""


def run(*args, code=0, env={}):
    p = subprocess.run([ASD, *args], env={**ENV, "ASD_ACTOR": "agent:private", **env}, capture_output=True, text=True)
    assert p.returncode == code, f"asd {' '.join(args)}: {p.returncode}\n{p.stdout}{p.stderr}"
    return p.stdout


def asd(*args, **k):
    return json.loads(run(*args, **k))


def person(*args, answer):
    pid, fd = pty.fork()
    if pid == 0:
        os.execve(ASD, [ASD, *args], ENV)
    out, sent = b"", False
    while True:
        try:
            chunk = os.read(fd, 4096)
        except OSError:
            break
        if not chunk:
            break
        out += chunk
        if not sent and b"to confirm: " in out:
            os.write(fd, answer.encode() + b"\n")
            sent = True
    assert os.waitstatus_to_exitcode(os.waitpid(pid, 0)[1]) == 0, out.decode(errors="replace")


def git(*args):
    subprocess.run(["git", "-c", "user.name=Test", "-c", "user.email=test@example.com", *args], check=True)


def until(what, f, seconds=60):
    end = time.monotonic() + seconds
    while True:
        try:
            if v := f():
                return v
        except OSError:
            pass
        if time.monotonic() > end:
            sys.exit(f"gave up waiting for {what}")
        time.sleep(0.5)


def get(url):
    with urllib.request.urlopen(url, timeout=5) as r:
        return r.read().decode()


def series(request):
    """Every series of an export request, by name and labels, without the time it was sent."""
    out = {}
    for r in request["resourceMetrics"]:
        for s in r["scopeMetrics"]:
            for m in s["metrics"]:
                for kind in ("sum", "gauge", "histogram"):
                    for p in m.get(kind, {}).get("dataPoints", []):
                        labels = tuple(sorted((a["key"], a["value"]["stringValue"]) for a in p.get("attributes", [])))
                        number = p.get("asDouble", p.get("asInt", 0))
                        out[m["name"], labels] = {
                            "kind": kind,
                            "unit": m.get("unit", ""),
                            "value": float(number),
                            "start": int(p.get("startTimeUnixNano", 0)),
                            "count": int(p.get("count", 0)),
                            "sum": float(p.get("sum", 0)),
                            "buckets": [int(b) for b in p.get("bucketCounts", [])],
                        }
    return out


def lines(path):
    with open(path) as f:
        return [json.loads(l) for l in f if l.endswith("\n")]


def names(text):
    """Names of the samples in Prometheus's text format."""
    return {re.split(r"[{ ]", l)[0] for l in text.splitlines() if l and l[0] != "#"}


def work(folder):
    """A mission from plan to accepted, and a bug found afterwards."""
    os.chdir(folder)
    git("init", "-q", "-b", "main")
    git("config", "user.name", "Test")
    asd("init")
    open("plan.toml", "w").write(PLAN)
    mission, goal, task = [i["id"] for i in asd("plan", "apply", "plan.toml")["items"]]
    person("approve", mission, answer=mission)
    open("levels.toml", "w").write(LEVELS)
    person("levels", "apply", "levels.toml", answer="apply")
    asd("claim")
    asd("check", "run", goal, code=6)
    asd("usage", task, "--model", "scripted", "--input", "1200", "--output", "34", "--cost", "0.25")
    open("done.txt", "w").write("done\n")
    git("add", ".")
    git("commit", "-qm", "work")
    asd("close", task, "--evidence", "private words")
    asd("check", "run", goal)
    asd("close", goal)
    person("accept", mission, answer=mission)
    asd("bug", "new", "Private bug", "--severity", "P1", "--caused-by", mission)
    time.sleep(1.1)
    assert [s["breaches"] for s in asd("sla")["slas"]] == [1]


def start(out, name, image, mounts, *args):
    subprocess.run(["docker", "rm", "-f", name], capture_output=True)
    volumes = [x for m in mounts for x in ("-v", m)]
    subprocess.run(["docker", "run", "-d", "--name", name, "--network", "host", *volumes, image, *args], check=True, stdout=subprocess.DEVNULL)


def main():
    root = tempfile.mkdtemp()
    a, b, out = (os.path.join(root, n) for n in "abo")
    for d in (a, b, out):
        os.mkdir(d)
    os.chmod(root, 0o755)
    os.chmod(out, 0o777)  # the collector runs as a user of its own
    try:
        start(out, "asd-otel", COLLECTOR, [f"{HERE}/telemetry/collector.yaml:/c.yaml:ro", f"{out}:/out"], "--config=/c.yaml")
        start(out, "asd-prom", PROMETHEUS, [f"{HERE}/telemetry/prometheus.yml:/etc/prometheus/prometheus.yml:ro"])
        work(a)
        to = {"OTEL_EXPORTER_OTLP_ENDPOINT": "http://127.0.0.1:4318"}
        # Any answer, even an error, means it is listening.
        until("the collector", lambda: subprocess.run(["curl", "-s", "-o", "/dev/null", to["OTEL_EXPORTER_OTLP_ENDPOINT"]]).returncode == 0)
        first = asd("metrics", "push", env=to)
        second = asd("metrics", "push", env=to)
        assert first["refused"] == 0 and first["spans"] > 0, first
        assert second["spans"] == 0, f"spans were sent twice: {second}"
        got = until("both pushes", lambda: (l := lines(f"{out}/metrics.jsonl")) and len(l) >= 2 and l)

        # The same project, from nothing but its export.
        run("export", "--out", f"{root}/work.jsonl")
        shutil.copytree(f"{a}/.asd", f"{b}/.asd", ignore=shutil.ignore_patterns("*.db*", ".*.db*", "*.lock"))
        os.makedirs(f"{b}/.asd/export", exist_ok=True)
        shutil.copy(f"{root}/work.jsonl", f"{b}/.asd/export/work.jsonl")
        os.chdir(b)
        git("init", "-q", "-b", "main")
        asd("doctor", "--fix")
        want = series(json.loads(run("metrics", "show", "--format", "otlp")))
        assert len(want) >= 15, want
        for n, l in enumerate(got):
            have = series(l)
            for k in want.keys() | have.keys():
                assert want.get(k) == have.get(k), f"push {n + 1}, {k}:\n  log       {want.get(k)}\n  collector {have.get(k)}"

        spans = [s for l in until("spans", lambda: lines(f"{out}/traces.jsonl")) for r in l["resourceSpans"] for c in r["scopeSpans"] for s in c["spans"]]
        assert len(spans) == first["spans"] and len({s["traceId"] for s in spans}) == 1, spans
        roots = [s["name"] for s in spans if not s.get("parentSpanId")]
        assert roots == ["asd.mission"], roots
        everything = open(f"{out}/metrics.jsonl").read() + open(f"{out}/traces.jsonl").read()
        assert "rivate" not in everything, "something a person or agent wrote was sent"

        # Prometheus reads the collector, and asd's own text has the same names.
        text = run("metrics", "show", "--format", "prometheus")
        promtool = ["docker", "run", "--rm", "-i", "--entrypoint", "promtool", PROMETHEUS, "check", "metrics"]
        p = subprocess.run(promtool, input=text, capture_output=True, text=True)
        assert p.returncode == 0, p.stdout + p.stderr
        scraped = names(get("http://127.0.0.1:8889/metrics")) - {"target_info", "otel_scope_info"}
        assert names(text) == scraped, f"only asd: {names(text) - scraped}\nonly the collector: {scraped - names(text)}"
        q = "http://127.0.0.1:9090/api/v1/query?" + urllib.parse.urlencode({"query": "asd_bug_opened_total"})
        r = until("Prometheus", lambda: json.loads(get(q))["data"]["result"])
        assert r[0]["metric"]["severity"] == "P1" and r[0]["value"][1] == "1", r
        print(f"{len(want)} series and {len(spans)} spans: the collector, Prometheus and a restored copy agree")
    except BaseException:
        for n in ("asd-otel", "asd-prom"):
            subprocess.run(["docker", "logs", "--tail", "30", n])
        raise
    finally:
        for n in ("asd-otel", "asd-prom"):
            subprocess.run(["docker", "rm", "-f", n], capture_output=True)
        os.chdir("/")


if __name__ == "__main__":
    main()

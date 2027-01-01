#!/usr/bin/env python3
"""Take an installed asd through a whole mission: plan, approve, claim, check, close, accept.

    scripts/install-test.py [path/to/asd] [expected-version] [path/to/asd-server]

The default is the asd on PATH. With asd-server, its web view, API and metrics must answer too.

A person's steps run at a real (pseudo) terminal, as they must.
"""

import json
import os
import pty
import re
import select
import shutil
import subprocess
import sys
import tempfile
import time
import urllib.request

found = shutil.which(sys.argv[1] if len(sys.argv) > 1 else "asd")
if not found:
    sys.exit("asd was not found")
# Not realpath: a package manager's link is part of what is being tested.
ASD = os.path.abspath(found)
SERVER = os.path.abspath(sys.argv[3]) if len(sys.argv) > 3 else None
ENV = {k: v for k, v in os.environ.items() if not k.startswith("ASD_")}
PLAN = """
asd = 1
plan = "install-test"
[[missions]]
key = "m"
title = "Install test"
[[missions.goals]]
key = "g"
title = "The file exists"
checks = ["test -f done.txt"]
[[missions.goals.tasks]]
key = "t"
title = "Create the file"
"""


def agent(*args, code=0):
    p = subprocess.run([ASD, *args], env={**ENV, "ASD_ACTOR": "agent:test"}, capture_output=True, text=True)
    if p.returncode != code:
        sys.exit(f"asd {' '.join(args)}: expected exit {code}, got {p.returncode}\n{p.stdout}{p.stderr}")
    return json.loads(p.stdout)


def person(*args, answer):
    pid, fd = pty.fork()
    if pid == 0:
        os.execve(ASD, [ASD, *args], ENV)
    out, sent, end = b"", False, time.monotonic() + 60
    while time.monotonic() < end:
        if not select.select([fd], [], [], 1)[0]:
            continue
        try:
            chunk = os.read(fd, 4096)
        except OSError:  # Linux reports the end of a terminal as an error
            break
        if not chunk:
            break
        out += chunk
        if not sent and re.search(rb"to confirm: ", out):
            os.write(fd, answer.encode() + b"\n")
            sent = True
    else:
        os.kill(pid, 9)
    if os.waitstatus_to_exitcode(os.waitpid(pid, 0)[1]) != 0:
        sys.exit(f"asd {' '.join(args)} failed:\n{out.decode(errors='replace')}")


def serve(path):
    """Start the server on this project, read a little of everything, and stop it."""
    p = subprocess.Popen([path, "--port", "0"], env=ENV, stdout=subprocess.PIPE, text=True)
    try:
        url = re.search(r"http://[0-9.:]+", p.stdout.readline())[0]
        # Never through a proxy: it is this machine.
        ask = urllib.request.build_opener(urllib.request.ProxyHandler({}))
        get = lambda at: ask.open(url + at, timeout=10).read().decode()
        assert json.loads(get("/healthz"))["ok"]
        assert "asd_items{" in get("/metrics")
        assert json.loads(get("/api/v1/overview"))["done"][0]["title"] == "Install test"
        page = get("/")
        assert '<div id="root">' in page, page
        for asset in re.findall(r'(?:src|href)="(/assets/[^"]+)"', page):
            assert len(get(asset)) > 1000, asset
    finally:
        p.terminate()
        assert p.wait(10) == 0
    print(f"{path}: the web view, the API and metrics work")


def git(*args):
    subprocess.run(["git", "-c", "user.name=Test", "-c", "user.email=test@example.com", *args], check=True)


version = agent("version")
if len(sys.argv) > 2 and sys.argv[2] and version["version"] != sys.argv[2]:
    sys.exit(f"asd reports {version['version']}, expected {sys.argv[2]}")
with tempfile.TemporaryDirectory() as d:
    os.chdir(d)
    git("init", "-q", "-b", "main")
    git("config", "user.name", "Test")
    agent("init")
    agent("knowledge", "init")
    open("plan.toml", "w").write(PLAN)
    mission, goal, task = [i["id"] for i in agent("plan", "apply", "plan.toml")["items"]]
    agent("claim", task, code=5)  # not approved yet
    person("approve", mission, answer=mission)
    assert agent("claim")["item"]["id"] == task
    agent("check", "run", goal, code=6)  # the work is not done yet
    open("done.txt", "w").write("done\n")
    git("add", ".")
    git("commit", "-qm", "work")
    agent("check", "run", goal)
    r = agent("close", task, "--evidence", "created the file", "--learned", "The check looks at the top folder")
    assert r["lesson"]["status"] == "written", r
    git("add", ".")
    git("commit", "-qm", "lesson")
    agent("check", "run", goal)
    agent("close", goal)
    person("accept", mission, answer=mission)
    assert agent("show", mission)["state"] == "closed"
    p = subprocess.run([ASD, "prime", "--about", "which top folder does the check use"], env=ENV, capture_output=True, text=True)
    assert "The check looks at the top folder" in p.stdout, p
    assert os.path.exists(f"knowledge/memories/mission-{mission}.md")
    assert agent("doctor")["ok"]
    if len(sys.argv) > 3:
        serve(SERVER)
    os.chdir("/")
print(f"{ASD} {version['version']} ({version['engine']}): plan, approve, claim, check, learn, close and accept all work")

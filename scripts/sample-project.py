#!/usr/bin/env python3
"""Make a small project with some of everything in it, for the web view's tests and for looking at.

    python3 scripts/sample-project.py path/to/asd NEW_FOLDER

Prints the IDs as JSON. A person approves things at a terminal, so this pretends to be one.
"""
import json
import os
import pathlib
import pty
import subprocess
import sys
import time

ASD = os.path.abspath(sys.argv[1])
TOP = pathlib.Path(sys.argv[2])
ENV = {k: v for k, v in os.environ.items() if not k.startswith(("ASD_", "OTEL_"))}

PLAN = """
asd = 1
plan = "sample"

[[missions]]
key = "signin"
title = "People sign in with their company account"
body = "Replace the password form.\\n\\n**Not** in scope: mobile."
[[missions.goals]]
key = "works"
title = "Signing in works with two providers"
checks = [{ run = "true" }, { ask = "Does signing in feel quick?" }]
[[missions.goals.tasks]]
key = "flow"
title = "Redirect to the provider and back"
priority = 1
[[missions.goals.tasks]]
key = "session"
title = "Keep the session for a day"
blocked_by = ["flow"]
[[missions.goals.tasks]]
key = "copy"
title = "Words for when it fails"
[[missions.goals]]
key = "docs"
title = "The manual explains it"
checks = [{ run = "false" }, { metric = "fix-time", optional = true }]
[[missions.goals.tasks]]
key = "guide"
title = "Write the setup page"
[[missions.goals]]
key = "old"
title = "The password form is gone"
checks = [{ run = "true" }]
[[missions.goals.tasks]]
key = "remove"
title = "Remove the form"

[[missions]]
key = "export"
title = "Customers export their data"
[[missions.goals]]
key = "csv"
title = "An export opens in a spreadsheet"
checks = [{ run = "true" }]
[[missions.goals.tasks]]
key = "write"
title = "Write the file"

[[missions]]
key = "next"
title = "Search finds old orders"
[[missions.goals]]
key = "find"
title = "Orders from 2019 show up"
checks = [{ run = "true" }]
[[missions.goals.tasks]]
key = "index"
title = "Index the archive"
"""
LEVELS = """
[[slo]]
id = "fix-time"
events = "bug.closed"
where = { severity = ["P1", "P2"] }
good = "time_to_claim <= 1s"
target = 0.5
window = "28d"
min_events = 2

[[slo]]
id = "first-time"
events = "goal.closed"
good = "first_pass"
target = 0.9
window = "28d"

[[sla]]
id = "example-p1"
customer = "Example client"
where = { severity = "P1" }
respond = "1s"
resolve = "24h"
pause_in = ["waiting"]
"""


def asd(*args, actor="agent:builder", code=0):
    p = subprocess.run([ASD, *args], cwd=TOP, env={**ENV, "ASD_ACTOR": actor}, capture_output=True, text=True)
    if p.returncode != code:
        sys.exit(f"asd {' '.join(args)}: {p.returncode}\n{p.stdout}{p.stderr}")
    return json.loads(p.stdout)


def person(*args, answer):
    pid, fd = pty.fork()
    if pid == 0:
        os.chdir(TOP)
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
    if os.waitstatus_to_exitcode(os.waitpid(pid, 0)[1]) != 0:
        sys.exit(out.decode(errors="replace"))


def git(*args):
    subprocess.run(["git", "-c", "user.name=Jane", "-c", "user.email=jane@example.com", *args], cwd=TOP, check=True)


def work(item, actor="agent:builder"):
    """Claim something and close it."""
    token = asd("claim", item, actor=actor)["token"]
    asd("close", item, "--token", token, "--evidence", "Done, with a test.", actor=actor)


TOP.mkdir(parents=True)
git("init", "-q", "-b", "main")
git("config", "user.name", "Jane")
git("config", "user.email", "jane@example.com")
asd("init")
(TOP / "plan.toml").write_text(PLAN)
(TOP / "levels.toml").write_text(LEVELS)
git("add", ".")
git("commit", "-qm", "Start")
ids = {i["key"]: i["id"] for i in asd("plan", "apply", "plan.toml")["items"]}
person("approve", ids["signin"], answer=ids["signin"])
person("approve", ids["export"], answer=ids["export"])
person("levels", "apply", "levels.toml", answer="apply")

# One goal met, one failing, one in the middle.
work(ids["remove"])
asd("check", "run", ids["old"])
asd("close", ids["old"])
asd("check", "run", ids["docs"], code=6)
asd("usage", ids["remove"], "--model", "example-large", "--input", "48210", "--output", "3920", "--cost", "0.31")
asd("check", "run", ids["works"])
asd("claim", ids["flow"], "--ttl", "30d")
asd("note", ids["flow"], "The second provider sends the email in another field.")
token = asd("claim", ids["copy"], actor="agent:writer")["token"]
asd("wait", ids["copy"], "--token", token, "--reason", "Which tone: formal, or as on the home page?", actor="agent:writer")
asd("claim", ids["guide"], "--ttl", "1s", actor="agent:gone")

# The second mission is done and accepted, and then a bug is found in it.
work(ids["write"], actor="agent:exporter")  # agent:builder holds flow, and works on one at a time
asd("check", "run", ids["csv"])
asd("close", ids["csv"])
person("accept", ids["export"], answer=ids["export"])
asd("bug", "new", "Names with an accent come out wrong", "--severity", "P2", "--caused-by", ids["write"])

# A page must show these as they are.
ids["hostile"] = asd("bug", "new", "<img src=x onerror=alert(1)>", "--severity", "P3", "--parent", ids["signin"],
                     "--body", "[click](javascript:alert(1)) <script>alert(2)</script>\n\u202egnp.exe")["id"]
ids["late"] = asd("bug", "new", "Signing in twice logs you out", "--severity", "P1", "--parent", ids["signin"])["id"]
time.sleep(1.1)
print(json.dumps(ids))

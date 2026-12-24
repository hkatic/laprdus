"""Tests of scripts/testflight_distribute.py against a server on this machine
that stands in for App Store Connect, and of the workflows that run it.

    python tests/nightly/test_testflight_distribute.py

What is covered:
- --state says whether App Store Connect has a build, so that a nightly that is
  run again does not upload its number a second time;
- a build goes to its groups once, is given its notes and is submitted, and a
  run repeated for the same build does only what is still to be done;
- a request that fails for a while is sent again, one that is refused is not;
- the workflows hand their scripts nothing in a variable that bash keeps for
  itself (GROUPS was the user's group ids, not the TestFlight groups).

Nothing leaves this machine, and no key is needed: the token is a stub.
"""
import contextlib
import importlib.util
import io
import json
import os
import re
import sys
import threading
import urllib.parse
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
spec = importlib.util.spec_from_file_location(
    "testflight_distribute", os.path.join(ROOT, "scripts", "testflight_distribute.py"))
script = importlib.util.module_from_spec(spec)
spec.loader.exec_module(script)

failures = []


def check(name, ok, detail=None):
    print("%s %s%s" % ("ok  " if ok else "FAIL", name, "" if ok or detail is None else ": %r" % (detail,)))
    if not ok:
        failures.append(name)


class Store:
    """What App Store Connect holds, and what was asked of it."""

    def __init__(self, states=("VALID",)):
        # Of the builds with the number, one entry an answer; the last stays.
        # None: no build yet; a tuple: several builds
        self.states = list(states)
        self.encryption = False  # the build's answer; None: it has none
        self.in_groups = set()
        self.notes = None
        self.submitted = False
        self.asked = []
        self.faults = {}  # (method, a part of the path): the faults to answer with first

    def answer(self, method, path, params, body):
        states = self.states[0] if isinstance(self.states[0], tuple) else (self.states[0],)
        builds = [{"id": "B%d" % (len(states) - i),
                   "attributes": {"processingState": state, "usesNonExemptEncryption": self.encryption}}
                  for i, state in enumerate(states) if state]
        if path == "/v1/apps":
            return 200, {"data": [{"id": "A1", "attributes": {"bundleId": "org.example.app", "name": "Example"}}]}
        if path == "/v1/builds" and "filter[betaGroups]" in params:
            return 200, {"data": builds if params["filter[betaGroups]"] in self.in_groups else []}
        if path == "/v1/builds":
            if len(self.states) > 1:
                self.states.pop(0)
            return 200, {"data": builds if params["filter[version]"] == "41.7" else []}
        if path == "/v1/builds/B1" and method == "PATCH":
            if self.encryption is not None:
                return 409, {"errors": ["You cannot update when the value is already set."]}
            self.encryption = body["data"]["attributes"]["usesNonExemptEncryption"]
            return 200, {}
        if path == "/v1/builds/B1/betaBuildLocalizations":
            return 200, {"data": [{"id": "L1", "attributes": {"locale": "en-US"}}] if self.notes else []}
        if path in ("/v1/betaBuildLocalizations", "/v1/betaBuildLocalizations/L1"):
            self.notes = body["data"]["attributes"]["whatsNew"]
            return 201, {}
        if path == "/v1/builds/B1/buildBetaDetail":
            return 200, {"data": {"id": "D1"}}
        if path == "/v1/apps/A1/betaGroups":
            return 200, {"data": [
                {"id": "G1", "attributes": {"name": "Testers", "isInternalGroup": False}},
                {"id": "G2", "attributes": {"name": "Friends", "isInternalGroup": False}},
                {"id": "G3", "attributes": {"name": "Team", "isInternalGroup": True, "hasAccessToAllBuilds": True}}]}
        match = re.fullmatch("/v1/betaGroups/(G.)/relationships/builds", path)
        if match and method == "POST":
            if match.group(1) in self.in_groups:
                return 409, {"errors": ["in the group already"]}
            self.in_groups.add(match.group(1))
            return 204, None
        if path == "/v1/betaAppReviewSubmissions":
            if self.submitted:
                return 409, {"errors": ["submitted already"]}
            self.submitted = True
            return 201, {}
        return 200, {}


class Handler(BaseHTTPRequestHandler):
    store = None

    def handle_any(self):
        length = int(self.headers.get("Content-Length") or 0)
        body = json.loads(self.rfile.read(length)) if length else None
        url = urllib.parse.urlsplit(self.path)
        store = self.store
        store.asked.append((self.command, url.path))
        fault = None
        for (method, part), faults in store.faults.items():
            if method == self.command and part in url.path and faults:
                fault = faults.pop(0)
        if fault == "drop":  # the connection ends without an answer
            self.close_connection = True
            return
        if fault == "cut":  # a gateway's error page that ends too early
            self.close_connection = True
            self.send_response(502)
            self.send_header("Content-Length", "500")
            self.end_headers()
            self.wfile.write(b"<html>")
            return
        code, answer = (fault, {"errors": ["a fault"]}) if isinstance(fault, int) else store.answer(
            self.command, url.path, dict(urllib.parse.parse_qsl(url.query)), body)
        if fault == "lost":  # carried out, but the answer does not arrive
            self.close_connection = True
            return
        data = b"" if answer is None else json.dumps(answer).encode()
        self.send_response(code)
        self.send_header("Content-Length", str(len(data)))
        self.end_headers()
        self.wfile.write(data)

    do_GET = do_POST = do_PATCH = handle_any

    def log_message(self, *args):
        pass


class Clock:
    """The time of the script: a sleep takes none of ours."""

    def __init__(self):
        self.now = 1000.0
        self.slept = []

    def time(self):
        return self.now

    def sleep(self, seconds):
        self.slept.append(seconds)
        self.now += seconds


def run(store, *options, build="41.7", groups="Testers, friends, Team"):
    """The script's exit message (None: it went through), output and waits."""
    Handler.store = store
    clock = script.time = Clock()
    sys.argv = ["testflight_distribute.py", "--api-key", "none", "--api-key-id", "K", "--api-issuer", "I",
                "--bundle-id", "org.example.app", "--version", "2.0.0", "--build", build, *options]
    if groups:
        sys.argv += ["--groups", groups]
    out, failure = io.StringIO(), None
    with contextlib.redirect_stdout(out), contextlib.redirect_stderr(io.StringIO()):
        try:
            script.main()
        except SystemExit as error:
            failure = str(error)
    return failure, out.getvalue(), clock.slept


def test_state():
    for states, build, expected in (
            (["VALID"], "41.7", "VALID"), (["PROCESSING"], "41.7", "PROCESSING"), (["VALID"], "41.8", "missing"),
            (["FAILED"], "41.7", "FAILED"), ([("FAILED", "PROCESSING")], "41.7", "PROCESSING")):
        store = Store(states)
        failure, out, _ = run(store, "--state", build=build, groups=None)
        # The workflow compares the whole output with "missing"
        check("--state says %s" % expected, failure is None and out == expected + "\n", (failure, out))
        check("--state changes nothing", all(method == "GET" for method, _ in store.asked))
    failure, _, _ = run(Store(), groups=None)
    check("without --state the groups are needed", failure is not None)


def test_distribution(notes):
    store = Store([None, "PROCESSING", "VALID"])
    failure, out, slept = run(store, "--what-to-test", notes)
    check("the build is waited for", failure is None and slept == [60, 60], (failure, slept))
    check("the build is in the named groups, not in the one that gets every build", store.in_groups == {"G1", "G2"})
    check("its notes are set and it is submitted", store.notes == "What is new" and store.submitted)

    # The run again, after a night that failed behind it, or in the middle
    before = len(store.asked)
    failure, out, _ = run(store, "--what-to-test", notes)
    again = store.asked[before:]
    check("a repeated run goes through", failure is None and out.count("has the build already") == 2, (failure, out))
    check("a repeated run adds nothing twice",
          not any(method == "POST" and "betaGroups" in path for method, path in again), again)
    store.in_groups.remove("G2")
    failure, _, _ = run(store, "--what-to-test", notes)
    check("a run that ended between two groups is finished", failure is None and store.in_groups == {"G1", "G2"})

    failure, _, slept = run(Store(["FAILED"]))
    check("a build Apple could not process ends the run", failure and "FAILED" in failure and sum(slept) == 900,
          (failure, slept))
    # The number was uploaded again after a failure: the failed build is
    # listed at once, the new one some minutes later
    failure, _, _ = run(Store([None, "FAILED", "FAILED", ("FAILED", "PROCESSING"), ("FAILED", "VALID")]))
    check("the build uploaded again after a failed one is waited for", failure is None, failure)
    failure, _, _ = run(Store(), groups="Testers,20")
    check("an unknown group is named", failure and "['20']" in failure, failure)
    failure, _, slept = run(Store([None]))
    check("a build that never comes ends the run", failure and "within 75 minutes" in failure, failure)


def test_faults(notes):
    waits = list(script.RETRY_WAITS)
    for fault in (429, 500, 502, 503, 504, "drop", "cut"):
        store = Store()
        store.faults = {("GET", "/v1/builds"): [fault, fault]}
        failure, _, slept = run(store)
        check("%s passes: the request is sent again" % fault, failure is None and slept == waits[:2], (failure, slept))
    for fault in (400, 401, 403, 404, 409):
        store = Store()
        store.faults = {("GET", "/v1/builds"): [fault]}
        failure, _, slept = run(store)
        check("%s does not pass" % fault, failure and "HTTP %d" % fault in failure and slept == [], (failure, slept))
    store = Store()
    store.faults = {("GET", "/v1/builds"): [503] * 50}
    failure, _, slept = run(store)
    check("a fault that stays ends the run", failure and "HTTP 503" in failure and slept == waits, (failure, slept))

    # Requests that change something
    store = Store()
    store.encryption = None
    store.faults = {("POST", "/v1/betaGroups/G1"): ["lost"], ("POST", "/v1/betaAppReview"): ["lost"],
                    ("PATCH", "/v1/builds/B1"): ["lost"], ("PATCH", "/v1/buildBetaDetails"): ["lost", 502],
                    ("POST", "/v1/betaBuildLocalizations"): ["lost"]}
    failure, _, _ = run(store, "--what-to-test", notes)
    posts = [path for method, path in store.asked if method == "POST"]
    check("a change whose answer was lost is not made twice",
          failure is None and store.in_groups == {"G1", "G2"} and store.submitted and store.encryption is False
          and len([path for path in posts if "G1" in path or "Localizations" in path]) == 2, (failure, posts))
    for faults in ([409], [503, 409]):
        store = Store()
        store.faults = {("POST", "/v1/betaGroups/G1"): faults}
        failure, _, _ = run(store)
        check("a group that refuses the build is a failure after %d requests" % len(faults),
              failure and "HTTP 409" in failure, failure)

    # What is wrong on this side does not pass
    def no_openssl(*args):
        raise FileNotFoundError("openssl")

    make_token, script.make_token = script.make_token, no_openssl
    try:
        run(Store())
        check("without openssl the run ends", False)
    except FileNotFoundError:
        check("without openssl the run ends at once", script.time.slept == [], script.time.slept)
    finally:
        script.make_token = make_token


def test_workflow_variables():
    # Variables bash sets itself or does not take from the environment
    kept = {"GROUPS", "UID", "EUID", "PPID", "RANDOM", "SRANDOM", "SECONDS", "LINENO", "EPOCHSECONDS", "EPOCHREALTIME",
            "BASHPID", "BASHOPTS", "SHELLOPTS", "FUNCNAME", "DIRSTACK", "PIPESTATUS", "HISTCMD", "HOSTNAME", "OSTYPE",
            "MACHTYPE", "HOSTTYPE", "IFS", "OPTIND", "OPTARG", "REPLY", "SHLVL", "PWD", "OLDPWD"}
    folder = os.path.join(ROOT, ".github", "workflows")
    for name in sorted(os.listdir(folder)):
        with open(os.path.join(folder, name), encoding="utf-8") as f:
            named = set(re.findall(r"^\s+([A-Z][A-Z0-9_]*):", f.read(), re.M))
        check("%s sets no variable of bash's own" % name, not named & kept, sorted(named & kept))


if __name__ == "__main__":
    server = ThreadingHTTPServer(("127.0.0.1", 0), Handler)
    threading.Thread(target=server.serve_forever, daemon=True).start()
    script.API = "http://127.0.0.1:%d" % server.server_port
    script.make_token = lambda *args: "token"
    notes_file = os.path.join(ROOT, "build", "what-to-test-%d.txt" % os.getpid())
    os.makedirs(os.path.dirname(notes_file), exist_ok=True)
    with open(notes_file, "w", encoding="utf-8") as f:
        f.write("What is new\n")
    try:
        test_state()
        test_distribution(notes_file)
        test_faults(notes_file)
        test_workflow_variables()
    finally:
        os.remove(notes_file)
        server.shutdown()
    print("%d failed" % len(failures))
    sys.exit(1 if failures else 0)

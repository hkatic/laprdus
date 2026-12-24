"""Test of the steps of .github/workflows/nightly.yml that go by a list they
ask for: the nights before (nightlies.json), and the add-ons the NVDA add-on
store has.

    python tests/nightly/test_nightly_list.py

The steps' own scripts run in bash, as on GitHub, with shell functions that
stand in for aws, gh, date, python3 and git.
- The page: a list that is there is handed to publish.py, a missing one is a
  first night, and one that could not be asked for or read ends the step before
  anything is made (2026-12-24, I-113).
- The add-on: one in the store is never deleted, and one that is there already
  never replaced; a store or a storage that does not answer ends the step
  before anything is uploaded or deleted (2026-12-24, I-116).

Nothing leaves this machine, and no build is needed.
"""
import os
import re
import shutil
import subprocess
import sys
import tempfile

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
PAGE = "The page and the lists"
ADDON = "The add-on for the NVDA add-on store"

PAGE_STAND_INS = r"""
aws() {
  case "$1 $2" in
    "s3api list-objects-v2") [ "${LIST}" != fail ] || return 254; printf '%s\n' "${LIST}" ;;
    "s3 cp") [ "${COPY}" != fail ] || return 1; echo '{"nightlies": []}' > "$4" ;;
    *) echo "unexpected: aws $*"; return 2 ;;
  esac
}
python3() { if [ -e nightlies.json ]; then echo "made with the list"; else echo "made without a list"; fi; }
git() { echo 0123abc; }
"""

# The times are numbers here: 14 days ago is 1000. STORE is what GitHub answers
# for Laprdus's folder: the versions, "none" (no such folder), "fail" (a fault
# of the server), or "moved" (the folder of all add-ons is not there either).
ADDON_STAND_INS = r"""
aws() {
  case "$1 $2" in
    "s3api head-object") [ "${THERE}" != fail ] || return 255; printf '%s\n' "${THERE}" | grep -q "^$6" || return 254 ;;
    "s3api list-objects-v2") [ "${THERE}" != fail ] || return 255; printf '%s\n' "${THERE}" ;;
    "s3 cp") echo "uploaded $4" ;;
    "s3 rm") echo "deleted $3" ;;
    *) echo "unexpected: aws $*"; return 2 ;;
  esac
}
gh() {
  case "${STORE} $2" in
    fail*) echo '{"message":"Server Error"}'; echo "gh: Server Error (HTTP 502)" >&2; return 1 ;;
    moved*|"none "*/addons/laprdus) echo '{"message":"Not Found"}'; echo "gh: Not Found (HTTP 404)" >&2; return 1 ;;
    *) printf '%s\n' ${STORE} ;;
  esac
}
date() { case "$3" in "14 days ago") echo 1000 ;; *) echo "$3" ;; esac; }
"""

failures = []


def check(name, ok, detail=None):
    print("%s %s%s" % ("ok  " if ok else "FAIL", name, "" if ok or detail is None else ": %r" % (detail,)))
    if not ok:
        failures.append(name)


def step_script(name):
    with open(os.path.join(ROOT, ".github", "workflows", "nightly.yml"), encoding="utf-8") as f:
        workflow = f.read()
    step = workflow.split("- name: %s\n" % name, 1)[1]
    lines = step.split("        run: |\n", 1)[1].split("\n")
    script = []
    for line in lines:
        if line and not line.startswith(" " * 10):
            break
        script.append(line[10:])
    return re.sub(r"\$\{\{.*?\}\}", "x", "\n".join(script))


def bash():
    # On Windows "bash" may be that of WSL: Git's is meant
    git = shutil.which("git") if os.name == "nt" else None
    for folder in (os.path.join(os.path.dirname(git), "..", "bin"), os.path.dirname(git)) if git else ():
        path = os.path.normpath(os.path.join(folder, "bash.exe"))
        if os.path.exists(path):
            return path
    return "bash"


def run(script, **answers):
    with tempfile.TemporaryDirectory() as folder:
        path = os.path.join(folder, "step.sh")
        with open(path, "w", encoding="utf-8", newline="\n") as f:
            f.write(script)
        environment = dict(os.environ, BUCKET="nights", R2="https://r2.invalid", CHANGES="", VERSION="v",
                           ADDON_VERSION="2026.12.24", DATE="2026-12-24", NUMBER="1", TESTFLIGHT="",
                           BASE_URL="https://site.invalid", **answers)
        done = subprocess.run([bash(), "-e", "step.sh"], cwd=folder, env=environment, stdout=subprocess.PIPE,
                              stderr=subprocess.STDOUT, timeout=60)
        return done.returncode, done.stdout.decode("utf-8", "replace")


def test_page():
    script = PAGE_STAND_INS + step_script(PAGE)
    check("the step makes the page", "tools/nightly/publish.py" in script, script)
    code, out = run(script, LIST="nightlies.json", COPY="ok")
    check("the list of the nights before is used", code == 0 and "made with the list" in out, (code, out))
    for nothing in ("None", ""):
        code, out = run(script, LIST=nothing, COPY="ok")
        check("no list (%r) is a first night" % nothing, code == 0 and "made without a list" in out, (code, out))
    code, out = run(script, LIST="fail", COPY="ok")
    check("a storage that does not answer ends the step", code != 0 and "made" not in out, (code, out))
    code, out = run(script, LIST="nightlies.json", COPY="fail")
    check("a list that cannot be read ends the step", code != 0 and "made" not in out, (code, out))


def test_addon():
    script = ADDON_STAND_INS + step_script(ADDON)
    key = "nvda/laprdus-%s.nvda-addon"
    tonight = "uploaded s3://nights/" + key % "2026.12.24"

    def there(*addons):
        return "\n".join("%s\t%d" % (key % version, time) for version, time in addons)

    def deleted(out):
        return [line.split(" ", 1)[1] for line in out.splitlines() if line.startswith("deleted ")]

    def uploaded(out):
        return any(line.startswith("uploaded ") for line in out.splitlines())

    old = there(("2026.11.28", 500), ("2026.12.1", 600), ("2026.12.20", 2000))
    first, second = ("s3://nights/" + key % version for version in ("2026.11.28", "2026.12.1"))
    code, out = run(script, THERE=old, STORE="2026.11.28.json 2026.12.20.json")
    check("tonight's add-on is uploaded", code == 0 and tonight in out, (code, out))
    check("an old add-on goes, one in the store stays", deleted(out) == [second], out)
    code, out = run(script, THERE=old, STORE="none")
    check("a store without Laprdus keeps none of the old ones",
          code == 0 and tonight in out and deleted(out) == [first, second], (code, out))
    for nothing in ("None", ""):
        code, out = run(script, THERE=nothing, STORE="none")
        check("the first add-on (%r) is uploaded" % nothing, code == 0 and tonight in out and not deleted(out),
              (code, out))
    code, out = run(script, THERE=there(("2026.12.24", 2000)), STORE="none")
    check("an add-on that is there is not replaced", code == 0 and not uploaded(out) and not deleted(out),
          (code, out))
    for what, answers in (("a store that does not answer", dict(THERE=old, STORE="fail")),
                          ("a store whose add-ons are not where they were", dict(THERE=old, STORE="moved")),
                          ("a storage that does not answer", dict(THERE="fail", STORE="2026.11.28.json"))):
        code, out = run(script, **answers)
        check("%s ends the step, nothing uploaded or deleted" % what,
              code != 0 and not uploaded(out) and not deleted(out), (code, out))


if __name__ == "__main__":
    test_page()
    test_addon()
    print("%d failed" % len(failures))
    sys.exit(1 if failures else 0)

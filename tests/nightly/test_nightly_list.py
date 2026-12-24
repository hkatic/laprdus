"""Test of the step of .github/workflows/nightly.yml that reads the list of the
nights before (nightlies.json) and makes the page.

    python tests/nightly/test_nightly_list.py

The step's own script runs in bash, as on GitHub, with shell functions that
stand in for aws, python3 and git: a list that is there is handed to
publish.py, a missing one is a first night, and one that could not be asked for
or read ends the step before anything is made (2026-12-24, I-113).

Nothing leaves this machine, and no build is needed.
"""
import os
import re
import shutil
import subprocess
import sys
import tempfile

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
STEP = "The page and the lists"

STAND_INS = r"""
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

failures = []


def check(name, ok, detail=None):
    print("%s %s%s" % ("ok  " if ok else "FAIL", name, "" if ok or detail is None else ": %r" % (detail,)))
    if not ok:
        failures.append(name)


def step_script():
    with open(os.path.join(ROOT, ".github", "workflows", "nightly.yml"), encoding="utf-8") as f:
        workflow = f.read()
    step = workflow.split("- name: %s\n" % STEP, 1)[1]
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


def run(script, found, copy="ok"):
    with tempfile.TemporaryDirectory() as folder:
        path = os.path.join(folder, "step.sh")
        with open(path, "w", encoding="utf-8", newline="\n") as f:
            f.write(STAND_INS + script)
        environment = dict(os.environ, LIST=found, COPY=copy, BUCKET="nights", R2="https://r2.invalid", CHANGES="",
                           VERSION="v", DATE="2026-12-24", NUMBER="1", TESTFLIGHT="", BASE_URL="https://site.invalid")
        done = subprocess.run([bash(), "-e", "step.sh"], cwd=folder, env=environment, stdout=subprocess.PIPE,
                              stderr=subprocess.STDOUT, timeout=60)
        return done.returncode, done.stdout.decode("utf-8", "replace")


if __name__ == "__main__":
    script = step_script()
    check("the step makes the page", "tools/nightly/publish.py" in script, script)
    code, out = run(script, "nightlies.json")
    check("the list of the nights before is used", code == 0 and "made with the list" in out, (code, out))
    for nothing in ("None", ""):
        code, out = run(script, nothing)
        check("no list (%r) is a first night" % nothing, code == 0 and "made without a list" in out, (code, out))
    code, out = run(script, "fail")
    check("a storage that does not answer ends the step", code != 0 and "made" not in out, (code, out))
    code, out = run(script, "nightlies.json", "fail")
    check("a list that cannot be read ends the step", code != 0 and "made" not in out, (code, out))
    print("%d failed" % len(failures))
    sys.exit(1 if failures else 0)

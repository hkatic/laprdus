#!/usr/bin/env python3
"""scripts/linux-test-build.sh --install and --back, in a sandbox.

    scripts/linux-test-build.sh --build
    python3 tests/linda/test_linux_test_build.py

The sandbox (bubblewrap) has a home folder and a Speech Dispatcher of its own
and none of the live session, so the script cannot reach the Linda or the
Speech Dispatcher that is running. It is run by hand: it needs bwrap and an
installed Speech Dispatcher.
"""

import ctypes
import json
import os
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent.parent
SCRIPT = ROOT / "scripts/linux-test-build.sh"
BUILT = ROOT / "dist/linux-test"

#: In place of systemd: the daemon as its service starts it
SYSTEMCTL = """#!/bin/bash
echo "$*" >>/tmp/systemctl.log
[ -f /tmp/no-service ] && exit 3
case "$*" in
    "--user is-active --quiet speech-dispatcher.service") exit 0 ;;
    "--user restart speech-dispatcher.service")
        pkill -x speech-dispatch; while pgrep -x speech-dispatch >/dev/null; do sleep 0.05; done
        setsid speech-dispatcher -s -t 0 >/tmp/daemon.log 2>&1 </dev/null &
        while [ ! -S "$XDG_RUNTIME_DIR/speech-dispatcher/speechd.sock" ]; do sleep 0.05; done ;;
    *) exit 1 ;;
esac
"""

failures = []


def check(name, ok, detail=None):
    print(f"{'ok  ' if ok else 'FAIL'} {name}{'' if ok or detail is None else f': {detail}'}", flush=True)
    if not ok:
        failures.append(name)


def run(*options, **environment):
    done = subprocess.run([SCRIPT, *options], capture_output=True, text=True, env={**os.environ, **environment})
    return done.returncode, done.stdout + done.stderr


def tree(folder: Path) -> dict:
    return {str(path.relative_to(folder)): path.read_bytes() for path in folder.rglob("*") if path.is_file()}


def package_files() -> dict:
    import zipfile

    with zipfile.ZipFile(next(BUILT.glob("*.nvda-addon"))) as archive:
        return {name: archive.read(name) for name in archive.namelist() if not name.endswith("/")}


def inside():
    home = Path.home()
    linda, state = home / ".config/linda", home / ".local/state/laprdus-test"
    addon = linda / "addons/laprdus"
    module = home / ".local/libexec/speech-dispatcher-modules/sd_laprdus"
    share = home / ".local/share/laprdus"
    user = home / ".config/Laprdus"
    user.mkdir(parents=True)
    (user / "user.json").write_text('{"entries": []}')
    # The module writes one with the defaults where there is none
    (user / "settings.json").write_text('{"version": "2.0", "speech": {"speed": 1.3}, "mine": 1}')
    mine = tree(user)
    stub = Path("/tmp/bin/systemctl")
    stub.parent.mkdir()
    stub.write_text(SYSTEMCTL)
    stub.chmod(0o755)
    subprocess.run(["systemctl", "--user", "restart", "speech-dispatcher.service"], check=True)
    built = package_files()
    voices = tree(BUILT / "speechd/share/laprdus")

    # A computer without Linda
    code, text = run("--back")
    check("nothing to go back to", code == 1 and "no version before" in text, text)
    code, text = run("--install")
    check("without Linda the Speech Dispatcher version is installed", code == 0, text)
    check("and Linda's folder is not made", not linda.exists() and "only the Speech Dispatcher" in text, text)
    check("Speech Dispatcher lists the voices", "has the Laprdus voices" in text, text)
    check("the voices are those that were built", tree(share) == voices)
    listed = subprocess.run(["spd-say", "-o", "laprdus", "-L"], capture_output=True, text=True).stdout
    check("every voice in its languages", "Krešimir" in listed and "Boštjan" in listed, listed)

    # The first installation for Linda, whose other files stay as they are
    (linda / "addons/other").mkdir(parents=True)
    (linda / "addons/other/manifest.ini").write_text("name = other\n")
    (linda / "nvda.ini").write_text("[speech]\n")
    waiting = {"pendingRemovesSet": [], "pendingInstallsSet": []}
    (linda / "addonsState.json").write_text(json.dumps(waiting))
    others = tree(linda)
    code, text = run("--install")
    check("the first installation for Linda", code == 0, text)
    check("the add-on is the package", tree(addon) == built)
    check("it says how to hear it", "Linda+Q" in text, text)
    check("nothing else of Linda's is changed",
          {name: data for name, data in tree(linda).items() if not name.startswith("addons/laprdus/")} == others)

    # An update while Linda has the library loaded
    library = addon / "synthDrivers/laprdus/liblaprdus.so"
    loaded = ctypes.CDLL(str(library))
    loaded.laprdus_get_version.restype = ctypes.c_char_p
    inode = library.stat().st_ino
    (addon / "old").write_text("the version before")
    (share / "old").write_text("the version before")
    old_module = module.stat().st_ino
    code, text = run("--install")
    check("an update", code == 0 and tree(addon) == built and tree(share) == voices, text)
    check("the loaded library is another file, untouched",
          library.stat().st_ino != inode and
          (state / "previous/addon/synthDrivers/laprdus/liblaprdus.so").stat().st_ino == inode)
    check("it still answers", bool(loaded.laprdus_get_version()))
    check("the module is a new file", module.stat().st_ino != old_module and os.access(module, os.X_OK))

    # The same build once more, which is not the version before; Linda has
    # compiled a file of the add-on by then
    (addon / "__pycache__").mkdir()
    (addon / "__pycache__/x.pyc").write_text("")
    loaded_module = module.stat().st_ino
    code, text = run("--install")
    check("the same build again", code == 0 and "installed already" in text and tree(addon) == built, text)
    check("is put in its place again", module.stat().st_ino != loaded_module and tree(share) == voices)
    check("and nothing is left lying about", sorted(path.name for path in state.iterdir()) == ["previous", "version"],
          list(state.iterdir()))

    # Back and forth
    code, text = run("--back")
    check("the version before", code == 0 and (addon / "old").exists() and (share / "old").exists(), text)
    check("with its module", module.stat().st_ino == old_module)
    check("which Speech Dispatcher has", "has the Laprdus voices" in text, text)
    code, text = run("--back")
    check("and the new one again", code == 0 and tree(addon) == built and tree(share) == voices, text)

    # What it does not do
    for name, prepare, undo in [
        ("an installation Linda has waiting", lambda: (linda / "addons/laprdus.pendingInstall").mkdir(),
         lambda: (linda / "addons/laprdus.pendingInstall").rmdir()),
        ("a removal Linda has waiting",
         lambda: (linda / "addonsState.json").write_text(json.dumps({**waiting, "pendingRemovesSet": ["laprdus"]})),
         lambda: (linda / "addonsState.json").write_text(json.dumps(waiting))),
    ]:
        prepare()
        for option in ("--install", "--back"):
            before = library.stat().st_ino, module.stat().st_ino
            code, text = run(option)
            check(f"{name}: {option} changes nothing",
                  code == 1 and "restart Linda first" in text and before == (library.stat().st_ino, module.stat().st_ino), text)
        undo()
    before = library.stat().st_ino
    for options in (["--instal"], ["--install", "--back"]):
        code, text = run(*options)
        check(f"{' '.join(options)} is refused", code == 1 and library.stat().st_ino == before, text)
    code, text = run("--help")
    check("the help", code == 0 and "--back" in text and "set -e" not in text, text)

    # Installed by hand, as from the package in Linda
    import shutil

    shutil.rmtree(state)
    (addon / "by hand").write_text("")
    code, text = run("--install")
    check("over a version installed by hand", code == 0 and not (addon / "by hand").exists(), text)
    code, text = run("--back")
    check("which comes back", code == 0 and (addon / "by hand").exists() and "by hand" in text, text)
    shutil.rmtree(addon)
    addon.symlink_to("/tmp")
    code, text = run("--install")
    check("a link in its place is replaced, not followed",
          code == 0 and not addon.is_symlink() and tree(addon) == built and stub.exists(), text)

    # Another folder of the same name, and a daemon that is not a service
    shutil.rmtree(share)
    share.mkdir()
    (share / "something").write_text("")
    before = library.stat().st_ino
    code, text = run("--install")
    check("a folder that is not of Laprdus stays",
          code == 1 and (share / "something").exists() and library.stat().st_ino == before, text)
    shutil.rmtree(share)
    Path("/tmp/no-service").touch()
    code, text = run("--install")
    check("without the service it says what to restart", code == 0 and "restart it to hear" in text, text)

    check("the user's settings and dictionaries are untouched", tree(user) == mine,
          {name: data[:300] for name, data in tree(user).items()})
    calls = set(Path("/tmp/systemctl.log").read_text().splitlines())
    check("it asks systemd for nothing else", len(calls) == 2, calls)
    print("finished", flush=True)
    subprocess.run(["pkill", "-x", "speech-dispatch"])


def outside():
    if not (BUILT / "version").is_file():
        sys.exit("build it first: scripts/linux-test-build.sh --build")
    command = ["bwrap", "--unshare-all", "--die-with-parent", "--new-session", "--clearenv"]
    for path in ("/usr", "/etc"):
        command += ["--ro-bind", path, path]
    command += ["--symlink", "usr/bin", "/bin", "--symlink", "usr/lib", "/lib", "--symlink", "usr/lib", "/lib64"]
    command += ["--proc", "/proc", "--dev", "/dev", "--tmpfs", "/tmp", "--tmpfs", "/run", "--tmpfs", "/home",
                "--ro-bind", str(ROOT), str(ROOT)]
    for name, value in {"HOME": "/tmp/home", "PATH": "/tmp/bin:/usr/bin", "LANG": "C.UTF-8",
                        "XDG_RUNTIME_DIR": "/tmp/run", "PULSE_SERVER": "unix:/tmp/none"}.items():
        command += ["--setenv", name, value]
    command += ["--", "bash", "-c", 'mkdir -p -m 700 /tmp/home /tmp/run; exec "$@"', "bash",
                "/usr/bin/python3", "-B", str(Path(__file__).resolve()), "--inside"]
    done = subprocess.run(["timeout", "-k", "3", "120", *command], stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    print(done.stdout, end="")
    failed = done.stdout.count("\nFAIL ") + done.stdout.startswith("FAIL ") + ("\nfinished" not in done.stdout)
    print(f"\n{failed} failed" if failed else "\nall passed")
    sys.exit(bool(failed))


if __name__ == "__main__":
    inside() if sys.argv[1:] == ["--inside"] else outside()

#!/bin/bash
# =============================================================================
# Laprdus for a test by ear on this Linux computer
# =============================================================================
# Builds the checked-out branch and puts it where this user's Linda and Speech
# Dispatcher find it, without a password and without a question:
#
#   ~/.config/linda/addons/laprdus                            the add-on for Linda
#   ~/.local/libexec/speech-dispatcher-modules/sd_laprdus     the Speech Dispatcher module
#   ~/.local/share/laprdus                                    its voices and dictionaries
#
# Usage:
#   ./scripts/linux-test-build.sh             # --build, then --install
#   ./scripts/linux-test-build.sh --build     # build both into dist/linux-test
#   ./scripts/linux-test-build.sh --install   # install what --build made
#   ./scripts/linux-test-build.sh --back      # the version before; once more: the new one again
#
# Between --build and --install run the tests of AGENTS.md, "Testing on the
# Linux machine", so that what is installed is what was tested.
#
# A running Linda goes on with the version it has loaded: the new files are
# made ready elsewhere and the folders change places, so no file that is in use
# is written over. It speaks with the new version after Linda+Q, Restart. This
# script never starts, stops or restarts Linda. Speech Dispatcher is restarted,
# when it runs as the user's systemd service.
#
# The user's settings and dictionaries (~/.config/Laprdus) are not touched. The
# version before is kept in ~/.local/state/laprdus-test.
# =============================================================================

set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
BUILT="$ROOT/dist/linux-test"

LINDA="${XDG_CONFIG_HOME:-$HOME/.config}/linda"
ADDON="$LINDA/addons/laprdus"
MODULE="$HOME/.local/libexec/speech-dispatcher-modules/sd_laprdus"
SHARE="$HOME/.local/share/laprdus"
STATE="${XDG_STATE_HOME:-$HOME/.local/state}/laprdus-test"

say() { echo "==> $1"; }
fail() { echo "error: $1" >&2; exit 1; }

# --- Building ----------------------------------------------------------------

# The Python that packs the add-on needs Markdown, for the user guide.
python_with_markdown() {
    local python="${PYTHON:-python3}" own="$ROOT/dist/linux-test-python"
    if ! "$python" -c 'import markdown' 2>/dev/null; then
        [ -z "${PYTHON:-}" ] || fail "$PYTHON has no markdown: pip install markdown"
        python="$own/bin/python3"
        if ! "$python" -c 'import markdown' 2>/dev/null; then
            python3 -m venv "$own" >&2 && "$python" -m pip install -q markdown >&2
        fi
    fi
    echo "$python"
}

build() {
    cd "$ROOT"
    local python package commit
    python="$(python_with_markdown)"
    rm -rf "$BUILT"
    mkdir -p "$BUILT"
    say "Building the Speech Dispatcher version"
    cargo xtask install --locked --destdir "$BUILT/speechd" --prefix / >"$BUILT/log" 2>&1 ||
        { tail -40 "$BUILT/log" >&2; fail "the build failed"; }
    say "Building the add-on for Linda"
    PYTHON="$python" cargo xtask linda --locked >"$BUILT/log" 2>&1 ||
        { tail -40 "$BUILT/log" >&2; fail "the build failed"; }
    # The step names the package on its last line
    package="$(tail -1 "$BUILT/log")"
    cp -- "$package" "$BUILT/"
    commit="$(git describe --always --dirty --exclude '*' 2>/dev/null || echo unknown)"
    echo "$(basename "$package" .nvda-addon), $(git branch --show-current 2>/dev/null) $commit" >"$BUILT/version"
    say "Built: $(cat "$BUILT/version")"
    echo "    $BUILT/$(basename "$package")"
}

# --- Installing --------------------------------------------------------------

# Puts $1 in the place $2, and what was there in $3 (which is replaced).
put() {
    rm -rf -- "$3"
    mkdir -p -- "$(dirname "$2")" "$(dirname "$3")"
    if [ -e "$2" ] || [ -L "$2" ]; then mv -T -- "$2" "$3"; fi
    if ! mv -T -- "$1" "$2"; then
        if [ -e "$3" ]; then mv -T -- "$3" "$2"; fi
        fail "$2 could not be replaced; the version before is in its place"
    fi
}

# Whether Linda will move or remove the add-on by itself at its next start.
linda_has_work_waiting() {
    [ -e "$ADDON.pendingInstall" ] && return 0
    [ -f "$LINDA/addonsState.json" ] || return 1
    python3 -I - "$LINDA/addonsState.json" <<'PY'
import json, sys
with open(sys.argv[1], encoding="utf-8") as file:
    state = json.load(file)
waiting = [*state.get("pendingRemovesSet", ()), *state.get("pendingInstallsSet", ())]
sys.exit("laprdus" not in map(str.lower, waiting))
PY
}

# The package unpacked in $2, as Linda unpacks one, and its library loaded once.
unpack() {
    python3 -I - "$1" "$2" <<'PY'
import ctypes, sys, zipfile
package, folder = sys.argv[1:]
with zipfile.ZipFile(package) as archive:
    archive.extractall(folder)
library = ctypes.CDLL(folder + "/synthDrivers/laprdus/liblaprdus.so")
library.laprdus_get_version.restype = ctypes.c_char_p
if not library.laprdus_get_version():
    sys.exit("the library of the add-on does not answer")
PY
}

restart_speech_dispatcher() {
    if systemctl --user is-active --quiet speech-dispatcher.service 2>/dev/null; then
        systemctl --user restart speech-dispatcher.service
        say "Speech Dispatcher was restarted"
    elif [ -S "${XDG_RUNTIME_DIR:-/nonexistent}/speech-dispatcher/speechd.sock" ] && pgrep -u "$(id -u)" -x speech-dispatch >/dev/null; then
        say "Speech Dispatcher runs, but not as a systemd service: restart it to hear this version"
        return
    fi
    command -v spd-say >/dev/null || { say "spd-say is missing: Speech Dispatcher was not checked"; return; }
    local voices
    for _ in 1 2 3 4 5 6 7 8 9 10; do
        voices="$(timeout 10 spd-say -o laprdus -L 2>/dev/null | grep -ci 'zvonko' || true)"
        [ "$voices" -gt 0 ] && { say "Speech Dispatcher has the Laprdus voices"; return; }
        sleep 0.5
    done
    fail "Speech Dispatcher does not list Laprdus: spd-say -O"
}

# Whether the folder or file $1 is what is installed in $2. (Python puts what
# it has compiled into the add-on's folder.)
same() { diff -rq --exclude=__pycache__ -- "$1" "$2" >/dev/null 2>&1; }

finished() {
    [ ! -e "$ADDON" ] || say "To hear it in Linda: Linda+Q, then Restart"
}

install_built() {
    local package new="$STATE/new" module="$BUILT/speechd/lib/speech-dispatcher-modules/sd_laprdus"
    [ -f "$BUILT/version" ] || fail "nothing is built yet: scripts/linux-test-build.sh --build"
    package="$(echo "$BUILT"/linda-laprdus-*.nvda-addon)"

    # Everything is made ready and tried before anything changes its place
    rm -rf -- "$new"
    mkdir -p -- "$new/module"
    if [ ! -d "$LINDA" ]; then
        say "Linda has no settings here ($LINDA): only the Speech Dispatcher version is installed"
        package=""
    elif linda_has_work_waiting; then
        fail "Linda has an installation or a removal of Laprdus waiting for its restart: restart Linda first (Linda+Q), then run this again"
    else
        unpack "$package" "$new/addon"
    fi
    if [ -e "$SHARE" ] && [ ! -f "$SHARE/Josip.bin" ]; then
        fail "$SHARE is not a Laprdus voice folder; it is left alone"
    fi
    cp -r -- "$BUILT/speechd/share/laprdus" "$new/share"
    cp -- "$module" "$new/module/sd_laprdus"
    printf 'INIT\nQUIT\n' | timeout 20 "$module" 2>/dev/null | grep -q '^299 OK' ||
        fail "the Speech Dispatcher module does not start; nothing was installed"

    # What is replaced is the version to go back to, but where it is this same
    # build once more: --back would have two of it, and the version before would
    # be lost (ISSUES.md I-314)
    local replaced="$STATE/previous"
    if { [ -z "$package" ] || same "$new/addon" "$ADDON"; } && same "$new/share" "$SHARE" &&
        same "$new/module/sd_laprdus" "$MODULE"; then
        replaced="$new/replaced"
        say "This build is installed already; --back keeps the version before it"
    fi

    # A version that was not installed by this script has no name here
    if [ ! -e "$STATE/version" ] && { [ -e "$ADDON" ] || [ -e "$MODULE" ]; }; then
        echo "a version that was installed by hand" >"$STATE/version"
    fi
    if [ -n "$package" ]; then
        put "$new/addon" "$ADDON" "$replaced/addon"
        say "The add-on is in $ADDON"
    fi
    put "$new/share" "$SHARE" "$replaced/share"
    put "$new/module/sd_laprdus" "$MODULE" "$replaced/sd_laprdus"
    say "The Speech Dispatcher module is in $MODULE"
    cp -- "$BUILT/version" "$new/version"
    put "$new/version" "$STATE/version" "$replaced/version"
    rm -rf -- "$new"
    restart_speech_dispatcher
    say "Installed: $(cat "$STATE/version")"
    finished
}

# --- Going back --------------------------------------------------------------

back() {
    local previous="$STATE/previous" swap="$STATE/swap"
    [ -e "$previous/version" ] || fail "there is no version before this one"
    if [ -d "$LINDA" ] && linda_has_work_waiting; then
        fail "Linda has an installation or a removal of Laprdus waiting for its restart: restart Linda first (Linda+Q), then run this again"
    fi
    rm -rf -- "$swap"
    mkdir -p -- "$swap"
    local part place
    for part in addon share sd_laprdus version; do
        case "$part" in
            addon) place="$ADDON" ;;
            share) place="$SHARE" ;;
            sd_laprdus) place="$MODULE" ;;
            version) place="$STATE/version" ;;
        esac
        [ -e "$previous/$part" ] || continue
        mv -T -- "$previous/$part" "$swap/$part"
        put "$swap/$part" "$place" "$previous/$part"
    done
    rm -rf -- "$swap"
    restart_speech_dispatcher
    say "Installed: $(cat "$STATE/version")"
    finished
}

[ "$(uname -s)" = Linux ] || fail "this script is for Linux"
[ "$(id -u)" -ne 0 ] || fail "run this as yourself, not as root: it installs into your own folders"
[ $# -le 1 ] || fail "one option at a time: --build, --install or --back"
case "${1:-}" in
    "") build; install_built ;; # not with &&, which would let a failed step pass
    --build) build ;;
    --install) install_built ;;
    --back) back ;;
    -h | --help) sed -n '2,/^$/s/^# \{0,1\}//p' "${BASH_SOURCE[0]}" | grep -v '^===' ;;
    *) fail "unknown option: $1 (--build, --install or --back)" ;;
esac

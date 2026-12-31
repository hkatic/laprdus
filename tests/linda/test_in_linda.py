#!/usr/bin/env python3
"""The Laprdus add-on in Linda itself, in a sandbox.

    cargo xtask linda
    python3 tests/linda/test_in_linda.py [PACKAGE]
    python3 tests/linda/test_in_linda.py --listen FILE [PACKAGE]

Three runs at once, about a minute, each in a sandbox of its own (bubblewrap)
that has none of the live session: no desktop, no sound, no keyboard, no
settings, no network. A Linda that is running is not touched.

- speak: the package is installed as Linda installs it, the driver is loaded and
  spoken with through Linda's speech, and what its player "played" is compared
  with the engine's own samples;
- settings: Linda runs in a graphical session, and the voice settings are gone
  through with the keyboard, changed and saved;
- installed: the Linda that is installed on this system loads the driver.

With --listen only the pairs of lines of a test file for the ear are spoken:
what is to be read must sound as what is to be heard.

Needs a checkout of Linda (LINDA_SOURCE, ~/git/linda if not set), an installed
Linda of the same version, made by Nix (LINDA_PROGRAM, or `linda` on the PATH),
bwrap, dbus-run-session and mutter. It is run by hand: GitHub has no Linda.
"""

import json
import os
import re
import shutil
import subprocess
import sys
import tempfile
import time
from pathlib import Path

HERE = Path(__file__).resolve().parent
PARTS = ("speak", "settings", "installed")

# --- Outside: the sandboxes


def launcher_environment(program: Path) -> dict[str, str]:
    """The variables the installed program is started with: Nix's wrapper names
    them in itself."""
    text = program.read_bytes().decode("latin-1")
    found = {}
    for kind, name, rest in re.findall(r"--(set|set-default|prefix) '(\w+)'(?: ':')? '([^']*)'", text):
        found[name] = rest + ":" + found[name] if kind == "prefix" and name in found else rest
    return found


def sandbox(part: str, package: Path, source: Path, program: Path, more=()) -> list[str]:
    python = re.search(r"'(/nix/store/[^']*/bin/python3)'", (program.parent / ".linda-wrapped").read_text())[1]
    share = program.parent.parent / "share/linda"
    environment = {
        **launcher_environment(program),
        "PATH": f"{Path(python).parent}:/usr/bin", "HOME": "/tmp/home", "LANG": "C.UTF-8", "TMPDIR": "/tmp",
        "XDG_RUNTIME_DIR": "/tmp/run", "XDG_CONFIG_HOME": "/tmp/home/config", "XDG_CACHE_HOME": "/tmp/home/cache",
        "XDG_DATA_HOME": "/tmp/home/data", "XDG_STATE_HOME": "/tmp/home/state",
        "LINDA_RIG": "1", "PYTHONDONTWRITEBYTECODE": "1", "LINDA_BUILD_CONFIG_DIR": str(share / "linuxPlatform"),
        "PULSE_SERVER": "unix:/tmp/none", "DBUS_SYSTEM_BUS_ADDRESS": "unix:path=/tmp/none",
        "LINDA_CHECKOUT": str(source), "LINDA_PROGRAM": str(program),
    }
    command = ["bwrap", "--unshare-all", "--die-with-parent", "--new-session"]
    for path in ("/usr", "/etc", "/sys", "/nix/store"):
        command += ["--ro-bind", path, path]
    command += ["--symlink", "usr/bin", "/bin", "--symlink", "usr/lib", "/lib", "--symlink", "usr/lib", "/lib64"]
    command += ["--proc", "/proc", "--dev", "/dev", "--tmpfs", "/tmp", "--tmpfs", "/run", "--clearenv"]
    # After /tmp, where a checkout may be
    for path in (str(source), str(HERE)):
        command += ["--ro-bind", path, path]
    command += ["--ro-bind", str(package), f"/tmp/{package.name}", *more]
    inside = [python, "-B", str(HERE / Path(__file__).name), "--inside", part, f"/tmp/{package.name}"]
    if part not in ("speak", "listen"):
        environment |= {"LINDA_RIG_COMPOSITOR": "mutter", "AT_SPI_BUS_LAUNCHER": "/usr/lib/at-spi-bus-launcher",
                        "GSETTINGS_BACKEND": "memory", "GNOME_ACCESSIBILITY": "1"}
        rig = source / "tests/linux"
        inside = ["dbus-run-session", f"--config-file={rig}/rig-session.conf", "--", f"{rig}/rig", "--inside", *inside]
    for name, value in environment.items():
        command += ["--setenv", name, value]
    # The output goes through a file: a process that is left would hold a pipe open
    setup = "mkdir -p -m 700 /tmp/run /tmp/home/config /tmp/home/cache /tmp/home/data /tmp/home/state /tmp/.X11-unix"
    return [*command, "--", "bash", "-c", f'{setup}; "$@" </dev/null >/tmp/log 2>&1; cat /tmp/log', "bash", *inside]


def judge(pairs: list[str]) -> str:
    """The lines of LISTEN's report: a pair is right when both sound the same, or
    have the same sounds with another melody or pause (*Tom V. je*, *Tom ve je*)."""
    lines = []
    for language, title, read, written, *texts, same in map(json.loads, pairs):
        if not same:
            example = ["cargo", "run", "--quiet", "--release", "--example", "slovenian_stress", "--", language]
            done = subprocess.run(example, input="\n".join(texts) + "\n", capture_output=True, text=True, check=True, cwd=HERE.parent.parent)
            phones = [line.partition("\t")[2] for line in done.stdout.splitlines()]
            plain = [re.sub(r"[^\w@]", "", line).lower() for line in phones]
            if len(plain) != 2 or not plain[0] or plain[0] != plain[1]:
                lines.append(f"FAIL {title}: {read} IS {phones}, NOT {written}")
                continue
        lines.append(f"ok   {title}: {read} ({'the same sound' if same else 'the same sounds, another melody'})")
    return "\n".join(lines)


def outside():
    arguments, listening = sys.argv[1:], []
    if "--listen" in arguments:
        at = arguments.index("--listen")
        listening = ["--ro-bind", str(Path(arguments[at + 1]).resolve()), "/tmp/listen.txt"]
        del arguments[at:at + 2]
    parts = ["listen"] if listening else [argument for argument in arguments if argument in PARTS] or list(PARTS)
    arguments = [argument for argument in arguments if argument not in PARTS]
    sys.argv[1:] = arguments
    import rig

    source = Path(os.environ.get("LINDA_SOURCE") or Path.home() / "git/linda").resolve()
    program = shutil.which(os.environ.get("LINDA_PROGRAM") or "linda")
    if not (source / "source/linda.py").is_file() or not program:
        sys.exit("Linda's checkout or the installed Linda is missing (LINDA_SOURCE, LINDA_PROGRAM)")
    runs = {}
    for part in parts:
        output = tempfile.TemporaryFile()
        command = sandbox(part, rig.package(), source, Path(program).resolve(), listening)
        runs[part] = subprocess.Popen(["timeout", "-k", "3", "110", *command], stdout=output, stderr=output), output
    failed = []
    for part, (process, output) in runs.items():
        process.wait()
        output.seek(0)
        text = output.read().decode("utf-8", "replace")
        whole = f"finished {part}" in text
        text = "\n".join([re.sub(r"^PAIR .*\n", "", text, flags=re.M), judge(re.findall(r"^PAIR (.*)", text, re.M))])
        print(f"\n--- {part}")
        print(text if not whole or "FAIL" in text else "\n".join(re.findall(r"^(?:ok  |  +).*", text, re.M)))
        if not whole:
            failed.append(f"{part} did not finish")
        failed += [f"{part}: {name}" for name in re.findall(r"^FAIL (.*)", text, re.M)]
    print("\n" + (f"{len(failed)} failed" if failed else "all passed"))
    for name in failed:
        print("  " + name)
    sys.exit(bool(failed))


# --- Inside


def check(name, ok, detail=None):
    print(f"{'ok  ' if ok else 'FAIL'} {name}{'' if ok or detail is None else f': {detail!r}'}", flush=True)


#: Run in a Python with Linda's modules, by Linda's own harness.
START = r'''
import os, threading, time, wave
import core
# core.main's first import after config: Linda's modules import one another, and
# entering the circle elsewhere fails
import NVDAHelper
import config, languageHandler, addonHandler
def check(name, ok, detail=None):
    print(f"{'ok  ' if ok else 'FAIL'} {name}{'' if ok or detail is None else f': {detail!r}'}", flush=True)

languageHandler.setLanguage("hr")
import nvwave, speech, synthDriverHandler, queueHandler, speechDictHandler, characterProcessing
from addonStore import dataManager
nvwave.initialize()
dataManager.initialize()
for language, words in {"en": "for Linda", "sr": "za Lindu", "sl": "za Lindo", "pl": "dla Lindy"}.items():
    languageHandler.setLanguage(language)
    check(f"Linda reads the manifest in its language ({language})", words in addonHandler.AddonBundle(PACKAGE).manifest["description"])
languageHandler.setLanguage("hr")
bundle = addonHandler.AddonBundle(PACKAGE)
check("Linda takes the package", bundle.isCompatible and not bundle.manifest.errors, bundle.manifest.errors)
check("its texts are in Linda's language", "Sintetizator govora za Lindu" in bundle.manifest["description"])
addon = addonHandler.installAddonBundle(bundle)
check("it is installed", addon is not None)
addonHandler.initialize()
running = [addon for addon in addonHandler.getRunningAddons() if addon.name == "laprdus"]
check("it runs", len(running) == 1)
check("its guide is the Croatian one", running and running[0].getDocFilePath().endswith("doc/hr/readme.html"))
speechDictHandler.initialize()
characterProcessing.initialize()
check("Linda lists the synthesizer", ("laprdus", "Laprdus") in synthDriverHandler.getSynthList())
config.conf["speech"]["synth"] = "laprdus"
speech.initialize()
synth = synthDriverHandler.getSynth()
check("Linda speaks with it", synth.name == "laprdus", synth.name)
check("... in the language of Linda", synth.language == "hr" and synth.voice == "zvonko", (synth.language, synth.voice))
labels = {setting.id: setting.displayName for setting in synth.supportedSettings}
check("the labels are in Linda's language", labels["headSize"] == "Veličina glave", labels)

done = threading.Event()
def on_done(synth=None):
    done.set()
synthDriverHandler.synthDoneSpeaking.register(on_done)

# The capture sink writes a frame when its clock says that it was heard
kept = []
writeframes = wave.Wave_write.writeframes
def keep(self, data):
    kept.append(bytes(data))
    writeframes(self, data)
wave.Wave_write.writeframes = keep

def heard(sequence, wait=True):
    """Speak through Linda and return the samples that were heard."""
    quiet = time.monotonic()
    while time.monotonic() - quiet < 0.15:
        queueHandler.pumpAll()
        if not synth._utterances.empty() or synth._engineLock.locked():
            quiet = time.monotonic()
        time.sleep(0.005)
    del kept[:]
    done.clear()
    speech.speak(sequence)
    deadline = time.monotonic() + 20
    while wait and not done.is_set() and time.monotonic() < deadline:
        queueHandler.pumpAll()
        time.sleep(0.005)
    return b"".join(kept)

def rendered(text):
    sound = []
    with synth._engineLock:
        synth._engine.speak(text, lambda samples: sound.append(samples) and False)
    return b"".join(sound)

def bare(samples):
    """Without the silence around them."""
    values = memoryview(samples[:len(samples) // 2 * 2]).cast("h")
    sounding = [at for at, value in enumerate(values) if value]
    return bytes(values[sounding[0]:sounding[-1] + 1]) if sounding else b""

def same(samples, text):
    """Whether the samples are the voice's for a text. Linda leaves out the
    first few, which are hardly more than nothing."""
    samples, whole = bare(samples), bare(rendered(text))
    return 0 <= len(whole) - len(samples) < 100 and whole.endswith(samples)

def gaps(samples, least):
    """The silences inside, ms."""
    values = memoryview(bare(samples)).cast("h")
    found, start = [], None
    for at, value in enumerate(values):
        if not value:
            start = at if start is None else start
        elif start is not None:
            if (at - start) / 22.05 >= least:
                found.append(round((at - start) / 22.05))
            start = None
    return found

'''

SPEAK = START + r'''
check("the voice is heard, sample for sample", same(heard(["Dobar dan, kako ste?"]), "Dobar dan, kako ste?"))
check("a date reaches the voice through Linda's symbols", same(heard(["Danas je 28.12.2026."]), "Danas je 28.12.2026."))
check("a word reaches it as written", same(heard(["iPhone i MP3"]), "iPhone i MP3"))
from speech.commands import BreakCommand, CharacterModeCommand, LangChangeCommand, PitchCommand
german = "Sastanak 18.11.2026. u 12.30, adresa 192.168.1.1"
# Linda says first that German is not supported
check("... and through those of a language Laprdus does not speak",
      bare(heard([LangChangeCommand("de_DE"), german])).endswith(bare(rendered(german))[100:]))
prices = "Popust 10%-20%, do 20 °C, adresa 192.168.1.1"
heard([prices])
check("the text that Linda copies and shows in braille is the one that was spoken", speech.speech._lastSpeech[0] == [prices], speech.speech._lastSpeech)
# ... and the one the user's own speech dictionaries see
from speechDictHandler.types import SpeechDictEntry
mine = next(d for d in speechDictHandler.listAvailableSpeechDictDefinitions() if d.name == "temp").dictionary
for pattern in ("24/7", "°C", "5.a", "10%-20%"):
    mine.append(SpeechDictEntry(pattern, "mjera", ""))
    text = f"Danas je 20 {pattern}, vidi 1., 2. i 3. razred"
    check(f"an entry of the user's own finds {pattern}", same(heard([text]), text.replace(pattern, "mjera")))
    mine.pop()
sound = heard(["Vidio sam", BreakCommand(700), "ga u gradu."])
check("a pause is as long as was asked for", any(700 <= ms <= 760 for ms in gaps(sound, 300)), gaps(sound, 300))
spelled = heard([CharacterModeCommand(True), "b", "c", "d", CharacterModeCommand(False)])
check("spelled letters stand apart", len(gaps(spelled, 200)) == 2, gaps(spelled, 50))
speech.speakSpelling("Bč")
synth.pauseBetweenWords = 400
sound = heard(["Vidio sam", PitchCommand(offset=1), "ga jučer."])
check("so do the words of two items, with a pause between words", sum(300 <= ms <= 460 for ms in gaps(sound, 250)) == 3, gaps(sound, 100))
synth.pauseBetweenWords = 0
check("a Serbian stretch is heard", bare(heard([LangChangeCommand("sr"), "Dobar dan, hiljadu."])))

# A stop: nothing of the long text comes after it
heard(["Prva rečenica koja je prilično dugačka i govori se neko vrijeme."] * 3, wait=False)
time.sleep(0.5)
speech.cancelSpeech()
queueHandler.pumpAll()
time.sleep(0.1)
check("after a stop only the next text is heard, whole", same(heard(["Novi tekst."]), "Novi tekst."))

synth.language = "sl"
characterProcessing.clearSpeechSymbols() if hasattr(characterProcessing, "clearSpeechSymbols") else None
quoted = characterProcessing.processSpeechSymbols("sl", "»Dober dan«", characterProcessing.SymbolLevel.NONE)
check("the Slovenian symbols are the add-on's", "»" in quoted or "narekovaj" not in quoted.lower(), quoted)
check("Boštjan speaks Slovenian", synth.availableVoices[synth.voice].displayName == "Boštjan" and bare(heard(["Dober dan."])))
synth.language = "en_gb"
british = "Born 03/04/2027, call +44 20 7946 0958."
check("Michael speaks English", synth.availableVoices[synth.voice].displayName == "Michael" and bare(heard([british])))
given = []
engineSpeak = synth._engine.speak
synth._engine.speak = lambda text, *rest, **named: (given.append(text.strip()), engineSpeak(text, *rest, **named))[1]
level = config.conf["speech"]["symbolLevel"]
for symbols in (0, 100):
    config.conf["speech"]["symbolLevel"] = symbols
    heard(["Born 03/04/2027."])
config.conf["speech"]["symbolLevel"] = level
synth._engine.speak = engineSpeak
check("... a date with slashes is a date without punctuation, and has them said with some, as in NVDA",
      given[0] == "Born 03-04-2027." and "slash" in given[1], given)
synth.voice = "josip"
synth.language = "hr"
synth.rate = 70
synth.voice = "josip"
check("Josip speaks", same(heard(["Dobar dan."]), "Dobar dan."))

# Another synthesizer, and back: the settings are saved and loaded
threads = lambda: [thread for thread in threading.enumerate() if thread.name == "laprdus.speech"]
places = lambda: (speech.speech.processText, characterProcessing.processSpeechSymbols)
hooked = lambda: any("laprdus" in function.__module__ for function in places())
with_us = hooked()
check("Linda can switch to another synthesizer", synthDriverHandler.setSynth("silence"))
check("... and nothing of Laprdus is left", not threads() and with_us and not hooked(), (threads(), with_us, hooked()))
import speechDictHandler as dictionaries
check("... and back", synthDriverHandler.setSynth("laprdus"))
synth = synthDriverHandler.getSynth()
check("with the settings it had", (synth.voice, synth.language, synth.rate) == ("josip", "hr", 70), (synth.voice, synth.language, synth.rate))
check("its voice speaks", same(heard(["Dobar dan."]), "Dobar dan."))
saved = config.conf["speech"]["laprdus"].dict()
check("Linda saves them", (saved["voice"], saved["rate"]) == ("josip", 70), saved)
check("nothing is written into the user's Laprdus folder", not os.path.exists(os.environ["XDG_CONFIG_HOME"] + "/Laprdus"))
speech.terminate()
nvwave.terminate()
'''


#: The pairs of lines of a test file for the ear (AGENTS.md, "Testing on the
#: Linux machine"): what is read must sound as what is written under it. Spoken
#: as the maintainer's Linda speaks: its own language English, the punctuation off.
LISTEN = START + r'''
import json, re
languageHandler.setLanguage("en")
config.conf["speech"]["symbolLevel"] = characterProcessing.SymbolLevel.NONE
pairs = 0
with open("/tmp/listen.txt", encoding="utf-8") as file:
    tests = re.split(r"^(?=TEST )", file.read(), flags=re.M)[1:]
for test in tests:
    title, *lines = test.splitlines()
    found = [lines[lines.index(heading) + 1] for heading in ("Pročitaj ovaj red:", "Trebaš čuti:") if heading in lines]
    # A test that asks for something to be done has no second line
    if len(found) < 2:
        continue
    label = next((line for line in lines if line.startswith("Oznaka:")), "")
    synth.language = "sl" if "slovenski" in label else "sr" if "srpski" in label else "hr"
    pairs += 1
    texts, sounds = [], []
    for line in found:
        # What the driver hands to the engine, and the engine's sound without a player, which takes its time
        given, speaks = [], synth._engine.speak
        synth._engine.speak = lambda text, *rest: given.append(text) or True
        heard([line])
        synth._engine.speak = speaks
        texts.append(" ".join(given))
        sounds.append(bare(rendered(texts[-1])))
    print("PAIR", json.dumps([synth.language, title, *found, *texts, len(sounds[0]) > 4000 and sounds[0] == sounds[1]]), flush=True)
check("there are pairs in the file", pairs)
speech.terminate()
nvwave.terminate()
'''


def speak(harness, package, checks=SPEAK):
    tmp = Path("/tmp/speak")
    (tmp / "sound").mkdir(parents=True)
    code = f"PACKAGE = {package!r}\n{checks}"
    run = harness.runChild(tmp, code, prepare="config", timeout=90, recordLevel=30,
                           env={"LINDA_AUDIO_SINK": "capture", "LINDA_AUDIO_CAPTURE_DIR": str(tmp / "sound")})
    print(run.stdout)
    if run.error:
        check("the run came to its end", False, None)
        print(run.error)
    problems = run.problems()
    check("Linda finds nothing wrong with it: no error in the log, no thread that failed", not problems)
    for problem in problems:
        print("     " + str(problem)[:3000])


def listen(harness, package):
    speak(harness, package, LISTEN)


def configuration(folder: Path, package: str, source: Path, *saved: str) -> Path:
    """A configuration of Linda's with the add-on in it, and with the lines `saved` as
    what an earlier version of the driver saved there."""
    import zipfile

    addon = folder / "addons/laprdus"
    addon.mkdir(parents=True)
    with zipfile.ZipFile(package) as archive:
        archive.extractall(addon)
    text = (source / "tests/linux/fixtures/sessionConfig/nvda.ini").read_text(encoding="utf-8")
    text = text.replace("synth = transcript", "\n\t\t".join(["synth = laprdus", *saved]).replace("\t\t[[", "\t[["))
    (folder / "nvda.ini").write_text(text, encoding="utf-8")
    return folder


def spoken(log: str) -> list[str]:
    """The texts of the log's "Speaking [...]" lines."""
    texts = []
    for line in re.findall(r"^Speaking (\[.*)$", log, re.M):
        texts.append(" ".join(a or b for a, b in re.findall(r"'((?:[^'\\]|\\.)*)'|\"((?:[^\"\\]|\\.)*)\"", line)))
    return texts


def settings(harness, package):
    import desktopSession
    import keydStandIn

    source = Path(os.environ["LINDA_CHECKOUT"])
    # The volume boost as the switch it was until 2026-12-31, turned on: the slider is at 75
    config = configuration(Path("/tmp/config"), package, source, "[[laprdus]]", "volume = 100", "volumeBoost = True")
    keys = keydStandIn.StandIn("/tmp/run/keyd.sock", sink=keydStandIn.compositorSink()).start()
    desktop = desktopSession.DesktopSession(Path("/tmp/desktop"), standIn=keys)
    fixture = desktop.startApp(desktop.fixture("gtkFixture"), title="Fixture window")
    fixture.stdout.readline()
    desktopSession.activate("Fixture window")
    Path("/tmp/sound").mkdir()
    linda = desktop.startNVDA(config, env={
        "LINDA_AUDIO_SINK": "capture", "LINDA_AUDIO_CAPTURE_DIR": "/tmp/sound", "LINDA_TEST_KEYD_SOCKET": keys.path,
        "XKB_DEFAULT_LAYOUT": "pl"})
    linda.waitForLog("Fixture window", 30)
    keys.waitFor(lambda: keys.capturing, 10)
    log = lambda: linda.text("nvda.log")
    check("Linda started with Laprdus", "Loaded synthDriver laprdus" in log())

    def press(chord, expected=None, timeout=5.0):
        """Press a key and return what is said after it, waiting for `expected`."""
        before = len(spoken(log()))
        desktop.press(chord, gap=0.05)
        deadline = time.monotonic() + timeout
        while time.monotonic() < deadline:
            said = spoken(log())[before:]
            if expected is None and said or expected is not None and any(expected in text for text in said):
                return said
            time.sleep(0.03)
        return spoken(log())[before:]

    said = press("Insert+control+v", "Laprdus", 15)
    check("the speech settings open, with Laprdus as the synthesizer", any("Laprdus" in text for text in said), said)
    press("Tab", "Change")

    # The label, the kind of control, a key that changes it, and what is said then
    steps = [
        # Linda speaks English here, whose letters have no sounds to be spelled by: the
        # switch for them comes with the first language of the list, Croatian
        ("Language", "combo box", "Home", "Croatian"), ("Voice", "combo box", "Down", None), ("Rate", "slider", "Right", "51"),
        ("Rate boost", "check box", "space", "checked"), ("Pitch", "slider", "Left", "49"),
        ("Inflection", "slider", "Right", "51"), ("Volume", "slider", "Left", "99"),
        ("Volume boost", "slider", "Right", "76"), ("Head size", "slider", "Right", "51"),
        ("Breathiness", "slider", "Right", "51"), ("Roughness", "slider", "Right", "51"),
        ("Brightness", "slider", "Right", "51"), ("Bass", "slider", "Right", "51"), ("Midrange", "slider", "Right", "51"),
        ("Treble", "slider", "Right", "51"), ("Spell letters by their sounds", "check box", "space", "not checked"),
        ("Speak numbers digit by digit", "check box", "space", "checked"),
        ("Backquote voice tags", "check box", "space", "checked"), ("Pause after a sentence (ms)", "slider", "Right", "110"),
        ("Pause after a comma (ms)", "slider", "Right", "110"), ("Pause at a new line (ms)", "slider", "Right", "110"),
        ("Pause between words (ms)", "slider", "Right", "5"), ("Spelling speed", "slider", "Right", "51"),
    ]
    for label, kind, key, expected in steps:
        said = press("Tab", label)
        check(f"{label}: is there, a {kind}", any(f"{label}: {kind}" in text or f"{label} {kind}" in text for text in said), said)
        said = press(key, expected)
        check(f"{label}: a change is said", said and (expected is None or any(expected in text for text in said)), said)
        if label in ("Language", "Voice"):
            print(f"      another {label.lower()}: {said}")
    press("Return", "Fixture window")
    press("Insert+control+v", "Laprdus", 15)
    press("Tab", "Change")
    press("Tab", "Language")
    said = press("End", "Australia")
    check("the last language is Australian English", any("Australia" in text for text in said), said)
    passed = []
    while len(passed) < 30 and not any("Speak numbers" in text for text in passed):
        passed += press("Tab")
    check("in English the switch for the sounds of letters is not there",
          any("Treble" in text for text in passed) and any("Speak numbers" in text for text in passed)
          and not any("Spell letters" in text for text in passed), passed)
    press("Escape", "Fixture window")
    # The ring stands at the rate: twice to the left is the language
    press("Insert+control+Left")
    said = press("Insert+control+Left", "Language")
    check("the settings ring has the language", any("Language" in text for text in said), said)
    said = press("Insert+control+Up")
    print("      another language in the ring:", said)
    press("Insert+control+Down")
    desktop.close()
    saved = (linda.directory / "config/nvda.ini").read_text(encoding="utf-8")
    section = re.search(r"\[\[laprdus\]\](.*?)(?=\n\s*\[|\Z)", saved, re.S)
    section = dict(re.findall(r"(\w+) = (.*)", section[1])) if section else {}
    expected = {
        "rate": "51", "rateBoost": "True", "pitch": "49", "inflection": "51", "volume": "99", "volumeBoostLevel": "76", "headSize": "51",
        "breathiness": "51", "roughness": "51", "brightness": "51", "bass": "51", "mid": "51", "treble": "51",
        "letterSounds": "False", "numbersAsDigits": "True", "voiceTags": "True", "pauseAfterSentence": "110",
        "pauseAfterComma": "110", "pauseAtNewline": "110", "pauseBetweenWords": "5", "spellingSpeed": "51"}
    wrong = {key: (section.get(key), value) for key, value in expected.items() if section.get(key) != value}
    check("Linda saved every one of them", not wrong, wrong)
    check("the switch the volume boost was is gone", "volumeBoost" not in section, section)
    print("      saved:", section)
    result = linda.result()
    problems = result.problems()
    check("Linda finds nothing wrong: no error in the log, a clean exit", not problems)
    for problem in problems:
        print("     " + str(problem)[:3000])
    errors = re.findall(r"^(?:ERROR|CRITICAL|WARNING) .*\n.*", log(), re.M)
    check("no word of Laprdus's among its warnings", not [error for error in errors if "aprdus" in error], errors)


def installed(harness, package):
    source = Path(os.environ["LINDA_CHECKOUT"])
    config = configuration(Path("/tmp/config"), package, source)
    Path("/tmp/sound").mkdir()
    log = Path("/tmp/linda.log")
    process = subprocess.Popen(
        [os.environ["LINDA_PROGRAM"], "-c", str(config), "-f", str(log), "--debug-logging"],
        env={**os.environ, "LINDA_AUDIO_SINK": "capture", "LINDA_AUDIO_CAPTURE_DIR": "/tmp/sound"})
    deadline = time.monotonic() + 40
    text = ""
    while time.monotonic() < deadline and process.poll() is None:
        text = log.read_text(encoding="utf-8", errors="replace") if log.exists() else ""
        if "Loaded synthDriver" in text and spoken(text) and any(Path("/tmp/sound").glob("*.wav")):
            break
        time.sleep(0.2)
    time.sleep(2)
    text = log.read_text(encoding="utf-8", errors="replace") if log.exists() else ""
    check("the installed Linda loads Laprdus", "Loaded synthDriver laprdus" in text)
    process.terminate()
    try:
        check("it ends cleanly", process.wait(20) == 0, process.returncode)
    except subprocess.TimeoutExpired:
        check("it ends when it is told to", False)
        process.kill()
    sound = b"".join(path.read_bytes() for path in Path("/tmp/sound").glob("*.wav"))
    check("it is heard", len(sound.strip(b"\0")) > 20000, len(sound))
    lines = [line for line in text.splitlines() if re.match(r"(ERROR|CRITICAL|WARNING)", line)]
    check("no error in its log", not [line for line in lines if not line.startswith("WARNING")], lines)
    if "Loaded synthDriver laprdus" not in text:
        print(text[-6000:])


def inside(part: str, package: str):
    sys.path.insert(0, os.environ["LINDA_CHECKOUT"] + "/tests/linux")
    import harness

    try:
        globals()[part](harness, package)
    except BaseException:
        import traceback

        check("the run came to its end", False)
        traceback.print_exc(file=sys.stdout)
        for log in Path("/tmp").glob("**/nvda.log"):
            print(log.read_text(encoding="utf-8", errors="replace")[-8000:])
    print(f"finished {part}", flush=True)
    os._exit(0)


if __name__ == "__main__":
    if sys.argv[1:2] == ["--inside"]:
        inside(*sys.argv[2:4])
    else:
        outside()

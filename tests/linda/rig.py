"""What the tests of the Linda add-on share: the package that was built,
unpacked, and its driver running without Linda.

The driver comes out of the package `cargo xtask linda` wrote
(dist/linda-<arch>/*.nvda-addon, or the file named on the command line), with
its library, voices and dictionaries, so what is tested is what is installed.
Linda's modules are the stand-ins the NVDA add-on's tests use
(tests/nvda/nvda_stubs.py), since Linda is a fork of NVDA; what differs in Linda
is here.

Everything is written into a temporary folder: the user's configuration of
Laprdus is $XDG_CONFIG_HOME/Laprdus, which points there.
"""

import atexit
import importlib.util
import json
import os
import platform
import shutil
import sys
import tempfile
import threading
import time
import types
import zipfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent.parent

SCRATCH = Path(tempfile.mkdtemp(prefix="laprdus-linda-"))
atexit.register(shutil.rmtree, SCRATCH, ignore_errors=True)

CONFIG = SCRATCH / "config" / "Laprdus"
CONFIG.mkdir(parents=True)
os.environ["XDG_CONFIG_HOME"] = str(CONFIG.parent)
# Where the NVDA driver looks for the same files
os.environ["APPDATA"] = str(CONFIG.parent)

failures = []


def check(name, ok, detail=None):
    print(f"{'ok  ' if ok else 'FAIL'} {name}{'' if ok or detail is None else f': {detail!r}'}", flush=True)
    if not ok:
        failures.append(name)


def finish():
    print(f"\n{len(failures)} failed" if failures else "\nall passed", flush=True)
    for name in failures:
        print("  " + name)
    sys.stdout.flush()
    # A speech thread a failed test left behind must not hold the process
    shutil.rmtree(SCRATCH, ignore_errors=True)
    os._exit(1 if failures else 0)


def package() -> Path:
    if len(sys.argv) > 1:
        return Path(sys.argv[1]).resolve()
    folder = ROOT / "dist" / f"linda-{platform.machine()}"
    found = sorted(folder.glob("*.nvda-addon"), key=lambda path: path.stat().st_mtime)
    if not found:
        sys.exit(f"There is no add-on in {folder}: build it first with cargo xtask linda")
    return found[-1]


def unpacked() -> Path:
    folder = SCRATCH / "laprdus"
    if not folder.exists():
        with zipfile.ZipFile(package()) as archive:
            archive.extractall(folder)
    return folder


# --- Linda's modules

sys.path.insert(0, str(ROOT / "tests" / "nvda"))
import nvda_stubs as S  # noqa: E402

#: What happened, in order: ("audio", samples), ("silence", bytes), ("stop",),
#: ("idle",), ("index", number), ("done",)
EVENTS = []
#: Called by the player with the event before it takes a sound
HOOKS = {"feed": None, "stop": None}
#: The arguments of every player that was made
PLAYERS = []


class WavePlayer:
    """Linda's nvwave.WavePlayer as the driver sees it: samples, or for None
    silence of so many bytes."""

    def __init__(self, **arguments):
        PLAYERS.append(arguments)

    def feed(self, data, size=None, onDone=None):
        if data is None:
            assert size and size % 2 == 0, size
            event = ("silence", size)
        else:
            assert isinstance(data, bytes) and data and size is None
            event = ("audio", data)
        EVENTS.append(event)
        if HOOKS["feed"]:
            HOOKS["feed"](event)

    def stop(self):
        EVENTS.append(("stop",))
        if HOOKS["stop"]:
            HOOKS["stop"]()

    def idle(self):
        EVENTS.append(("idle",))

    def pause(self, switch):
        EVENTS.append(("pause", switch))


class Configuration(dict):
    """Linda's configuration with the base profile alone, which is what is in force."""

    def __init__(self, values):
        super().__init__(values)
        self.profiles = [self]
        self._dirtyProfiles = set()

    def listProfiles(self):
        return []


sys.modules["nvwave"].WavePlayer = WavePlayer
S.config.conf = Configuration(S.config.conf)
S.config.conf["audio"] = {"outputDevice": "default"}
S.synthIndexReached.notify = lambda synth, index: EVENTS.append(("index", index))
S.synthDoneSpeaking.notify = lambda synth: EVENTS.append(("done",))


class AddonError(Exception):
    pass


S.addonHandler.AddonError = AddonError
S.wx.GetApp = lambda: S.wx
#: Every line of the log above debug, as (level, text)
LOG = []
S.logHandler.log._p = lambda level, message, *a: LOG.append((level, str(message % a if a else message)))


def _terminate(self):
    """Linda's Driver.terminate saves the settings."""
    self.saveSettings()


#: The entries of the user's speech dictionaries in Linda: (pattern, replacement)
USER_DICTIONARY = []
#: Linda's symbol tables; a test puts another function into the list
TABLES = [S.processSpeechSymbols]


def _speak_module() -> types.ModuleType:
    """Linda's speech.speech: speak() hands every text to processText(), with the
    language of its stretch, which applies the user's dictionaries and reads the
    symbols by that language's table."""
    module = types.ModuleType("speech.speech")

    def processText(locale, text, symbolLevel, normalize=False):
        for pattern, replacement in USER_DICTIONARY:
            text = text.replace(pattern, replacement)
        return S.characterProcessing.processSpeechSymbols(locale, text, symbolLevel)

    module.processText = module.untouched = processText
    return module


S.speech.speech = sys.modules["speech.speech"] = _speak_module()
S.characterProcessing.processSpeechSymbols = S.characterProcessing.untouched = (
    lambda locale, text, level: TABLES[0](locale, text, level))

S.SynthDriver.terminate = _terminate
S.SynthDriver.pause = lambda self, switch: None


class _StandardSetting(str):
    """Linda's own settings have an id, as the driver's; in the stand-ins they are
    their ids."""

    @property
    def id(self):
        return str(self)


for _name in ("Voice", "Language", "Rate", "RateBoost", "Pitch", "Inflection", "Volume"):
    _setting_id = getattr(S.SynthDriver, f"{_name}Setting")()
    setattr(S.SynthDriver, f"{_name}Setting", classmethod(lambda cls, id=_setting_id: _StandardSetting(id)))


class VoiceSettingsPanel(S.VoiceSettingsPanel):
    """Linda's panel renews every list itself when it is asked to, and shows the
    settings the driver has then."""

    def __init__(self, synth):
        super().__init__(synth)
        self.updates = 0
        self.languageList = types.SimpleNamespace(GetSelection=lambda: self._language)
        self._show()

    def _show(self):
        self._language = list(self.synth.availableLanguages).index(self.synth.language)
        self.shown = [setting.id for setting in self.synth.supportedSettings]

    def updateDriverSettings(self, changedSetting=None):
        self.updates += 1
        self._show()
        self._voices = list(self.synth.availableVoices.values())
        self.voiceList.Set([voice.displayName for voice in self._voices])
        self.voiceList.SetSelection([voice.id for voice in self._voices].index(self.synth.voice))


sys.modules["gui.settingsDialogs"].VoiceSettingsPanel = VoiceSettingsPanel


def _setting_with_everything(cls):
    """The stand-ins keep a setting's id and default; these keep the labels and
    the settings ring too, to compare the two drivers."""
    real = cls.__init__

    def init(self, id, displayNameWithAccelerator, availableInSettingsRing=False, **rest):
        real(self, id, displayNameWithAccelerator, availableInSettingsRing=availableInSettingsRing, **rest)
        self.displayNameWithAccelerator = displayNameWithAccelerator
        self.availableInSettingsRing = availableInSettingsRing

    cls.__init__ = init


_setting_with_everything(sys.modules["autoSettingsUtils.driverSetting"].DriverSetting)


# --- The drivers


def load(name: str, folder: Path) -> types.ModuleType:
    """The package `folder` as the module `name`."""
    spec = importlib.util.spec_from_file_location(name, folder / "__init__.py", submodule_search_locations=[str(folder)])
    module = importlib.util.module_from_spec(spec)
    sys.modules[name] = module
    spec.loader.exec_module(module)
    return module


def linda_driver() -> types.ModuleType:
    return load("linda_laprdus", unpacked() / "synthDrivers" / "laprdus")


def new_synth(driver, **settings):
    """The driver as Linda starts it: made, then its settings set, then the one
    that speaks."""
    S.config.conf["speech"].pop("laprdus", None)
    synth = driver.SynthDriver()
    synth.initSettings()
    for setting, value in {"language": "hr", "voice": "zvonko", **settings}.items():
        setattr(synth, setting, value)
    S.CURRENT_SYNTH[0] = synth
    del EVENTS[:]
    return synth


def wait_for(condition, seconds=20.0) -> bool:
    deadline = time.monotonic() + seconds
    while not condition():
        if time.monotonic() > deadline:
            return False
        time.sleep(0.002)
    return True


def run(synth, sequence) -> list:
    """Speak a sequence and return what happened until all of it was spoken."""
    del EVENTS[:]
    synth.speak(sequence)
    wait_for(lambda: ("done",) in EVENTS)
    return list(EVENTS)


def audio(events) -> bytes:
    """The samples played, without the driver's own silences."""
    return b"".join(event[1] for event in events if event[0] == "audio")


def played(events) -> bytes:
    """The samples played with the silences."""
    return b"".join(event[1] if event[0] == "audio" else bytes(event[1]) for event in events if event[0] in ("audio", "silence"))


def silences(events) -> list[int]:
    """The lengths of the driver's own silences, ms."""
    return [round(event[1] / 2 / 22.05) for event in events if event[0] == "silence"]


def indexes(events) -> list[int]:
    return [event[1] for event in events if event[0] == "index"]


def kinds(events) -> list[str]:
    """What happened, one word for the pieces of one sound."""
    words = [event[0] for event in events]
    return [word for at, word in enumerate(words) if at == 0 or word != "audio" or words[at - 1] != "audio"]


_time = [time.time()]


def write_config(name: str, contents) -> Path:
    """Write a file of the user's configuration, at a time of its own, which is
    how the driver sees that it was changed."""
    path = CONFIG / name
    if isinstance(contents, bytes):
        path.write_bytes(contents)
    else:
        path.write_text(contents if isinstance(contents, str) else json.dumps(contents), encoding="utf-8")
    _time[0] += 5
    os.utime(path, (_time[0], _time[0]))
    return path


def clear_config():
    for path in CONFIG.iterdir():
        path.unlink()


def speech_threads() -> list[threading.Thread]:
    return [thread for thread in threading.enumerate() if thread.name == "laprdus.speech"]

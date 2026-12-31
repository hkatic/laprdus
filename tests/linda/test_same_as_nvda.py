#!/usr/bin/env python3
"""The Linda driver has the settings of the NVDA driver and speaks the same.

    python3 tests/linda/test_same_as_nvda.py [PACKAGE]

Both drivers run here, with the same library (rig.py), and get the same speech
sequences. A change of one that belongs in the other fails here. What differs on
purpose: the driver's own pauses are silence for Linda's player, where the NVDA
driver feeds zero samples.
"""

import ctypes
import shutil
import sys
import types

import rig
from rig import ROOT, S, SCRATCH, check, unpacked

from speech.commands import (
    BreakCommand,
    CharacterModeCommand,
    IndexCommand,
    LangChangeCommand,
    PitchCommand,
    RateCommand,
    VolumeCommand,
)

linda = rig.linda_driver()


def nvda_driver():
    """The NVDA driver on Linux: Windows's way of loading a library is ctypes's
    ordinary one here, and its DLL is this package's library."""
    ctypes.WINFUNCTYPE = ctypes.CFUNCTYPE
    ctypes.windll = types.SimpleNamespace(LoadLibrary=ctypes.CDLL)
    folder = SCRATCH / "nvda" / "laprdus"
    source = ROOT / "src/platform/windows/nvda/addon/synthDrivers/laprdus"
    ours = unpacked() / "synthDrivers" / "laprdus"
    folder.mkdir(parents=True)
    for module in ("__init__.py", "_laprdus.py"):
        shutil.copy(source / module, folder)
    (folder / "laprd64.dll").symlink_to(ours / "liblaprdus.so")
    for data in ("voices", "dictionaries"):
        (folder / data).symlink_to(ours / data)
    return rig.load("nvda_laprdus", folder)


class ZeroPlayer(rig.WavePlayer):
    """The NVDA driver's player: its pauses come as zero samples, in a piece of
    their own."""

    def __init__(self, *arguments, **named):
        super().__init__(**named)

    def feed(self, data, *rest, **named):
        data = bytes(data)
        if any(data):
            super().feed(data)
        elif data:
            super().feed(None, len(data))

    def sync(self):
        pass

    def close(self):
        pass


nvda = nvda_driver()


def new_nvda(**settings):
    """The NVDA driver, spoken with once: it makes its player at the first word."""
    sys.modules["nvwave"].WavePlayer = ZeroPlayer
    try:
        synth = rig.new_synth(nvda, **settings)
        rig.run(synth, ["Prva riječ."])
        return synth
    finally:
        sys.modules["nvwave"].WavePlayer = rig.WavePlayer


def test_settings():
    def described(driver):
        found = []
        for setting in driver.SynthDriver._allSettings:
            keys = ("id", "displayNameWithAccelerator", "displayName", "defaultVal", "availableInSettingsRing",
                    "minVal", "maxVal", "minStep", "normalStep", "largeStep")
            found.append(setting if isinstance(setting, str) else
                         (type(setting).__name__, *(getattr(setting, key, None) for key in keys)))
        return found

    ours, theirs = described(linda), described(nvda)
    check("the same number of settings", len(ours) == len(theirs), (len(ours), len(theirs)))
    for mine, other in zip(ours, theirs):
        name = mine if isinstance(mine, str) else mine[1]
        check(f"the setting {name} is NVDA's: label, default, range, steps, ring", mine == other, (mine, other))
    check("the same speech commands", linda.SynthDriver.supportedCommands == nvda.SynthDriver.supportedCommands)


VALUES = {
    "rate": (0, 30, 50, 80, 100), "pitch": (0, 45, 100), "inflection": (0, 70), "volume": (10, 100),
    "rateBoost": (True, False), "volumeBoostLevel": (0, 60, 75, 100), "headSize": (20,), "breathiness": (80,),
    "roughness": (70,), "brightness": (10,), "bass": (90,), "mid": (15,), "treble": (85,),
    "numbersAsDigits": (True,), "pauseAfterSentence": (640,), "pauseAfterComma": (330,), "pauseAtNewline": (2000,),
    "pauseBetweenWords": (145,), "voice": ("stojan", "josip", "detence", "sazlija"),
}
SPELLING = {"letterSounds": (False,), "spellingSpeed": (0, 25)}
TEXT = ["Dobar dan. Danas je 25 stupnjeva, a sutra\nnovi red."]
SPELLED = [CharacterModeCommand(True), "b", "Č", CharacterModeCommand(False)]


def test_every_setting_does_the_same(ours, theirs):
    for values, sequence in ((VALUES, TEXT), (SPELLING, SPELLED)):
        # The first letter waits for the pause owed after the one before
        rig.run(theirs, sequence)
        rig.run(ours, sequence)
        first = rig.run(ours, sequence)
        plain, pauses = rig.audio(first), sum(rig.silences(first))
        for setting, tried in values.items():
            before = getattr(ours, setting)
            for value in tried:
                setattr(ours, setting, value)
                setattr(theirs, setting, value)
                mine, other = rig.run(ours, sequence), rig.run(theirs, sequence)
                # Where nothing is spelled the two are the same to the sample, however it was cut
                same = rig.played(mine) == rig.played(other)
                check(f"{setting} = {value}: the same speech", same or rig.audio(mine) == rig.audio(other))
                check(f"{setting} = {value}: the same pauses", same or same_silences(mine, other), silences_of(mine, other))
                if value != before:
                    changed = rig.audio(mine) != plain or abs(sum(rig.silences(mine)) - pauses) > 50
                    check(f"{setting} = {value}: changes the speech", changed)
            setattr(ours, setting, before)
            setattr(theirs, setting, before)
        check("back at the start", rig.audio(rig.run(ours, sequence)) == plain)


def silences_of(mine, other):
    return rig.silences(mine), rig.silences(other)


def same_silences(mine, other):
    """A pause owed after a letter is less the time since: as long as the
    machine took."""
    lengths = silences_of(mine, other)
    return len(lengths[0]) == len(lengths[1]) and all(abs(a - b) <= 25 for a, b in zip(*lengths))


def tagged(text):
    return text.replace("`", "\u2035")


SEQUENCES = {
    "one text": ["Dobar dan. Kako ste? Hvala, dobro."],
    "texts with indexes": ["Prvi redak.", IndexCommand(1), "Drugi redak.", IndexCommand(2)],
    "an index before the text": [IndexCommand(1), "Tekst.", IndexCommand(2)],
    "indexes without text": [IndexCommand(1), IndexCommand(2), IndexCommand(3)],
    "items of a control": ["Datoteka  ", "izbornik  ", "1 od 7  ", IndexCommand(1)],
    "a cell": ["Marijan  ", "A 3  ", IndexCommand(1)],
    "a character": ["a", IndexCommand(1)],
    "a spelled word": [CharacterModeCommand(True), "d", IndexCommand(1), "a", IndexCommand(2), "n", IndexCommand(3),
                       CharacterModeCommand(False)],
    "words in character mode": [CharacterModeCommand(True), "crta", "b", CharacterModeCommand(False), "kraj"],
    "a raised capital": ["veliko ", PitchCommand(offset=30), CharacterModeCommand(True), "B", PitchCommand(),
                         CharacterModeCommand(False), "slovo", IndexCommand(1)],
    "a change replayed at the start": [PitchCommand(offset=30), "Dobar dan", IndexCommand(1)],
    "a multiplied pitch": [PitchCommand(multiplier=1.4), "Dobar dan", PitchCommand(multiplier=0.5), "Dobar dan"],
    "rate and volume": [RateCommand(multiplier=1.5), "brzo", RateCommand(), VolumeCommand(offset=-50), "tiho",
                        VolumeCommand(), "glasno", IndexCommand(1)],
    "a pause": ["Vidio sam", BreakCommand(500), "ga u gradu.", IndexCommand(1)],
    "a pause between indexes": ["Prvi.", IndexCommand(1), BreakCommand(300), IndexCommand(2), "Drugi."],
    "a delayed description": [CharacterModeCommand(True), "b", CharacterModeCommand(False), IndexCommand(1),
                              BreakCommand(1000), "Biokovo", IndexCommand(2)],
    "a language": ["Mlijeko 200", LangChangeCommand("sr"), "Mleko 200", LangChangeCommand("sl_SI"), "Mleko 200",
                   LangChangeCommand(None), "Mlijeko 200", IndexCommand(1)],
    "a language of others": [LangChangeCommand("de"), "Guten Tag 200", LangChangeCommand("ja"), "Tekst"],
    "a tag": [tagged("`vs90 Dobar dan."), IndexCommand(1), "Dobar dan."],
    "a tag over commands": [tagged("`vs90 Dobar dan."), PitchCommand(offset=20), "Dobar dan.", PitchCommand(), "a",
                            "Dobar dan."],
    "a character, then a text after a tag": ["1", IndexCommand(1), "Dobar dan."],
    "a document": ["<speak>Dobar <break time='1s'/> dan.</speak>"],
    "nothing to say": ["  ", IndexCommand(1), "\u200b", IndexCommand(2), "...", IndexCommand(3)],
    "signs": ["\u2022", IndexCommand(1), "漢", IndexCommand(2), "🙂", IndexCommand(3), "\u0301"],
}


def test_sequences(ours, theirs, label=""):
    for name, sequence in SEQUENCES.items():
        mine, other = rig.run(ours, sequence), rig.run(theirs, sequence)
        same = rig.audio(mine) == rig.audio(other)
        check(f"{name}{label}: the same sound", same, (len(rig.audio(mine)), len(rig.audio(other))))
        check(f"{name}{label}: the same silences", same_silences(mine, other), silences_of(mine, other))
        check(f"{name}{label}: the same indexes", rig.indexes(mine) == rig.indexes(other),
              (rig.indexes(mine), rig.indexes(other)))
        order = [[kind for kind in rig.kinds(events) if kind in ("audio", "silence", "index", "done")]
                 for events in (mine, other)]
        check(f"{name}{label}: in the same order", order[0] == order[1], order)


def test_languages(ours, theirs):
    for language in ("sr", "bs", "sl", "pl", "es", "en_us", "en_gb", "en_au", "hr"):
        ours.language = language
        theirs.language = language
        lists = [[(voice.id, voice.displayName) for voice in synth.availableVoices.values()] for synth in (ours, theirs)]
        check(f"{language}: the same voices under the same names", lists[0] == lists[1], lists)
        mine, other = rig.run(ours, TEXT), rig.run(theirs, TEXT)
        check(f"{language}: the same speech", rig.audio(mine) == rig.audio(other) and rig.audio(mine))
    names = [[(key, info.displayName) for key, info in synth.availableLanguages.items()] for synth in (ours, theirs)]
    check("the same languages", names[0] == names[1], names)


def test_the_settings_file():
    """What the drivers take from settings.json, the forced values above all."""
    for name, settings in {
        "forced": {"version": "2.0", "speech": {"speed": 1.4, "pitch": 0.8, "volume": 0.5, "emoji": True},
                   "force": {"speed": True, "pitch": "yes", "volume": 1}, "pauses": {"spelling": 370}},
        "the voice's own": {"version": "2.0", "speech": {"speed": 1.3, "pitch": 1.2, "volume": 0.4}},
        "of version 1.0": {"version": "1.0", "speech": {"speed": 1.3, "pitch": 1.2, "inflection": True}},
        "with values of the wrong kind": {"version": 7, "speech": {"speed": "fast", "pitch": None, "volume": [1]},
                                          "force": [], "pauses": {"spelling": "x"}},
    }.items():
        rig.write_config("settings.json", settings)
        ours = rig.new_synth(linda, rate=70, pitch=40, volume=90)
        theirs = new_nvda(rate=70, pitch=40, volume=90)
        for sequence in (["Dobar dan 🙂."], SPELLED, SEQUENCES["a raised capital"], SEQUENCES["rate and volume"]):
            mine, other = rig.run(ours, sequence), rig.run(theirs, sequence)
            check(f"settings.json {name}: the same speech", rig.audio(mine) == rig.audio(other) and rig.audio(mine))
            check(f"settings.json {name}: the same pauses", same_silences(mine, other), silences_of(mine, other))
        ours.terminate()
        theirs.terminate()
    rig.clear_config()


if __name__ == "__main__":
    test_settings()
    ours = rig.new_synth(linda)
    theirs = new_nvda()
    test_sequences(ours, theirs)
    ours.voiceTags = theirs.voiceTags = True
    test_sequences(ours, theirs, " (voice tags on)")
    ours.voiceTags = theirs.voiceTags = False
    test_every_setting_does_the_same(ours, theirs)
    test_languages(ours, theirs)
    ours.terminate()
    theirs.terminate()
    test_the_settings_file()
    rig.finish()

#!/usr/bin/env python3
"""Tests of the Linda driver without Linda, on the package that was built.

    cargo xtask linda
    python3 tests/linda/test_driver.py [PACKAGE]

What the driver shares with the NVDA driver (settings, the sound of a sequence)
is compared with it in test_same_as_nvda.py. Here is what a comparison does not
show: starting and closing, stopping in the middle, settings changed meanwhile,
the user's files, the voice lists, and the hooks for the text.
"""

import gc
import json
import os
import sys
import threading
import time
import weakref

import rig
from rig import CONFIG, EVENTS, HOOKS, LOG, PLAYERS, S, TABLES, check, new_synth, run, wait_for, write_config

from speech.commands import (
    BreakCommand,
    CharacterModeCommand,
    IndexCommand,
    LangChangeCommand,
    PitchCommand,
)

driver = rig.linda_driver()
library = driver._laprdus

LONG = "Prva rečenica. Druga rečenica. Treća rečenica."
#: What the driver gives the player for a backquote (the speech filter's carrier)
TAG = "\u2035"


def handlers():
    """How many of the driver's hooks Linda's modules hold."""
    text = S.speech.speech.processText is not S.speech.speech.untouched
    symbols = S.characterProcessing.processSpeechSymbols is not S.characterProcessing.untouched
    return text + symbols + len(S.extensions.filter_speechSequence.handlers)


def spoken(synth, text) -> bytes:
    """What the engine says when it is asked directly."""
    sound = []
    synth._engine.speak(text, lambda samples: sound.append(samples) and False)
    return b"".join(sound)


def nothing_left(name, ended=True):
    check(f"{name}: no speech thread is left", wait_for(lambda: not rig.speech_threads(), 3) == ended)
    check(f"{name}: no handler is left in Linda", handlers() == 0 and "sub" not in vars(S.BUILTIN_DICTIONARY))


def test_start_and_close():
    del PLAYERS[:]
    S.config.conf["audio"]["outputDevice"] = "zvučnik"
    check("the driver is offered", driver.SynthDriver.check())
    synth = new_synth(driver)
    check("one player, on the sound device chosen in Linda", PLAYERS == [
        {"channels": 1, "samplesPerSec": 22050, "bitsPerSample": 16, "outputDevice": "zvučnik"}], PLAYERS)
    S.config.conf["audio"]["outputDevice"] = "default"
    check("the settings folder is the engine's own", synth._configFolder == str(CONFIG))
    check("the first word is spoken", rig.audio(run(synth, ["Dobar dan."])) == spoken(synth, "Dobar dan."))
    check("nothing is written into the user's folder", not list(CONFIG.iterdir()))
    synth.terminate()
    check("closing saves the settings", "voice" in S.config.conf["speech"]["laprdus"])
    check("the engine is destroyed", synth._engine._handle is None)
    nothing_left("closed")

    S.CURRENT_SYNTH[0] = None
    gone = weakref.ref(synth)
    del synth
    gc.collect()
    check("the closed driver is let go of", gone() is None)

    for language, expected in (("sl_SI", "sl"), ("sr", "sr"), ("en", "en_us"), ("en_GB", "en_gb"), ("de_CH", "hr")):
        S.sys.modules["languageHandler"].getLanguage = lambda language=language: language
        synth = driver.SynthDriver()
        check(f"with Linda in {language} the language is {expected}", synth.language == expected)
        synth.initSettings()
        synth.terminate()
    S.sys.modules["languageHandler"].getLanguage = lambda: "hr"


def test_a_start_that_fails():
    def fails(name, error):
        try:
            driver.SynthDriver()
            check(f"{name}: the driver does not start", False)
        except error as e:
            check(f"{name}: the reason is given", str(e) != "", str(e))
        nothing_left(name)

    real, library._library = library._library, None
    path, library.LIBRARY = library.LIBRARY, str(CONFIG / "none.so")
    check("without the library the driver is not offered", not driver.SynthDriver.check())
    fails("without the library", OSError)
    broken = write_config("liblaprdus.so", b"no library")
    library.LIBRARY = str(broken)
    fails("with a library that does not load", OSError)
    broken.unlink()
    library._library, library.LIBRARY = real, path

    voices, library.VOICES = library.VOICES, str(CONFIG)
    synth = new_synth(driver)
    synth.voice = "josip"
    check("without the recordings the voice before speaks on, and the log says why",
          any(level == "ERROR" for level, _ in LOG) and rig.audio(run(synth, ["Dobar dan."])))
    synth.terminate()
    library.VOICES = voices

    real_player = rig.S.sys.modules["nvwave"].WavePlayer

    def no_device(**arguments):
        raise OSError("no sound device")

    S.sys.modules["nvwave"].WavePlayer = no_device
    fails("without a sound device", OSError)
    S.sys.modules["nvwave"].WavePlayer = real_player

    # A value of Linda's configuration that is out of range: Linda forgets the driver
    unregistered = []
    real_settings = S.SynthDriver.initSettings
    S.SynthDriver.initSettings = lambda self: 1 / 0
    driver.SynthDriver._unregisterConfigSaveAction = lambda self: unregistered.append(self)
    synth = driver.SynthDriver()
    try:
        synth.initSettings()
        check("settings that cannot be loaded are Linda's to report", False)
    except ZeroDivisionError:
        check("settings that cannot be loaded are Linda's to report", True)
    check("... and the driver saves none after that", unregistered == [synth])
    nothing_left("with settings that cannot be loaded")
    S.SynthDriver.initSettings = real_settings
    del driver.SynthDriver._unregisterConfigSaveAction
    del LOG[:]


def test_indexes():
    synth = new_synth(driver)
    events = run(synth, ["Prvi redak.", IndexCommand(1), "Drugi redak.", IndexCommand(2)])
    check("an index is reported when the text after it begins, the last at the end",
          rig.kinds(events) == ["audio", "idle", "index", "audio", "idle", "index", "done"], rig.kinds(events))
    events = run(synth, [IndexCommand(1), IndexCommand(2), "\u200b", IndexCommand(3)])
    check("indexes without a sound are reported", rig.indexes(events) == [1, 2, 3])

    real = synth._engine.speak
    synth._engine.speak = lambda *a, **k: 1 / 0
    events = run(synth, ["Tekst.", IndexCommand(1), "Tekst.", IndexCommand(2)])
    synth._engine.speak = real
    check("a text that cannot be spoken costs no index", rig.kinds(events) == ["index", "index", "done"], events)
    check("... and is in the log", [level for level, _ in LOG] == ["ERROR", "ERROR"], LOG)
    del LOG[:]
    check("the next text is spoken", rig.audio(run(synth, ["Tekst."])) == spoken(synth, "Tekst."))
    # (a question mark in its place made a question of the text; ISSUES.md I-284)
    check("half a character is left out, and the text is spoken",
          rig.audio(run(synth, ["Stigla je\ud83c"])) == spoken(synth, "Stigla je") != spoken(synth, "Stigla je?"))
    synth.speak([])
    synth.speak(["  "])
    time.sleep(0.05)
    check("nothing to say is nothing", rig.audio(run(synth, ["Tekst."])) == spoken(synth, "Tekst."))
    synth.terminate()


def test_silences():
    """Linda leaves out silent samples before the first sound: the driver's
    pauses must be silence, not samples."""
    synth = new_synth(driver)
    letters = [CharacterModeCommand(True), "b", "c", "d", CharacterModeCommand(False)]
    run(synth, letters)
    pauses = rig.silences(run(synth, letters))
    check("spelled letters stand apart", len(pauses) == 3 and all(150 < ms <= 320 for ms in pauses), pauses)
    synth.spellingSpeed = 0
    slower = rig.silences(run(synth, letters))
    check("... further at a lower spelling speed", min(slower[1:]) > max(pauses) + 100, (pauses, slower))
    synth.spellingSpeed = 50
    events = run(synth, [CharacterModeCommand(True), "b", CharacterModeCommand(False), BreakCommand(1000), "Biokovo"])
    check("a pause of Linda's is as long as Linda says and takes the place of the letter's",
          rig.silences(events)[-1:] == [1000] and len(rig.silences(events)) <= 2, rig.silences(events))
    check("a pause of no length is none", not rig.silences(run(synth, ["Tekst.", BreakCommand(0), "tekst."])))

    synth.pauseBetweenWords = 500
    events = run(synth, ["Vidio sam", IndexCommand(1), "ga u gradu.", IndexCommand(2)])
    check("a pause between words is kept between two items too", sum(rig.silences(events)) == 500, rig.silences(events))
    begun = [after for before, after in zip([("start",), *events], events) if after[0] == "audio" != before[0]]
    check("... and no item begins with silent samples", len(begun) == 2 and all(event[1].strip(b"\0") for event in begun))
    synth.pauseBetweenWords = 0
    synth.voiceTags = True
    check("so is the pause of a voice tag before a text", sum(rig.silences(run(synth, [TAG + "p700 Tekst."]))) == 700)
    synth.voiceTags = False
    synth.terminate()


def test_cancel():
    synth = new_synth(driver)
    whole, after = spoken(synth, LONG), spoken(synth, "Novi tekst.")
    engine = synth._engine

    def stopped(name, events, whole_of=b""):
        check(f"{name}: no index and no end is reported", not {"index", "done"} & set(rig.kinds(events)), rig.kinds(events))
        check(f"{name}: the player is stopped last", events and events[-1] == ("stop",), rig.kinds(events))
        events = run(synth, ["Novi tekst.", IndexCommand(9)])
        check(f"{name}: the next utterance is whole", rig.audio(events) == after and rig.indexes(events) == [9])
        check(f"{name}: ... and waits for no pause", not rig.silences(events))

    def speak_and_wait(sequence):
        """Until the thread waits for the next utterance."""
        del EVENTS[:]
        synth.speak(sequence)
        time.sleep(0.01)
        wait_for(lambda: synth._utterances.empty() and not synth._engineLock.locked())
        time.sleep(0.05)
        return list(EVENTS)

    # The thread has the item and is about to synthesize it
    for method, sequence in (("speak", [LONG, IndexCommand(1)]),
                             ("spell", [CharacterModeCommand(True), "b", CharacterModeCommand(False), IndexCommand(1)])):
        real = getattr(engine, method)

        def first(*arguments):
            setattr(engine, method, real)
            synth.cancel()
            return real(*arguments)

        setattr(engine, method, first)
        events = speak_and_wait(sequence)
        check(f"cancel before {method}(): nothing is played", not rig.audio(events))
        stopped(f"cancel before {method}()", events)

    # Its first clause is being played
    def on_feed(_event):
        HOOKS["feed"] = None
        synth.cancel()

    HOOKS["feed"] = on_feed
    events = speak_and_wait([LONG, IndexCommand(1), "Još teksta.", IndexCommand(2)])
    fed = [event for event in events if event[0] == "audio"]
    check("cancel during a feed: only that piece was fed", len(fed) == 1 and whole.startswith(fed[0][1]))
    stopped("cancel during a feed", events)

    # The stop came just before the feed, which then plays whole: the driver stops it
    real_feed = synth._player.feed

    def late(data, size=None):
        synth._player.feed = real_feed
        synth.cancel()
        real_feed(data, size)

    synth._player.feed = late
    events = speak_and_wait([LONG, IndexCommand(1)])
    check("cancel just before a feed: the player is stopped after it",
          rig.kinds(events) == ["stop", "audio", "stop"], rig.kinds(events))
    stopped("cancel just before a feed", events)

    # A pause, and what is in the queue behind it
    HOOKS["feed"] = on_feed
    del EVENTS[:]
    synth.speak([BreakCommand(1000), "Biokovo", IndexCommand(1)])
    synth.speak(["Još teksta.", IndexCommand(2)])
    wait_for(lambda: ("stop",) in EVENTS)
    time.sleep(0.1)
    check("cancel during a pause: nothing after it is played", not rig.audio(EVENTS) and rig.silences(EVENTS) == [1000])

    # Said straight after a cancel, as a screen reader does at every key
    del EVENTS[:]
    for _ in range(30):
        synth.speak([LONG, IndexCommand(1)])
        time.sleep(0.003)
        synth.cancel()
    del EVENTS[:]
    synth.speak(["Novi tekst.", IndexCommand(9)])
    wait_for(lambda: ("done",) in EVENTS)
    check("after thirty stops the last utterance is whole", rig.audio(EVENTS).endswith(after) and rig.indexes(EVENTS) == [9])

    synth.pause(True)
    synth.pause(False)
    check("a pause reaches the player", EVENTS[-2:] == [("pause", True), ("pause", False)])
    synth.cancel()
    synth.terminate()
    nothing_left("cancelled")


def test_settings_while_speaking():
    """Linda sets a setting from its own thread. It must not wait for the speech,
    and the text being synthesized must not lose its voice."""
    synth = new_synth(driver)
    whole, after = spoken(synth, LONG), spoken(synth, "Novi tekst.")
    waited = []

    def change(_event):
        HOOKS["feed"] = None
        began = time.monotonic()
        setter = threading.Thread(target=lambda: (setattr(synth, "voice", "stojan"), setattr(synth, "rate", 90)))
        setter.start()
        setter.join(5)
        waited.append(time.monotonic() - began)

    HOOKS["feed"] = change
    events = run(synth, [LONG, IndexCommand(1)])
    check("a setting changed in the middle does not wait", waited and waited[0] < 0.5, waited)
    check("... and leaves the text as it was", rig.audio(events) == whole)
    changed = rig.audio(run(synth, ["Novi tekst."]))
    check("the next text has the new voice and rate", changed == spoken(synth, "Novi tekst.") != after)

    # Many changes against a speaking thread: none is lost, none deadlocks
    def many(setting):
        for value in list(range(0, 101, 4)) + [50]:
            setattr(synth, setting, value)

    del EVENTS[:]
    synth.speak([LONG, IndexCommand(1)] * 5)
    threads = [threading.Thread(target=many, args=(setting,)) for setting in ("headSize", "bass", "breathiness")]
    for thread in threads:
        thread.start()
    for thread in threads:
        thread.join(10)
    check("the settings are taken while it speaks", not any(thread.is_alive() for thread in threads))
    check("everything is spoken", wait_for(lambda: ("done",) in EVENTS) and len(rig.indexes(EVENTS)) == 5)
    wait_for(lambda: not synth._engineCalls)
    check("the last value of each is the engine's",
          [synth._engine.get(name) for name in ("head_size", "bass", "breathiness")] == [50, 50, 50])
    synth.terminate()


def test_close_while_speaking():
    def close(stops_needed, release=None):
        """Close a driver whose player waits in feed() until it was stopped so
        many times (None: a device that hangs)."""
        synth = new_synth(driver)
        thread, let_go = synth._speechThread, release or threading.Event()
        feeding, stops, destroyed = threading.Event(), [], []
        real_destroy = synth._engine.destroy

        def destroy():
            destroyed.append(thread.is_alive())
            real_destroy()

        synth._engine.destroy = destroy

        def feed(_event):
            feeding.set()
            let_go.wait(10)

        def stop():
            stops.append(1)
            if stops_needed is not None and len(stops) >= stops_needed:
                let_go.set()

        HOOKS.update(feed=feed, stop=stop)
        synth.speak([LONG, IndexCommand(1)])
        check("the thread is in the player", feeding.wait(10))
        del EVENTS[:]
        began = time.monotonic()
        synth.terminate()
        took = time.monotonic() - began
        HOOKS.update(feed=None, stop=None)
        return synth, thread, destroyed, took

    for name, stops in (("closed while a text is played", 1), ("closed just before a text is played", 3)):
        synth, thread, destroyed, took = close(stops)
        check(f"{name}: at once, the engine after the thread", took < 0.9 and destroyed == [False], (took, destroyed))
        check(f"{name}: nothing is reported or played", not {"index", "done", "audio"} & set(rig.kinds(EVENTS)))
        nothing_left(name)

    release = threading.Event()
    synth, thread, destroyed, took = close(None, release)
    check("a sound device that hangs does not hold Linda", took < 3, took)
    check("... and its thread keeps the engine", thread.is_alive() and not destroyed and synth._engine._handle)
    check("... which the log says", any("does not end" in message for _, message in LOG), LOG)
    nothing_left("a device that hangs", ended=False)
    del LOG[:]
    release.set()
    thread.join(10)
    check("the thread ends when the device lets go", not thread.is_alive())


def test_the_users_files():
    S.CURRENT_SYNTH[0] = None
    synth = new_synth(driver)
    plain = rig.audio(run(synth, ["Riječ abrakadabra."]))
    entry = {"grapheme": "abrakadabra", "phoneme": "čaranje"}
    write_config("user.json", {"version": "1.0", "entries": [entry]})
    changed = rig.audio(run(synth, ["Riječ abrakadabra."]))
    check("a dictionary written while Linda runs is used", changed == spoken(synth, "Riječ čaranje.") != plain)
    write_config("user_sr.json", {"version": "1.0", "entries": [{"grapheme": "abrakadabra", "phoneme": "srpski"}]})
    run(synth, ["Tekst."])
    synth.language = "sr"
    check("... and one of a language", rig.audio(run(synth, ["Riječ abrakadabra."])) == spoken(synth, "Riječ srpski."))
    synth.language = "hr"
    (CONFIG / "user_sr.json").unlink()
    write_config("settings.json", {"version": "2.0", "dictionaries": {"user_enabled": False}})
    check("the user's dictionaries are switched off in settings.json", rig.audio(run(synth, ["Riječ abrakadabra."])) == plain)
    before = (CONFIG / "settings.json").read_bytes()
    silent = rig.audio(run(synth, ["Bravo 👍"]))
    write_config("settings.json", {"speech": {"emoji": True}})
    named = rig.audio(run(synth, ["Bravo 👍"]))
    check("the settings.json of the guide's example turns the emoji on", len(named) > len(silent) + 10000, (len(named), len(silent)))

    write_config("settings.json", '{"version": "2.0", "pauses": {"spelling": 470,},}')
    run(synth, ["Tekst."])
    check("commas too many cost nothing", synth._engine.get("spelling_pause") == 470)
    check("... and the dictionaries are on again", rig.audio(run(synth, ["Riječ abrakadabra."])) == changed)
    del LOG[:]
    write_config("settings.json", "{ no JSON")
    run(synth, ["Tekst."])
    check("a file that is no JSON gives the defaults, and the log names it",
          synth._engine.get("spelling_pause") == 200 and any("settings.json" in message for _, message in LOG), LOG)
    write_config("user.json", '{"entries": [{"grapheme": "abrakadabra", "phoneme": "čaranje"} {"grapheme": "x", "phoneme": "y"}]}')
    del LOG[:]
    check("a dictionary with a slip keeps what can be read",
          rig.audio(run(synth, ["Riječ abrakadabra."])) == changed and any("user.json" in message for _, message in LOG), LOG)
    # Nix gives every file the time of 1970: a changed one is another file
    for name, phoneme in (("first", "prva"), ("second", "druga")):
        (rig.SCRATCH / name).write_text(json.dumps({"entries": [{"grapheme": "abrakadabra", "phoneme": phoneme}]}))
        os.utime(rig.SCRATCH / name, (1, 1))
        (CONFIG / "user.json").unlink()
        (CONFIG / "user.json").symlink_to(rig.SCRATCH / name)
        check(f"a changed file with the same time is read ({name})",
              rig.audio(run(synth, ["Riječ abrakadabra."])) == spoken(synth, f"Riječ {phoneme}."))
    # One link made before the file and one after: a folder is listed in either order
    (CONFIG / "user.json").unlink()
    (CONFIG / "a.json").symlink_to(rig.SCRATCH / "nothing")
    write_config("user.json", {"entries": [entry]})
    (CONFIG / "z.json").symlink_to(rig.SCRATCH / "nothing")
    check("a link to nothing hides no other file", "user.json" in synth._configFileTimes()
          and rig.audio(run(synth, ["Riječ abrakadabra."])) == changed)
    (CONFIG / "a.json").unlink()
    (CONFIG / "z.json").unlink()
    write_config("accents.json", {"entries": [{"word": "abrak'adabra"}]})
    (CONFIG / "user.json").unlink()
    check("the user's accents are used", rig.audio(run(synth, ["Riječ abrakadabra."])) not in (plain, changed))
    check("the driver writes none of it", before and sorted(path.name for path in CONFIG.iterdir()) == ["accents.json", "settings.json"])
    rig.clear_config()
    check("without the files all is as it was", rig.audio(run(synth, ["Riječ abrakadabra."])) == plain)
    del LOG[:]
    synth.terminate()


def test_voices_and_languages():
    ring = S.globalVars.settingsRing = S.SettingsRing()
    synth = new_synth(driver, voice="josip")
    names = lambda: [voice.displayName for voice in synth.availableVoices.values()]
    check("17 voices in Croatian", len(names()) == 17 and "Krešimir" in names())
    panel = rig.VoiceSettingsPanel(synth)
    gone = rig.VoiceSettingsPanel(synth)
    gone.destroyed = True
    S.WINDOWS[:] = [S.Window(S.Window(panel)), gone]
    del S.CHANGED_VOICES[:]
    synth.language = "sl"
    S.run_gui()
    check("Josip does not speak Slovenian: Zvonko does, by his Slovenian name",
          synth.voice == "zvonko" and S.CHANGED_VOICES[-1] == ("zvonko", "Boštjan"))
    check("an open settings panel and the ring have the Slovenian voices",
          panel.voiceList.items == names() == ring.voices[-1] and panel.voiceList.GetStringSelection() == "Boštjan"
          and len(names()) == 13)
    S.run_gui()
    updates = panel.updates
    synth.language = "sl"
    synth._refreshVoicePanels()
    check("a panel that has them is left alone", panel.updates == updates)
    del S.LOADED_VOICE_DICTS[:]
    synth.language = "sr"
    S.run_gui()
    check("a voice with another name now gets the dictionary of that name", S.LOADED_VOICE_DICTS[-1] == "Milorad")

    synth.voice = "klapa"
    check("a voice of an earlier version is the one that replaced it", synth.voice == "dalmacija_klapa")
    del LOG[:]
    synth.voice = "nema"
    check("no voice of Laprdus is Zvonko", synth.voice == "zvonko")
    synth.language = "de"
    check("a language Laprdus does not speak is not taken", synth.language == "sr")
    check("the log says both", ["nema" in LOG[0][1], "de" in LOG[1][1], len(LOG)] == [True, True, 2], LOG)
    synth.language = "hr"

    # Saved by hand, or in a profile with the language alone
    section = S.config.conf["speech"]["laprdus"]
    section.update(voice="josip", language="sl")
    synth.loadSettings()
    check("a voice saved with a language it does not speak is Zvonko, saved so",
          (synth.voice, synth.language, section["voice"]) == ("zvonko", "sl", "zvonko"))
    del LOG[:]
    section.update(voice="stojan", language="hr")
    synth.loadSettings()
    # Zvonko, and a configuration profile that has only another language
    section.update(voice="zvonko")
    synth.loadSettings()
    section.update(language="sl")
    synth.loadSettings()
    check("the ring has the voices of a language that a profile brought", ring.voices[-1] == names() and "Boštjan" in names(),
          ring.voices[-1])
    section.update(voice="stojan", language="hr")
    synth.loadSettings()
    check("the dictionary of a loaded voice is that of its name in the language",
          (synth.voice, S.LOADED_VOICE_DICTS[-1]) == ("stojan", "Krešimir"))

    # English is three languages with the same names, and its letters have no sounds
    synth.language = "hr"
    synth.letterSounds = False
    shown = lambda: "letterSounds" in [setting.id for setting in synth.supportedSettings]
    check("the switch for the sounds of letters is there in Croatian", shown() and synth.isSupported("letterSounds"))
    synth.language = "en_us"
    S.run_gui()
    check("... and not in English, in an open panel either", not shown() and "letterSounds" not in panel.shown)
    synth.language = "en_gb"
    S.run_gui()
    check("an open panel shows the other English", panel.languageList.GetSelection() == list(synth.availableLanguages).index("en_gb"))
    synth.saveSettings()
    check("a hidden setting is saved too", section["letterSounds"] is False and "letterSounds" in synth.getConfigSpec())
    synth.letterSounds = True
    synth.loadSettings()
    check("... and loaded", synth.letterSounds is False)
    synth.letterSounds = True

    spoken = lambda tag: synth.languageSpoken(tag)
    check("English alone is the one chosen", (spoken("en"), spoken("en_AU"), spoken("en_IE")) == ("en_gb", "en_au", "en_gb"))
    synth.language = "hr"
    S.run_gui()
    for name in ("LC_ALL", "LC_MESSAGES", "LANG"):
        os.environ.pop(name, None)
    for system, expected in (("en_AU.UTF-8", "en_au"), ("en_GB@euro", "en_gb"), ("hr_HR.UTF-8", "en_us"), ("C.UTF-8", "en_us")):
        os.environ["LANG"] = system
        check(f"... or that of the system's region ({system})", spoken("en") == expected, spoken("en"))
    os.environ["LC_ALL"] = "en_AU"
    check("LC_ALL comes before LANG", spoken("en") == "en_au")
    del os.environ["LC_ALL"]
    check("tags of every form", [spoken(tag) for tag in ("sr_Latn_RS", "slv", "pol", "es-MX", "HR", "de_DE", None, "")]
          == ["sr", "sl", "pl", "es", "hr", "hr", "hr", "hr"])
    process = lambda text: S.speech.speech.processText("en_GB", text, 0)
    check("an English date keeps its slashes from Linda", process("Born 03/04/2027.") == "Born 03-04-2027.", process("Born 03/04/2027."))

    synth.voice = "josip"
    events = run(synth, [LangChangeCommand("sl"), "Dober dan."])
    check("a stretch in a language the voice does not speak is spoken", rig.audio(events) and synth.voice == "josip")
    check("... by Zvonko", synth._engine.speakingVoice() == "zvonko")
    run(synth, ["Dobar dan."])
    check("... and the voice is back after it", synth._engine.speakingVoice() == "josip")

    S.run_gui()
    S.wx.GetApp = lambda: None
    synth.language = "sr"
    check("before Linda has a window nothing waits for one", not S.GUI_CALLS and synth.language == "sr")
    S.wx.GetApp = lambda: S.wx
    S.WINDOWS[:] = []
    S.globalVars.settingsRing = None
    synth.terminate()


def test_the_volume_boost_was_a_switch():
    """Until 2026-12-31 the volume boost was a switch, saved as volumeBoost: every
    profile that has it gets the slider's position that sounds the same."""
    sys.path.insert(0, str(rig.ROOT / "tests" / "nvda"))
    import nvda_config as C

    saved, spec = S.config.conf, {"speech": {"laprdus": {"volumeBoostLevel": C.Spec(50)}}}
    base = {"audio": {"outputDevice": "default"}, "speech": {"laprdus": {"voice": "zvonko", "volumeBoost": "True"}}}
    disk = {"tiho": {"speech": {"laprdus": {"volumeBoost": "False"}}}, "prazan": {},
            "brzo": {"speech": {"laprdus": {"rate": "80"}}}}
    conf = C.ConfigManager(base=base, disk=disk, spec=spec)
    conf.disk["pokvaren"] = 1  # no profile
    try:
        S.config.conf = conf
        synth = driver.SynthDriver()
        synth.initSettings()
        own = lambda name: dict(conf._getProfile(name)["speech"]["laprdus"])
        section = conf.profiles[0]["speech"]["laprdus"]
        check("a volume boost that was on is 75", (section.get("volumeBoostLevel"), synth.volumeBoostLevel) == (75, 75), section)
        check("... and the switch is gone", "volumeBoost" not in section)
        check("a profile where it was off has 50", own("tiho") == {"volumeBoostLevel": 50}, own("tiho"))
        check("... and is saved", "tiho" in conf._dirtyProfiles)
        check("a profile without it has nothing new", own("brzo") == {"rate": "80"}, own("brzo"))
        synth.volumeBoostLevel = 130
        check("the slider ends at 100", synth.volumeBoostLevel == 100)
        synth.volumeBoostLevel = 60
        synth.terminate()
        synth = driver.SynthDriver()
        synth.initSettings()
        check("the slider's own value stays", synth.volumeBoostLevel == 60, synth.volumeBoostLevel)
        synth.terminate()
    finally:
        S.config.conf = saved


def test_the_text_before_linda():
    """The hooks: Linda's tables must not take the signs of numbers and dates,
    nor its built-in dictionary the words, while Laprdus speaks."""
    synth = new_synth(driver)
    process = lambda text, locale="hr", level=0: S.speech.speech.processText(locale, text, level, normalize=True)
    date = "Rojen je 18.11.2026 v Ljubljani."
    check("a date keeps its periods", "18.11.2026" not in process(date, "sl") and "\u2024" in process(date, "sl"), process(date, "sl"))
    check("what Linda shows and copies is the text as it was", not S.extensions.filter_speechSequence.handlers)
    tables, TABLES[0] = TABLES[0], lambda locale, text, level: text.replace("11.2026", "11 Punkt 2026")
    address = "Adresa 192.168.1.1"
    check("a table that keeps the period of 0.0 alone does not get the others", process(address, "de") == address.replace(".", "\u2024"),
          process(address, "de"))
    TABLES[0] = tables
    # Until 2026-12-29 the signs were carried before the user's dictionaries (I-283)
    for pattern, language in (("24/7", "hr"), ("°C", "hr"), ("5.a", "hr"), ("192.168.1.1", "sl"), ("3,14", "sl")):
        rig.USER_DICTIONARY[:] = [(pattern, "riječ")]
        found = process(f"Za 20 {pattern}", language)
        check(f"an entry of the user's dictionaries finds {pattern}", found == "Za 20 riječ", found)
    rig.USER_DICTIONARY[:] = [("razumijevanje", "riječ")]
    check("... and a word with soft hyphens in it", process("razumi\u00adjevanje") == "riječ")
    rig.USER_DICTIONARY[:] = []
    check("a backquote is left to Linda while the voice tags are off", process("`vs90 Tekst.") == "`vs90 Tekst.")
    synth.voiceTags = True
    check("... and carried past it while they are on", process("`vs90 Tekst.") == TAG + "vs90 Tekst.")
    check("Linda's built-in dictionary splits no word", S.BUILTIN_DICTIONARY.sub("iPhone MP3 A17") == "iPhone MP3 A17")

    S.CURRENT_SYNTH[0] = object()
    check("another synthesizer gets Linda's text", process(date, "sl") == "Rojen je 18 11 2026 v Ljubljani."
          and S.BUILTIN_DICTIONARY.sub("iPhone") == "i Phone")
    S.CURRENT_SYNTH[0] = synth
    rules = S.sys.modules["linda_laprdus._speechFilter"]
    working, rules.filter_text = rules.filter_text, lambda *a: 1 / 0
    del LOG[:]
    check("a fault in the filter costs no text", process(date) == date and "filter failed" in LOG[0][1])
    del LOG[:]
    rules.filter_text = working

    # Linda makes the new driver of a synthesizer after it closed the old one
    synth.terminate()
    nothing_left("the hooks")
    check("closed, the text is Linda's", S.BUILTIN_DICTIONARY.sub("iPhone") == "i Phone")
    synth = new_synth(driver)
    check("started again, there is one hook in each place",
          handlers() == 2 and S.BUILTIN_DICTIONARY.sub("iPhone") == "iPhone")
    synth.terminate()
    nothing_left("the hooks, again")


if __name__ == "__main__":
    test_start_and_close()
    test_a_start_that_fails()
    test_indexes()
    test_silences()
    test_cancel()
    test_settings_while_speaking()
    test_close_while_speaking()
    test_the_users_files()
    test_voices_and_languages()
    test_the_volume_boost_was_a_switch()
    test_the_text_before_linda()
    check("nothing unexpected is in the log", not LOG, LOG)
    rig.finish()

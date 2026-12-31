"""Tests of the NVDA synthesizer driver without NVDA.

The driver (src/platform/windows/nvda/addon/synthDrivers/laprdus) runs against stubbed NVDA
modules (nvda_stubs.py) and the DLL of the built add-on, so these tests need
the add-on's DLLs in place (scons --platform=windows ... sapi5 for both
architectures, or scripts\\build-all.cmd nvda). They feed the driver the
speech sequences NVDA builds (source/speech/speech.py in the NVDA
repository) and compare what it plays with what the engine renders when
asked directly.

    python tests/nvda/test_driver.py

What is covered:
- a spelled letter follows the spelling mode of settings.json (names or
  sounds), also after the file changes while the driver runs;
- NVDA's capital pitch change (PitchCommand(offset=...) before a spelled
  capital letter, PitchCommand() after it) raises that letter's pitch and
  only that letter's, with the Laprdus pitch forced or not; a change NVDA
  replays at the start of a sequence applies to its text;
- RateCommand and VolumeCommand;
- speech.volume_boost of settings.json is taken once, as a position or as
  the switch it was; a boost NVDA saved as a switch becomes the position that
  sounds the same, in every profile;
- the voice quality keys of settings.json (head_size, breathiness,
  roughness, brightness) reach the engine and change the speech, and a
  file without them leaves the voice as it is;
- NVDA's delayed character descriptions: the break after a spelled
  character is played as silence and the description follows;
- the Language setting comes before the Voice setting;
- the voice list follows the Language setting (the voices of a language
  under their names in it, 2026-12-01): an open voice settings panel and
  the settings ring get the new list at once, a language the voice does not
  speak switches it to Zvonko (saved where the settings ring saved the
  language, not saved where the panel may still be cancelled), saved
  settings with such a pair load as Zvonko, and a LangChangeCommand to a
  language the voice does not speak is spoken by Zvonko while the voice
  stays;
- cancel(): an item the speech thread has already taken is dropped wherever
  the thread has got to with it (before its synthesis, in the middle of it,
  after it, before a break), nothing of it is played or reported, and the
  next utterance is spoken whole; a long text is played clause by clause;
- a stop that comes while the player's feed() waits for NVDA's audio ducking;
- a text with half an emoji, which no program should send and some do;
- the player is made on the output device chosen in NVDA;
- the rate boost of version 1.0, saved in NVDA: the update keeps the speed;
- a setting NVDA changes while the speech thread synthesizes waits for the
  item to end;
- Polish: the fifth language of the Language setting, the tags NVDA and
  automatic language switching give it, and a Polish stretch of a Croatian
  sequence spoken as the engine speaks Polish; the 13 voices of Polish under
  their Polish names (Janusz, Franciszek, Piotr), and Josip, who does not
  speak Polish, giving way to Zvonko (Janusz);
- terminate() in the middle of an utterance: the player is stopped until the
  speech thread has ended, and the engine is destroyed only then;
- NVDA's voice dictionaries follow the voices' names: those of the old
  names are copied once at the start, and the dictionary of the name in the
  saved language, or in a newly chosen one, is loaded;
- the user's dictionaries are loaded, and a change of them is read, also
  without a settings.json or with one the driver cannot use;
- a user dictionary that a hand edit left short of JSON keeps the entries
  that can be read, and the engine's report names the file;
- English: its three accents as three languages of the Language setting;
  English with a region is that accent, English alone the English of the
  setting, else the one of Windows's region, else American; the voices
  Michael, John and Chris alone; an English stretch of Croatian text spoken
  as the engine speaks that accent, by Zvonko for a voice that does not
  speak English; the switch of letter sounds not shown in English.
"""
import faulthandler
import importlib.util
import json
import os
import shutil
import struct
import sys
import threading
import time

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(HERE))
APPDATA = os.path.join(HERE, "_appdata")
os.environ["APPDATA"] = APPDATA
os.makedirs(os.path.join(APPDATA, "Laprdus"), exist_ok=True)

sys.path.insert(0, HERE)
import nvda_stubs as S  # noqa: E402  (installs the stub modules)

sys.path.insert(0, os.path.join(ROOT, "src", "platform", "windows", "nvda", "addon", "synthDrivers"))
import laprdus as drv  # noqa: E402
from speech.commands import (  # noqa: E402
    BreakCommand,
    CharacterModeCommand,
    IndexCommand,
    LangChangeCommand,
    PitchCommand,
    RateCommand,
    VolumeCommand,
)

_mtime = [time.time()]
failures = []


def check(name, ok, detail=None):
    print("%s %s%s" % ("ok  " if ok else "FAIL", name, "" if ok or detail is None else ": %r" % (detail,)))
    if not ok:
        failures.append(name)


def write_settings(mode="names", force_pitch=False, force_volume=False, volume=1.0, volume_boost=None,
                   quality=None, numbers="words"):
    """quality: the voice quality keys to write into the speech section
    (head_size, breathiness, roughness, brightness), none by default."""
    path = os.path.join(APPDATA, "Laprdus", "settings.json")
    with open(path, "w", encoding="utf-8") as f:
        json.dump({
            "version": "1.0",
            "voice": {"default": "zvonko"},
            "speech": dict({"speed": 1.0, "pitch": 1.0, "volume": volume, "inflection": True,
                            "inflection_level": 0.5, "acceleration": 1.0, "emoji": False},
                           **({} if volume_boost is None else {"volume_boost": volume_boost}),
                           **(quality or {})),
            "spelling": {"speed": 50, "mode": mode},
            "numbers": {"mode": numbers},
            "force": {"speed": False, "pitch": force_pitch, "volume": force_volume},
        }, f)
    # The driver reloads on a changed mtime: make every write a change
    _mtime[0] += 5
    os.utime(path, (_mtime[0], _mtime[0]))


def new_synth():
    # A fresh NVDA configuration, which NVDA sets up after __init__
    # (initSettings: the defaults, then the settings taken from settings.json
    # once), then the saved values of loadSettings
    S.config.conf["speech"].pop("laprdus", None)
    synth = drv.SynthDriver()
    synth.initSettings()
    synth._set_voice("zvonko")
    synth._set_language("hr")
    synth._set_rate(80)
    synth._set_pitch(50)
    synth._set_volume(100)
    synth._set_inflection(50)
    synth._set_rateBoost(False)
    return synth


def run(synth, seq):
    """Speak a sequence and return the chunks the driver played."""
    del S.FED[:]
    synth.speak(seq)
    for _ in range(1000):
        time.sleep(0.01)
        if not synth.isSpeaking:
            break
    time.sleep(0.05)
    return list(S.FED)


def spelled(synth, text):
    return synth._engine.synthesize_spelled(text, final_pause=False)[0]


def spoken(synth, text):
    return synth._engine.synthesize(text)[0]


def test_spelling_mode():
    write_settings("sounds")
    synth = new_synth()
    e = synth._engine
    e.set_spelling_mode(True)
    sound = spelled(synth, "b")
    e.set_spelling_mode(False)
    name = spelled(synth, "b")
    e.set_spelling_mode(True)
    check("letter sounds differ from letter names", sound != name)

    typed = [CharacterModeCommand(True), "b", CharacterModeCommand(False), IndexCommand(1)]
    out = run(synth, typed)
    check("typed letter is spelled by its sound when settings.json says sounds",
          out and out[-1] == sound)

    # The spelling mode is NVDA's own setting since 2026-12-01, taken from
    # settings.json once: a later change of the file is SAPI5's
    write_settings("names")
    out = run(synth, typed)
    check("after the file changes to names the letter is still sounded", out and out[-1] == sound)
    synth._set_letterSounds(False)
    out = run(synth, typed)
    check("NVDA's setting names the letter", out and out[-1] == name)
    synth._set_letterSounds(True)
    out = run(synth, typed)
    check("... and sounds it again", out and out[-1] == sound)
    synth.terminate()
    # A fresh NVDA takes names from the file
    synth = new_synth()
    out = run(synth, typed)
    check("names in settings.json are taken by a fresh NVDA", out and out[-1] == name and not synth._get_letterSounds())
    synth.terminate()


def test_letter_sounds_only_where_letters_are_sounded():
    """Polish is spelled by the letter names whatever the switch says (the
    maintainer's rule of 2026-12-02): NVDA's voice settings do not show
    "Spell letters by their sounds" while the Language setting is Polish,
    and the switch keeps its value, saved and loaded, for the other
    languages."""
    import nvda_config as C
    write_settings("sounds")
    synth = new_synth()
    e = synth._engine
    typed = [CharacterModeCommand(True), "b", CharacterModeCommand(False), IndexCommand(1)]
    panel = S.VoiceSettingsPanel(synth)
    S.WINDOWS[:] = [S.Window(panel)]
    check("Croatian shows the switch", synth.isSupported("letterSounds") and "letterSounds" in panel.shownSettings())
    sound = run(synth, typed)

    synth._set_language("pl")
    S.run_gui()
    check("Polish does not", not synth.isSupported("letterSounds"))
    check("... and the open panel hides it at once, and only it",
          "letterSounds" not in panel.shownSettings()
          and panel.shownSettings() == [s for s in panel.controls if s != "letterSounds"])
    e.set_spelling_mode(False)
    name = spelled(synth, "b")
    e.set_spelling_mode(True)
    out = run(synth, typed)
    check("a typed Polish letter is named with the switch on", out and out[-1] == name and synth._get_letterSounds())

    synth._set_language("hr")
    S.run_gui()
    check("back in Croatian the panel shows the switch again, on",
          synth.isSupported("letterSounds") and "letterSounds" in panel.shownSettings() and synth._get_letterSounds())
    out = run(synth, typed)
    check("... and the letter is sounded", out and sound and out[-1] == sound[-1])
    S.WINDOWS[:] = []
    synth.terminate()

    saved_conf = S.config.conf
    saved_default = drv._default_language
    try:
        def start(conf, language):
            # NVDA makes the driver in its own language, then loads the
            # saved settings
            S.config.conf = conf
            drv._default_language = lambda: language
            synth = drv.SynthDriver()
            synth.initSettings()
            return synth

        # The switch set in Croatian, then the language set to Polish before
        # OK: the switch is saved too
        conf = C.ConfigManager(spec={"speech": {}})
        synth = start(conf, "hr")
        synth._set_letterSounds(False)
        synth._set_language("pl")
        synth.saveSettings()
        section = conf["speech"]["laprdus"]
        check("the switch is saved while Polish is chosen",
              section["language"] == "pl" and section.isSet("letterSounds") and section["letterSounds"] is False)
        synth.terminate()

        # NVDA in Polish loads the switch it does not show, and knows its type
        synth = start(conf, "pl")
        check("NVDA in Polish registers the switch's spec", "letterSounds" in conf["speech"]["laprdus"].spec)
        check("... and loads it, not shown", not synth._get_letterSounds() and not synth.isSupported("letterSounds"))
        synth._set_language("hr")
        check("... so that Croatian has the saved value",
              not synth._get_letterSounds() and not synth._engine.get_spelling_mode())
        synth.terminate()

        # A fresh NVDA in Polish takes the switch from settings.json once
        write_settings("names")
        conf = C.ConfigManager(spec={"speech": {}})
        synth = start(conf, "pl")
        check("a fresh NVDA in Polish takes names from settings.json",
              not synth._get_letterSounds() and conf["speech"]["laprdus"].isSet("letterSounds"))
        synth.terminate()
    finally:
        S.config.conf = saved_conf
        drv._default_language = saved_default


def test_capital_pitch(force_pitch):
    write_settings("names", force_pitch=force_pitch)
    synth = new_synth()
    e = synth._engine
    e.set_user_pitch(drv._nvda_to_laprdus_pitch(50))
    plain = spelled(synth, "B")
    e.set_user_pitch(drv._nvda_to_laprdus_pitch(80))
    raised = spelled(synth, "B")
    synth._applyPitch()
    label = " (Laprdus pitch forced)" if force_pitch else ""

    # speech.getSpellingSpeech for a capital with capPitchChange 30
    out = run(synth, [PitchCommand(offset=30), CharacterModeCommand(True), "B", PitchCommand(),
                      CharacterModeCommand(False), IndexCommand(1)])
    check("capital letter is spelled at the raised pitch" + label, out and out[-1] == raised)
    out = run(synth, [CharacterModeCommand(True), "B", CharacterModeCommand(False), IndexCommand(2)])
    check("the next letter is back at the slider pitch" + label, out and out[-1] == plain)

    # a change still in force is replayed at the start of the next sequence
    out = run(synth, [PitchCommand(offset=30), "Dobar dan", IndexCommand(3)])
    e.set_user_pitch(drv._nvda_to_laprdus_pitch(80))
    ref = spoken(synth, "Dobar dan")
    synth._applyPitch()
    check("a replayed pitch change applies to the text" + label, out and out[-1] == ref)

    # text, a raised capital and text again, each at its own pitch
    out = run(synth, ["veliko ", PitchCommand(offset=30), CharacterModeCommand(True), "B",
                      PitchCommand(), CharacterModeCommand(False), "slovo", IndexCommand(4)])
    ref_word = spoken(synth, "veliko")
    ref_after = spoken(synth, "slovo")
    check("text around the capital keeps the slider pitch" + label,
          len(out) == 4 and out[0] == ref_word and out[1] == raised and out[3] == ref_after)
    synth.terminate()


def test_rate_and_volume():
    write_settings("names")
    synth = new_synth()
    e = synth._engine
    out = run(synth, [RateCommand(multiplier=1.5), "brzo", RateCommand(), "sporo", IndexCommand(1)])
    e.set_speed(drv._nvda_to_rate_factor(100))     # 80 x 1.5, capped at the top of the slider
    fast = spoken(synth, "brzo")
    e.set_speed(drv._nvda_to_rate_factor(80))
    normal = spoken(synth, "sporo")
    synth._applyRate()
    check("RateCommand speeds up its text and the rest returns to the slider",
          len(out) == 2 and out[0] == fast and out[1] == normal)

    out = run(synth, [VolumeCommand(offset=-50), "tiho", VolumeCommand(), "glasno", IndexCommand(2)])
    e.set_volume(0.5)
    quiet = spoken(synth, "tiho")
    e.set_volume(1.0)
    loud = spoken(synth, "glasno")
    synth._applyVolume()
    check("VolumeCommand lowers its text and the rest returns to the slider",
          len(out) == 2 and out[0] == quiet and out[1] == loud)
    synth.terminate()

    write_settings("names", force_volume=True, volume=0.6)
    synth = new_synth()
    out = run(synth, ["pola", IndexCommand(1)])
    synth._engine.set_volume(0.6)
    ref = spoken(synth, "pola")
    check("a forced Laprdus volume is used as it is", len(out) == 1 and out[0] == ref)
    synth.terminate()


def test_volume_boost():
    # The volume boost is NVDA's own setting since 2026-12-01 (a slider of the
    # voice settings since 2026-12-31, in the ring too), taken from
    # settings.json once; the volume slider still scales it
    write_settings("names")
    synth = new_synth()
    check("a settings.json without volume_boost leaves the level as it is",
          synth._engine.get_volume_boost() == 50 and synth._get_volumeBoostLevel() == 50)
    plain = run(synth, ["glasno", IndexCommand(1)])
    write_settings("names", volume_boost=True)
    synth._checkConfigChanged()
    check("a later speech.volume_boost of the file is SAPI5's", synth._engine.get_volume_boost() == 50)
    synth._set_volumeBoostLevel(75)
    check("NVDA's setting reaches the engine", synth._engine.get_volume_boost() == 75)
    boosted = run(synth, ["glasno", IndexCommand(2)])
    import struct
    def rms(data):
        samples = struct.unpack("<%dh" % (len(data) // 2), data)
        return (sum(s * s for s in samples) / max(1, len(samples))) ** 0.5
    check("the boost makes the speech louder",
          len(plain) == 1 and len(boosted) == 1 and rms(boosted[0]) > rms(plain[0]) * 1.3)
    synth._set_volumeBoostLevel(0)
    quiet = run(synth, ["glasno", IndexCommand(4)])
    check("at 0 it is quieter", len(quiet) == 1 and rms(quiet[0]) < rms(plain[0]) * 0.4)
    synth._set_volumeBoostLevel(75)
    synth._set_volume(50)
    half = run(synth, ["glasno", IndexCommand(3)])
    check("NVDA's volume slider still scales the boosted speech",
          len(half) == 1 and rms(half[0]) < rms(boosted[0]) * 0.6)
    synth.terminate()
    synth = new_synth()
    check("a fresh NVDA takes the boost from settings.json, a switch that is on as 75",
          (synth._get_volumeBoostLevel(), synth._engine.get_volume_boost()) == (75, 75))
    synth.terminate()
    for value, expected in ((False, 50), (62, 62), (62.4, 62), (0, 0), (140, 100), ("true", 75), ("x", 50), ([], 50)):
        write_settings("names", volume_boost=value)
        synth = new_synth()
        check("volume_boost %r of the file is %d" % (value, expected), synth._get_volumeBoostLevel() == expected,
              synth._get_volumeBoostLevel())
        synth.terminate()


def test_voice_quality():
    # Head size, breathiness, roughness and brightness (0-100, 50 = the voice
    # as it is) are NVDA's own settings: sliders of the voice settings and the
    # synth settings ring, restored by NVDA through the _set_ methods. The
    # keys of settings.json are SAPI5's and leave NVDA's values alone.
    write_settings("names", quality={"head_size": 40, "roughness": 90})
    synth = new_synth()
    e = synth._engine

    def quality():
        return (e.get_head_size(), e.get_breathiness(), e.get_roughness(), e.get_brightness())
    ids = [s if isinstance(s, str) else getattr(s, "id", None) for s in synth.supportedSettings]
    after_volume = ids[ids.index("volume") + 1:ids.index("volume") + 9]
    check("the volume boost, the four sliders, bass, midrange and treble are NVDA settings, after the volume",
          after_volume == ["volumeBoostLevel", "headSize", "breathiness", "roughness", "brightness", "bass", "mid",
                           "treble"])
    check("then the reading settings",
          ids[ids.index("treble") + 1:] == ["letterSounds", "numbersAsDigits", "voiceTags", "pauseAfterSentence",
                                            "pauseAfterComma", "pauseAtNewline", "pauseBetweenWords",
                                            "spellingSpeed"])
    check("none of the ids of the settings of builds before 1.0",
          not set(ids) & {"sentencePause", "commaPause", "newlinePause", "digitByDigit", "inflectionEnabled"})
    check("they start at 50, whatever settings.json says",
          quality() == (50, 50, 50, 50)
          and (synth._get_headSize(), synth._get_breathiness(), synth._get_roughness(), synth._get_brightness())
          == (50, 50, 50, 50))
    plain = run(synth, ["Dobar dan", IndexCommand(1)])
    synth._set_headSize(20)
    synth._set_breathiness(80)
    synth._set_roughness(70)
    synth._set_brightness(10)
    check("the sliders reach the engine", quality() == (20, 80, 70, 10))
    changed = run(synth, ["Dobar dan", IndexCommand(2)])
    check("the voice quality changes the rendered speech",
          len(plain) == 1 and len(changed) == 1 and changed[0] != plain[0])
    synth._set_headSize(120)
    synth._set_brightness(-5)
    check("voice quality values outside 0-100 are clamped",
          quality() == (100, 80, 70, 0) and synth._get_headSize() == 100 and synth._get_brightness() == 0)
    write_settings("names", quality={"head_size": 30, "breathiness": 30, "roughness": 30, "brightness": 30})
    synth._checkConfigChanged()
    check("the voice quality keys of settings.json are SAPI5's and leave NVDA's values alone",
          quality() == (100, 80, 70, 0))
    synth._set_voice("stojan")
    check("a voice change keeps the voice quality", quality() == (100, 80, 70, 0))
    # Bass, midrange and treble: NVDA's own sliders, 50 the sound as it is
    tone = lambda: (e.get_bass(), e.get_mid(), e.get_treble())
    check("bass, midrange and treble start at 50", tone() == (50, 50, 50))
    synth._set_bass(80)
    synth._set_mid(130)
    synth._set_treble(-3)
    check("bass, midrange and treble reach the engine, clamped", tone() == (80, 100, 0))
    check("the midrange reads back", synth._get_mid() == 100)
    toned = run(synth, ["Dobar dan", IndexCommand(3)])
    synth._set_bass(50)
    synth._set_treble(50)
    mid = run(synth, ["Dobar dan", IndexCommand(4)])
    synth._set_mid(50)
    flat = run(synth, ["Dobar dan", IndexCommand(5)])
    check("bass, midrange and treble change the rendered speech",
          len(toned) == 1 and len(flat) == 1 and toned != flat)
    check("the midrange alone changes the rendered speech", len(mid) == 1 and mid != flat)
    synth._set_mid(70)
    synth._set_voice("djedo")
    check("a voice change keeps the midrange", tone() == (50, 70, 50))
    synth._set_mid(50)
    synth.terminate()


def test_voice_tags():
    """Voice tags and the pause between words are NVDA's own settings, off and
    0 at first and never taken from settings.json. What a tag sets holds to
    the end of the utterance, over its commands, and not in the next one."""
    write_settings("names", quality={"voice_tags": True})
    synth = new_synth()
    e = synth._engine
    check("the voice tags are off, whatever settings.json says",
          not e.get_voice_tags() and synth._get_voiceTags() is False)
    plain = spoken(synth, "Dobar dan.")
    tag = "\u2035"  # what the global plugin makes of the backquote
    check("a tag is read out while they are off", b"".join(run(synth, [tag + "vs90 Dobar dan."])) != plain
          and len(b"".join(run(synth, [tag + "vs90 Dobar dan."]))) > len(plain))
    synth._set_voiceTags(True)
    check("NVDA's setting reaches the engine", e.get_voice_tags() and synth._get_voiceTags() is True)
    fast = b"".join(run(synth, [tag + "vs90 Dobar dan."]))
    check("a tag sets the rate", 0 < len(fast) < len(plain))
    check("the next utterance is the user's again", b"".join(run(synth, ["Dobar dan."])) == plain)
    out = run(synth, [tag + "vs90 Dobar dan.", IndexCommand(1), "Dobar dan."])
    check("a tag holds for the texts of its utterance", len(out) == 2 and out[0] == fast and out[1] == fast)
    raised = run(synth, [tag + "vs90 Dobar dan.", PitchCommand(offset=20), "Dobar dan.", PitchCommand(), "Dobar dan."])
    check("... over NVDA's own commands", len(raised) == 3 and raised[2] == fast and raised[1] != fast)
    check("a typed carrier is no tag", len(run(synth, [CharacterModeCommand(True), tag, "v"])) > 0)
    # A text of one character is spelled, and the engine begins no utterance
    # for it: the text after it must not go on the utterance before
    for first in ("1", "a", "\u2022"):
        for between in (IndexCommand(1), PitchCommand(offset=20), LangChangeCommand("hr"), BreakCommand(100)):
            run(synth, [tag + "vs90 Dobar dan."])
            out = run(synth, [first, between, PitchCommand(), "Dobar dan."])
            check("no tag of the utterance before after %r and %s" % (first, type(between).__name__), out[-1] == plain)
    run(synth, [tag + "ts2 Dobar dan."])
    check("... nor its spelling", run(synth, ["1", IndexCommand(1), "Dobar dan."])[-1] == plain)
    out = run(synth, [tag + "vs90 Dobar dan.", IndexCommand(1), "a", IndexCommand(2), "Dobar dan."])
    check("a tag of the same utterance holds over a character", out[-1] == fast)
    synth._set_voiceTags(False)
    check("switched off again", not e.get_voice_tags())
    synth.terminate()


def test_a_document_the_user_reads_is_text():
    """NVDA gives its instructions as commands: a text that is a whole SSML
    document is a line of a file the user is reading."""
    write_settings("names")
    synth = new_synth()
    line = "<speak>Dobar <break time='1s'/> dan.</speak>"
    read = b"".join(run(synth, [line]))
    heard = spoken(synth, line)
    check("the tags of the document are read out", len(read) > len(heard))
    synth.terminate()


def test_pause_between_words():
    write_settings("names")
    synth = new_synth()
    e = synth._engine
    check("there is no pause between words at first",
          e.get_word_pause() == 0 and synth._get_pauseBetweenWords() == 0)
    plain = b"".join(run(synth, ["Vidio sam ga u gradu."]))
    synth._set_pauseBetweenWords(300)
    check("NVDA's setting reaches the engine", e.get_word_pause() == 300 and synth._get_pauseBetweenWords() == 300)
    apart = b"".join(run(synth, ["Vidio sam ga u gradu."]))
    # The sounds on both sides ring into the pause, as they do at a comma
    check("the words stand apart: four pauses", len(_silences(apart, 240)) == 4 and not _silences(plain, 240))
    out = run(synth, ["Vidio sam", IndexCommand(1), "ga u gradu."])
    check("... over a command between two words too", len(_silences(b"".join(out), 240)) == 4)
    # NVDA's own pause is the pause between the words around it
    for asked, wait in ((500, 500), (1000, 1000)):
        out = run(synth, ["Vidio sam", BreakCommand(asked), "ga u gradu."])
        longest = max(_silences(b"".join(out), 240))
        check("a pause of %d ms NVDA asks for is not lengthened" % asked, wait <= longest < wait + 60)
    # The add-on's global plugin has these read in milliseconds; a slider with
    # another range would be read as a percentage of it
    wide = [s.id for s in synth.supportedSettings if getattr(s, "maxVal", 100) != 100]
    spec = importlib.util.spec_from_file_location(
        "_pauseSliders", os.path.join(os.path.dirname(os.path.dirname(os.path.dirname(drv.__file__))),
                                      "globalPlugins", "laprdus", "_pauseSliders.py"))
    pauseSliders = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(pauseSliders)
    check("every slider wider than 0 to 100 is read in milliseconds", sorted(wide) == sorted(pauseSliders.SETTINGS))
    # Finer than the other pauses: a few milliseconds between words are heard
    step = next(s for s in synth.supportedSettings if getattr(s, "id", None) == "pauseBetweenWords")
    check("the slider moves by 5 ms, with Page Up and Page Down by 50",
          (step.minStep, step.normalStep, step.largeStep) == (5, 5, 50))
    for value, taken in ((5, 5), (15, 15), (7, 5), (8, 10)):
        synth._set_pauseBetweenWords(value)
        check("%d ms is %d" % (value, taken), e.get_word_pause() == synth._get_pauseBetweenWords() == taken)
    lengths = []
    for value in (0, 5, 10, 15, 20):
        synth._set_pauseBetweenWords(value)
        lengths.append(len(b"".join(run(synth, ["Vidio sam ga u gradu."]))))
    check("every step is heard", lengths == sorted(set(lengths)))
    synth._set_pauseAfterComma(105)
    check("the other pauses keep their steps of 10 ms", synth._get_pauseAfterComma() in (100, 110))
    synth._set_pauseAfterComma(100)
    synth._set_pauseBetweenWords(9999)
    check("a longer pause than the longest is the longest", e.get_word_pause() == 2000)
    synth._set_pauseBetweenWords(0)
    check("at 0 the speech is what it was", b"".join(run(synth, ["Vidio sam ga u gradu."])) == plain)
    synth.terminate()


def test_delayed_description():
    write_settings("sounds")
    synth = new_synth()
    S.synthIndexReached.calls.clear()
    out1 = run(synth, [CharacterModeCommand(True), "b", CharacterModeCommand(False), IndexCommand(1)])
    out2 = run(synth, [BreakCommand(1000), "Biokovo", IndexCommand(2)])
    desc = spoken(synth, "Biokovo")
    check("spelled character is played without its trailing pause",
          len(out1) == 1 and out1[0] == spelled(synth, "b"))
    check("the break is a second of silence and the description follows",
          len(out2) == 2 and len(out2[0]) == 22050 * 2 and out2[1] == desc)
    check("both indexes were reported",
          [c["index"] for c in S.synthIndexReached.calls] == [1, 2])
    synth.terminate()


def _silences(data, min_ms):
    """Lengths in ms of the silences of at least min_ms inside the audio."""
    samples = struct.unpack("<%dh" % (len(data) // 2), data)
    runs, start = [], None
    for k, v in enumerate(samples):
        if abs(v) < 40:
            if start is None:
                start = k
        else:
            if start is not None and start > 0 and (k - start) * 1000 // 22050 >= min_ms:
                runs.append((k - start) * 1000 // 22050)
            start = None
    return runs


def test_items_and_phone_numbers():
    """What NVDA really sends (a listener's report of November 2026): every
    item of a sequence ends with two spaces, an Excel cell is its contents and
    its address as two items, and at the punctuation level "none" the plus
    sign of a telephone number is a space."""
    write_settings("sounds")
    synth = new_synth()
    cell = b"".join(run(synth, ["Marjan  ", "A17  ", IndexCommand(1)]))
    check("a cell's address comes after the whole comma pause",
          cell == spoken(synth, "Marjan A17") and len(_silences(cell, 100)) == 1)
    # The driver's log in Excel: [0] Text: 'Marijan  '  [1] Text: 'A 3  '
    excel = b"".join(run(synth, ["Marijan  ", "A 3  ", IndexCommand(3)]))
    check("Excel's address, said as two words, is the same address",
          excel == spoken(synth, "Marijan A3") and len(_silences(excel, 100)) == 1)
    empty = b"".join(run(synth, ["A 5  ", IndexCommand(4)]))
    check("the address of an empty cell is a letter and a number", empty == spoken(synth, "A5"))
    for text in (" 385 91 123 4567  ", " 385911234567  ", "plus 385 91 1234567  "):
        phone = b"".join(run(synth, [text, IndexCommand(2)]))
        check("the groups of %r are set off by comma pauses" % text, len(_silences(phone, 100)) == 3)
    synth.terminate()


def test_carried_periods_and_the_settings_file():
    """The text keeps its dates and the periods between its digits through
    NVDA's symbol processing by the global plugin's filter, not the
    driver's (test_global_plugin.py): the driver registers none. A period
    the filter carried as a one dot leader is read as the period, in both
    number modes. settings.json is read as the engine reads it: with a byte
    order mark and trailing commas."""
    check("the driver registers no filter of NVDA's speech", S.extensions.filter_speechSequence.handlers == [])
    carried = "Rojen je 18\u202411\u20242026 v Ljubljani."
    for mode in ("words", "digits"):
        write_settings("sounds", numbers=mode)
        synth = new_synth()
        synth._set_language("sl")
        out = b"".join(run(synth, [carried, IndexCommand(1)]))
        check("%s: a carried period is the period" % mode, out == spoken(synth, "Rojen je 18.11.2026 v Ljubljani."))
        check("%s: ... not the space NVDA's table made of it" % mode,
              out != spoken(synth, "Rojen je 18 11 2026 v Ljubljani."))
        synth.terminate()

    # The spelling pause of a file with a byte order mark and trailing commas
    write_settings("sounds")
    synth = new_synth()
    path = os.path.join(APPDATA, "Laprdus", "settings.json")
    with open(path, "w", encoding="utf-8-sig") as f:
        f.write('{"version": "2.0", "speech": {"inflection_level": 0.5,}, "pauses": {"spelling": 470,},}')
    _mtime[0] += 5
    os.utime(path, (_mtime[0], _mtime[0]))
    run(synth, ["Dobar dan", IndexCommand(1)])
    check("a settings.json with a byte order mark and trailing commas is read",
          synth._engine.get_spelling_pause() == 470, synth._engine.get_spelling_pause())
    synth.terminate()


def test_cancel():
    """A screen reader's "stop speaking" (the Ctrl key). A tester's report:
    Laprdus finished the old utterance before it spoke the new one. cancel()
    emptied the queue and stopped the player, but an item the speech thread
    had already taken was still being synthesized, the player had nothing to
    stop, and the whole item was played afterwards."""
    write_settings("sounds")
    synth = new_synth()
    text = "Prva rečenica. Druga rečenica. Treća rečenica."
    whole = spoken(synth, text)
    after = spoken(synth, "Novi tekst.")
    indexes = S.synthIndexReached.calls

    def next_is_whole(name):
        out = run(synth, ["Novi tekst.", IndexCommand(9)])
        check("%s: the next utterance is spoken whole" % name,
              b"".join(out) == after and [c["index"] for c in indexes][-1:] == [9])

    # A long text is played clause by clause, the same samples
    del indexes[:]
    out = run(synth, [text, IndexCommand(1)])
    check("a text is played clause by clause", len(out) == 3 and b"".join(out) == whole)
    check("its index is reported once", [c["index"] for c in indexes] == [1])

    # cancel() arrives when the thread has taken the item and is about to
    # synthesize it: the old bug's window
    engine = synth._engine
    real_streaming = engine.synthesize_streaming

    def cancelled_before(text, on_audio, continues=False):
        engine.synthesize_streaming = real_streaming
        synth.cancel()
        return real_streaming(text, on_audio, continues=continues)

    engine.synthesize_streaming = cancelled_before
    del indexes[:]
    out = run(synth, [text, IndexCommand(2)])
    check("cancel before the synthesis: nothing is played or reported", out == [] and not indexes)
    next_is_whole("cancel before the synthesis")

    # ... and while the first clause is being played: the rest is neither
    # rendered nor played
    def cancel_on_feed(_data):
        S.HOOKS["feed"] = None
        synth.cancel()

    S.HOOKS["feed"] = cancel_on_feed
    del indexes[:]
    out = run(synth, [text, IndexCommand(3)])
    check("cancel during playback: only the clause being played was fed",
          len(out) == 1 and whole.startswith(out[0]))
    check("cancel stops the player", len(S.STOPS) > 0)
    next_is_whole("cancel during playback")

    # A spelled character whose synthesis has just finished
    real_spelled = engine.synthesize_spelled

    def cancelled_after(text, final_pause=True):
        engine.synthesize_spelled = real_spelled
        result = real_spelled(text, final_pause=final_pause)
        synth.cancel()
        return result

    engine.synthesize_spelled = cancelled_after
    del indexes[:]
    out = run(synth, [CharacterModeCommand(True), "b", CharacterModeCommand(False), IndexCommand(4)])
    check("cancel after a character's synthesis: nothing is played or reported", out == [] and not indexes)
    out = run(synth, ["Novi tekst.", IndexCommand(9)])
    check("a cancelled character owes no pause to the next utterance", b"".join(out) == after)

    # A break the thread has taken but not yet played
    real_check = synth._checkConfigChanged

    def cancelled_at_start():
        synth._checkConfigChanged = real_check
        synth.cancel()

    synth._checkConfigChanged = cancelled_at_start
    out = run(synth, [BreakCommand(1000), "Biokovo", IndexCommand(5)])
    check("cancel before a break: neither the silence nor the text is played", out == [])
    next_is_whole("cancel before a break")

    # While NVDA turns the sound of other programs down (audio ducking), feed()
    # waits before it begins, and a stop in that time does not reach what it
    # feeds then: the player is stopped again behind it, and no more than the
    # beginning of the clause went in (ISSUES.md I-286)
    player, real_feed = synth._player, synth._player.feed

    def stopped_before(data, *a, **k):
        player.feed = real_feed
        synth.cancel()
        real_feed(data, *a, **k)

    S.config.conf["audio"] = {"audioDuckingMode": 1}
    try:
        for name, sequence, longest in (
            ("a text", [text, IndexCommand(5)], drv.FIRST_PIECE),
            ("a character", [CharacterModeCommand(True), "b", CharacterModeCommand(False), IndexCommand(5)], 1 << 20),
            ("a break", [BreakCommand(1000), "Biokovo", IndexCommand(5)], 1 << 20),
        ):
            player.feed = stopped_before
            del S.STOPS[:]
            out = run(synth, sequence)
            check("cancel just before %s is fed: the player is stopped behind it" % name,
                  len(out) == 1 and len(out[0]) <= longest and S.STOPS == [0, 1], ([len(o) for o in out], S.STOPS))
        next_is_whole("cancel just before a feed")
        out = run(synth, [text, IndexCommand(5)])
        check("a text that is not stopped is whole", b"".join(out) == whole and len(out) == 4, len(out))
    finally:
        del S.config.conf["audio"]

    # A setting NVDA changes while the thread is inside the engine waits
    # for the item to end: the item keeps its voice, the next one has the
    # new one
    def change_voice(_data):
        S.HOOKS["feed"] = None
        changer = threading.Thread(target=synth._set_voice, args=("stojan",))
        changer.start()
        changer.join()

    S.HOOKS["feed"] = change_voice
    out = run(synth, [text, IndexCommand(6)])
    check("a voice change during a synthesis leaves the item whole", b"".join(out) == whole)
    check("the voice is changed when the item is done", engine.get_current_voice() == "stojan")
    out = run(synth, ["Novi tekst.", IndexCommand(7)])
    check("the next utterance has the new voice", b"".join(out) == spoken(synth, "Novi tekst.") != after)
    synth.terminate()


def test_polish():
    check("Polish is the fifth language", list(drv.LANGUAGES)[:6] == ["hr", "sr", "bs", "sl", "pl", "es"])
    for tag in ("pl", "pl_PL", "pl-PL", "PL", "pol"):
        check("the tag %s is Polish" % tag, drv._language_from_tag(tag) == "pl")
    write_settings("sounds")
    text = "Dzień dobry, mam 21 lat."
    polish = new_synth()
    polish._set_language("pl")
    check("the Language setting holds Polish", polish._get_language() == "pl")
    expected = spoken(polish, text)
    check("Polish: the driver speaks what the engine speaks",
          b"".join(run(polish, [text, IndexCommand(1)])) == expected)
    # Voices by language (2026-12-01): the 13 voices that speak Polish, under
    # their Polish names
    polish_names = names(polish)
    check("Polish lists 13 voices, Zvonko as Janusz, Stojan as Franciszek, Mirsad as Piotr",
          len(polish_names) == 13 and all(name in polish_names for name in ("Janusz", "Franciszek", "Piotr"))
          and "Zvonko" not in polish_names)
    check("Polish lists no recorded voice", "Josip" not in polish_names and "Đedo" not in polish_names)
    check("the singing voices keep their names in Polish", "Dalmacija Klapa" in polish_names)
    polish.terminate()
    croatian = new_synth()
    in_croatian = spoken(croatian, text)
    out = b"".join(run(croatian, [LangChangeCommand("pl_PL"), text, IndexCommand(1)]))
    check("a Polish stretch of a Croatian sequence is spoken in Polish", out == expected)
    check("... not in Croatian", out != in_croatian)
    croatian.terminate()
    # Josip does not speak Polish: Zvonko speaks a Polish stretch for him, and
    # choosing Polish switches the voice to Zvonko (Janusz)
    josip = new_synth()
    josip._set_voice("josip")
    out = b"".join(run(josip, [LangChangeCommand("pl_PL"), text, IndexCommand(1)]))
    check("a Polish stretch for Josip is spoken by Zvonko", out == expected)
    check("... and Josip stays the voice", josip._get_voice() == "josip")
    josip._set_language("pl")
    S.run_gui()
    check("choosing Polish switches Josip to Zvonko, named Janusz",
          josip._get_voice() == "zvonko" and S.CHANGED_VOICES[-1:] == [("zvonko", "Janusz")])
    josip.terminate()


def test_half_an_emoji_costs_no_text():
    """A program that cuts a name short in the middle of an emoji leaves half
    of it, which UTF-8 cannot hold: until 2026-12-29 nothing of the text was
    spoken (ISSUES.md I-284)."""
    write_settings("sounds")
    synth = new_synth()
    indexes = S.synthIndexReached.calls
    for text, rest in (("Nova poruka od Ane: sretan rođendan \ud83c", "Nova poruka od Ane: sretan rođendan "),
                       ("\udf89 Pozdrav", " Pozdrav"), ("Hvala\ud83c. Vidimo se.", "Hvala. Vidimo se.")):
        del indexes[:]
        out = run(synth, [text, IndexCommand(1)])
        check("%a is spoken without the half" % text, b"".join(out) == spoken(synth, rest) and out)
        check("... and its index is reported once", [c["index"] for c in indexes] == [1])
    del indexes[:]
    out = run(synth, [CharacterModeCommand(True), "\ud83c", CharacterModeCommand(False), IndexCommand(2)])
    check("half an emoji alone is nothing to say, and its index is reported",
          out == [] and [c["index"] for c in indexes] == [2], (out, indexes))
    synth.terminate()


def test_the_output_device_of_nvda():
    """The player is made on the device chosen in NVDA; until 2026-12-29 it was
    the system's own (ISSUES.md I-285)."""
    write_settings()
    speech = S.config.conf["speech"]
    try:
        for name, audio, device, expected in (
            ("NVDA 2025.1 and later", {"outputDevice": "{0.0.0.00000000}.{phones}"}, None, "{0.0.0.00000000}.{phones}"),
            ("NVDA before 2025.1", None, "Slušalice", "Slušalice"),
            ("NVDA 2023.2 to 2024.4, whose audio section has no device", {"audioDuckingMode": 0}, "default", "default"),
        ):
            if audio is not None:
                S.config.conf["audio"] = audio
            if device is not None:
                speech["outputDevice"] = device
            synth = new_synth()
            run(synth, ["Dobar dan", IndexCommand(1)])
            check("%s: the player is on NVDA's device" % name, synth._player.arguments == {"outputDevice": expected},
                  synth._player.arguments)
            synth.terminate()
            S.config.conf.pop("audio", None)
            speech.pop("outputDevice", None)
        synth = new_synth()
        run(synth, ["Dobar dan", IndexCommand(1)])
        check("an NVDA that keeps it elsewhere gets a player all the same", synth._player.arguments == {})
        synth.terminate()
    finally:
        S.config.conf.pop("audio", None)
        speech.pop("outputDevice", None)


def test_terminate_while_speaking():
    """NVDA closes the driver in the middle of an utterance: on exit, when the
    user chooses another synthesizer, and when the configuration is reset.
    The speech thread can then be inside the
    engine's call, waiting in the player's feed() for the audio before to be
    played: the one stop NVDA gives does not reach a feed() that begins just
    after it. The driver waited a second for the thread and destroyed the
    engine whether it had come back or not; the thread went on in freed
    memory."""
    write_settings()
    text = "Prva rečenica. Druga rečenica. Treća rečenica."

    def close_while_feeding(stops_needed, released=None):
        """Close a driver whose player blocks in feed() until it has been
        stopped `stops_needed` times (None: a device that hangs until
        `released`). What terminate() left, and how long it took."""
        synth = new_synth()
        engine, thread = synth._engine, synth._speakThread
        destroyed = []
        real_destroy = engine.destroy

        def destroy():
            destroyed.append(thread.is_alive())
            real_destroy()

        engine.destroy = destroy
        feeding = threading.Event()
        release = released or threading.Event()
        stops = []

        def feed(_data):
            feeding.set()
            release.wait(10)

        def stop():
            if feeding.is_set():
                stops.append(1)
                if stops_needed is not None and len(stops) >= stops_needed:
                    release.set()

        S.HOOKS.update(feed=feed, stop=stop)
        try:
            del S.FED[:]
            synth.speak([text, IndexCommand(1)])
            check("the thread is in feed()", feeding.wait(10))
            # Twice, on GitHub (2026-12-26 and 2026-12-28), a closing waited for
            # the player all the same: in one join(timeout=0.02) of
            # _endSpeechThread(), which did not come back. The pulse tells why:
            # it stands still too when Python's global lock is held, and goes
            # on when the join alone does not keep to its time
            faulthandler.dump_traceback_later(3, file=sys.stderr)
            closed, longest = threading.Event(), [0.0]

            def pulse():
                last = time.monotonic()
                while not closed.is_set():
                    time.sleep(0.02)
                    now = time.monotonic()
                    longest[0] = max(longest[0], now - last)
                    last = now

            pulsing = threading.Thread(target=pulse)
            pulsing.start()
            began = time.monotonic()
            synth.terminate()
            seconds = time.monotonic() - began
            closed.set()
            pulsing.join()
            if seconds > 3:
                print("closing took %.2f s, the pulse stood still for %.2f s" % (seconds, longest[0]))
            return synth, engine, thread, destroyed, seconds
        finally:
            faulthandler.cancel_dump_traceback_later()
            S.HOOKS.update(feed=None, stop=None)

    for name, stops_needed in (
        ("closed while a clause is fed", 1),
        # The stop that comes between the thread's look at _stale() and its
        # feed(): the clause is fed after it
        ("closed just before a clause is fed", 3),
    ):
        synth, engine, thread, destroyed, seconds = close_while_feeding(stops_needed)
        check("%s: the thread has ended" % name, not thread.is_alive())
        check("%s: the engine is destroyed after it" % name, destroyed == [False] and synth._engine is None, destroyed)
        check("%s: at once" % name, seconds < 0.9, seconds)
        check("%s: nothing more is fed" % name, len(S.FED) == 1, len(S.FED))

    # An audio device that hangs: NVDA is not kept waiting (by a player whose
    # stop() returns, NVDA's since 2020.4), and the engine stays as long as
    # the thread is in it
    released = threading.Event()
    synth, engine, thread, destroyed, seconds = close_while_feeding(None, released)
    check("a player that hangs does not keep NVDA waiting", seconds < 3, seconds)
    check("the engine the thread is in is not destroyed",
          thread.is_alive() and not destroyed and bool(engine._handle))
    released.set()
    thread.join(10)
    check("the thread ends when the player lets go of it", not thread.is_alive() and len(S.FED) == 1)
    engine.destroy()
    synth._engine = None

    # A driver nobody is speaking with
    synth = new_synth()
    thread = synth._speakThread
    synth.terminate()
    check("an idle driver closes", not thread.is_alive() and synth._engine is None)


def names(synth):
    return [voice.displayName for voice in synth.availableVoices.values()]


def test_voices_follow_the_language():
    write_settings()
    synth = new_synth()
    croatian = names(synth)
    check("Croatian lists 17 voices, Stojan as Krešimir and Mirsad as Ante",
          len(croatian) == 17 and "Krešimir" in croatian and "Ante" in croatian and "Stojan" not in croatian)
    check("Croatian lists the recorded voices", "Josip" in croatian and "Đedo" in croatian)
    synth._set_language("sl")
    slovenian = names(synth)
    check("Slovenian lists 13 voices, Zvonko as Boštjan, Stojan as Matjaž",
          len(slovenian) == 13 and "Boštjan" in slovenian and "Matjaž" in slovenian and "Zvonko" not in slovenian)
    check("Slovenian lists no recorded voice", "Josip" not in slovenian and "Baba" not in slovenian)
    check("the singing voices keep their names", "Dalmacija Klapa" in slovenian)
    check("Zvonko stays the voice, named Boštjan", synth._get_voice() == "zvonko"
          and synth.availableVoices["zvonko"].displayName == "Boštjan")
    synth._set_language("sr")
    check("Serbian names Zvonko Milorad", synth.availableVoices["zvonko"].displayName == "Milorad")
    # Latin American Spanish (2026-12-03): the three formant voices alone
    synth._set_language("es")
    check("Spanish lists Mateo, Gabriel and Rafael alone", names(synth) == ["Mateo", "Gabriel", "Rafael"])
    check("the voice stays Zvonko, named Mateo", synth._get_voice() == "zvonko")
    check("Spanish comes before the three Englishes", list(synth.availableLanguages)
          == ["hr", "sr", "bs", "sl", "pl", "es", "en_us", "en_gb", "en_au"])
    synth.terminate()


def test_a_language_the_voice_does_not_speak_switches_to_zvonko():
    write_settings()
    conf = S.config.conf["speech"]
    ring = S.globalVars.settingsRing = S.SettingsRing()
    synth = new_synth()
    synth._set_voice("josip")

    # The voice settings panel is open: its voice list gets the Slovenian
    # voices, Zvonko is selected as Boštjan, and nothing is saved, so that
    # Cancel can bring Josip and Croatian back
    conf["laprdus"] = {"voice": "josip", "language": "hr"}
    panel = S.VoiceSettingsPanel(synth)
    gone = S.VoiceSettingsPanel(synth)
    gone.destroyed = True
    S.WINDOWS[:] = [S.Window(S.Window(panel)), gone]
    check("the panel lists Croatian voices", "Josip" in panel.voiceList.items and len(panel.voiceList.items) == 17)
    synth._set_language("sl")
    S.run_gui()
    check("a language the voice does not speak switches to Zvonko", synth._get_voice() == "zvonko")
    check("... through changeVoice, which NVDA's voice dictionary follows",
          S.CHANGED_VOICES[-1:] == [("zvonko", "Boštjan")])
    check("the open panel lists the Slovenian voices at once",
          len(panel.voiceList.items) == 13 and "Josip" not in panel.voiceList.items
          and [voice.displayName for voice in panel._voices] == panel.voiceList.items)
    check("... with Boštjan selected", panel.voiceList.GetStringSelection() == "Boštjan")
    check("the settings ring got the Slovenian voices", ring.voices and "Boštjan" in ring.voices[-1])
    check("nothing is saved while the panel is open", conf["laprdus"] == {"voice": "josip", "language": "hr"})
    synth.loadSettings()  # Cancel
    check("Cancel brings back Josip and Croatian", (synth._get_voice(), synth._get_language()) == ("josip", "hr"))

    # The same voice in another language: the names change
    synth._set_voice("stojan")
    synth._set_language("sr")
    S.run_gui()
    check("Stojan stays in Serbian", synth._get_voice() == "stojan")
    check("the ring and the panel name him Stojan",
          "Stojan" in ring.voices[-1] and panel.voiceList.GetStringSelection() == "Stojan")
    synth._set_language("hr")
    S.run_gui()
    check("... and Krešimir in Croatian", "Krešimir" in ring.voices[-1] and panel.voiceList.GetStringSelection() == "Krešimir")

    # The settings ring saves the language it changes, not the voice: the
    # voice in use is saved after it
    synth._set_voice("baba")
    conf["laprdus"] = {"voice": "baba", "language": "hr"}
    synth._set_language("sl")
    conf["laprdus"]["language"] = "sl"
    S.run_gui()
    check("through the ring, the voice is saved as Zvonko", conf["laprdus"] == {"voice": "zvonko", "language": "sl"})
    S.WINDOWS[:] = []
    S.globalVars.settingsRing = None
    synth.terminate()


def test_saved_settings_load_cleanly():
    write_settings()
    conf = S.config.conf["speech"]
    synth = new_synth()
    # Josip saved with Slovenian (an earlier version's setting): Zvonko
    conf["laprdus"] = {"voice": "josip", "language": "sl"}
    synth.loadSettings()
    check("Josip saved with Slovenian loads as Zvonko",
          (synth._get_voice(), synth._get_language()) == ("zvonko", "sl"))
    check("... and the configuration is put right", conf["laprdus"]["voice"] == "zvonko")
    # NVDA sets the voice before the language: Josip saved with Croatian
    # stays Josip while the language is still another one
    synth._set_language("sl")
    conf["laprdus"] = {"voice": "josip", "language": "hr"}
    synth.loadSettings()
    check("Josip saved with Croatian loads as Josip, whatever the language before",
          (synth._get_voice(), synth._get_language()) == ("josip", "hr"))
    check("... and NVDA found him among the voices", S.CHANGED_VOICES[-1] == ("josip", "Josip"))
    # An id of an earlier version
    conf["laprdus"] = {"voice": "djed", "language": "bs"}
    synth.loadSettings()
    check("an old id loads the renamed voice", synth._get_voice() == "djedo")
    # Vlado was removed on 2026-12-01: a saved Vlado is Josip
    conf["laprdus"] = {"voice": "vlado", "language": "sr"}
    synth.loadSettings()
    check("a saved Vlado loads as Josip", (synth._get_voice(), synth._get_language()) == ("josip", "sr"))
    synth.terminate()


def test_a_stretch_the_voice_does_not_speak_is_spoken_by_zvonko():
    write_settings()
    synth = new_synth()
    synth._set_voice("josip")
    zvonko = new_synth()
    zvonko._engine.set_language("sl")
    expected = spoken(zvonko, "Dober dan.")
    out = run(synth, [LangChangeCommand("sl"), "Dober dan.", IndexCommand(1)])
    check("a Slovenian stretch is spoken by Zvonko", b"".join(out) == expected)
    check("... and Josip stays the voice", synth._get_voice() == "josip" and synth._engine.get_current_voice() == "josip")
    out = run(synth, ["Dobar dan.", IndexCommand(2)])
    synth._engine.set_language("hr")
    check("Josip speaks the next Croatian text", b"".join(out) == spoken(synth, "Dobar dan.") != expected)
    # Spanish (2026-12-03), whatever the region of the tag
    zvonko._engine.set_language("es")
    expected = spoken(zvonko, "Buenos días.")
    for tag in ("es", "es_MX", "es_ES", "es-419", "spa"):
        out = run(synth, [LangChangeCommand(tag), "Buenos días.", IndexCommand(3)])
        check("a stretch in %s is spoken in Spanish" % tag, len(expected) > 20000 and b"".join(out) == expected)
    synth._engine.set_language("hr")
    zvonko.terminate()
    synth.terminate()


def _write_user_file(name, entries):
    path = os.path.join(APPDATA, "Laprdus", name)
    with open(path, "w", encoding="utf-8") as f:
        json.dump({"version": "1.0", "entries": entries}, f)
    _mtime[0] += 5
    os.utime(path, (_mtime[0], _mtime[0]))
    return path


def test_user_dictionaries_by_language():
    """The user's dictionaries of single languages (user_sl.json, since
    2026-12-01) are loaded by the engine with those for every language, the
    language's own first and the user's before the bundled ones; a language
    file that comes or goes is seen before the next utterance."""
    write_settings()
    paths = [_write_user_file("user.json", [{"grapheme": "Biokovo", "phoneme": "Bijokovo"}]),
             _write_user_file("user_sl.json", [{"grapheme": "Biokovo", "phoneme": "Bjokovo"}])]
    synth = new_synth()
    try:
        out = b"".join(run(synth, ["Biokovo", IndexCommand(1)]))
        check("the user's entry for every language in Croatian", out == spoken(synth, "Bijokovo"))
        synth._set_language("sl")
        out = b"".join(run(synth, ["Biokovo", IndexCommand(2)]))
        check("the Slovenian file's entry in Slovenian", out == spoken(synth, "Bjokovo"))
        paths.append(_write_user_file("user_hr.json", [{"grapheme": "Biokovo", "phoneme": "Biokova"}]))
        synth._set_language("hr")
        out = b"".join(run(synth, ["Biokovo", IndexCommand(3)]))
        check("a new language file is read before the next utterance", out == spoken(synth, "Biokova"))
        os.remove(paths.pop())
        out = b"".join(run(synth, ["Biokovo", IndexCommand(4)]))
        check("... and one removed is gone", out == spoken(synth, "Bijokovo"))
    finally:
        for path in paths:
            os.remove(path)
        synth.terminate()


def test_user_dictionaries_without_a_readable_settings_file():
    """Without a settings.json, with one that is not JSON, with a section
    that is not an object and with a value of the wrong kind, the defaults
    apply and the user's dictionaries are loaded, as the SAPI5 voices load
    them. Until 2026-12-15 the driver loaded none then, and read no later
    change of them either."""
    settings = os.path.join(APPDATA, "Laprdus", "settings.json")

    def settings_file(content):
        if content is None:
            if os.path.exists(settings):
                os.remove(settings)
            return
        with open(settings, "w", encoding="utf-8") as f:
            f.write(content)
        _mtime[0] += 5
        os.utime(settings, (_mtime[0], _mtime[0]))

    first = [{"grapheme": "Biokovo", "phoneme": "Bijokovo"}]
    path = _write_user_file("user.json", first)
    try:
        for name, content in (
                ("no settings.json", None),
                ("a settings.json that is not JSON", '{"speech": {"speed": 1.0'),
                ("a section that is not an object", '{"speech": 5, "dictionaries": []}'),
                ("a value of the wrong kind", '{"speech": {"speed": "fast", "inflection_level": 0.5}}')):
            settings_file(content)
            _write_user_file("user.json", first)
            synth = new_synth()
            try:
                out = b"".join(run(synth, ["Biokovo", IndexCommand(1)]))
                check("%s: the user's dictionary is loaded" % name, out == spoken(synth, "Bijokovo"))
                _write_user_file("user.json", [{"grapheme": "Biokovo", "phoneme": "Biokova"}])
                out = b"".join(run(synth, ["Biokovo", IndexCommand(2)]))
                check("%s: ... and a change of it is read before the next utterance" % name,
                      out == spoken(synth, "Biokova"))
            finally:
                synth.terminate()

        # The user's switch still turns them off, beside a section that
        # cannot be used
        settings_file('{"speech": 5, "dictionaries": {"user_enabled": false}}')
        _write_user_file("user.json", first)
        synth = new_synth()
        try:
            out = b"".join(run(synth, ["Biokovo", IndexCommand(1)]))
            plain = spoken(synth, "Biokovo")
            check("the user's switch still turns the dictionaries off", out == plain != spoken(synth, "Bijokovo"))
        finally:
            synth.terminate()
    finally:
        os.remove(path)
        write_settings()


def test_a_value_of_the_wrong_kind_costs_only_itself():
    """A rate, pitch or volume of settings.json that is no number reads as
    its default, and the settings after it are read: the emoji switch and
    the spelling pause. Until 2026-12-15 the reading ended at such a value,
    and what came after it kept the values of the reading before (I-66);
    the SAPI5 voices read the same file with the defaults and the rest."""
    settings = os.path.join(APPDATA, "Laprdus", "settings.json")

    def settings_file(speech, spelling_pause):
        with open(settings, "w", encoding="utf-8") as f:
            f.write('{"version": "2.0", "speech": {%s, "inflection_level": 0.5}, '
                    '"force": {"speed": true, "pitch": true, "volume": true}, '
                    '"pauses": {"spelling": %s}}' % (speech, spelling_pause))
        _mtime[0] += 5
        os.utime(settings, (_mtime[0], _mtime[0]))

    def read(synth):
        """The settings the driver has after its next look at the file."""
        run(synth, ["Dobar dan", IndexCommand(1)])
        engine = synth._engine
        with_emoji = spoken(synth, "Dobar \U0001F600 dan")
        engine.set_emoji_enabled(False)
        without = spoken(synth, "Dobar \U0001F600 dan")
        emoji = with_emoji != without
        engine.set_emoji_enabled(emoji)
        return (synth._laprdusSpeed, synth._laprdusPitch, synth._laprdusVolume, emoji, engine.get_spelling_pause())

    settings_file('"speed": 2.0, "pitch": 1.5, "volume": 0.5, "emoji": false', 300)
    synth = new_synth()
    try:
        check("a forced rate, pitch and volume are read", read(synth) == (2.0, 1.5, 0.5, False, 300), read(synth))
        settings_file('"speed": "fast", "pitch": [], "volume": null, "emoji": true', 470)
        check("values that are no numbers read as 1.0, and the emoji switch and the spelling pause after them are read",
              read(synth) == (1.0, 1.0, 1.0, True, 470), read(synth))
        check("... with the force switches as written", (synth._forceSpeed, synth._forcePitch, synth._forceVolume)
              == (True, True, True))
        settings_file('"speed": "1.5", "pitch": NaN, "volume": 1e999, "emoji": false', '"long"')
        check("a number written as text is taken; one that is not finite, and a pause that is no number, are defaults",
              read(synth) == (1.5, 1.0, 1.0, False, 200), read(synth))
        settings_file('"speed": 0.5, "emoji": true', '1e999')
        check("a pause beyond every number is the default too, and costs nothing before it",
              read(synth) == (0.5, 1.0, 1.0, True, 200), read(synth))
    finally:
        synth.terminate()
        write_settings()


def test_the_speed_of_a_file_without_the_inflection_level():
    """The speed and pitch of a settings.json of version 1.0 do not count
    unless forced; those of a later file that only leaves the inflection level
    out, as one written by hand does, do (I-234), as in the engine."""
    settings = os.path.join(APPDATA, "Laprdus", "settings.json")

    def settings_file(text):
        with open(settings, "w", encoding="utf-8") as f:
            f.write(text)
        _mtime[0] += 5
        os.utime(settings, (_mtime[0], _mtime[0]))

    synth = None
    try:
        for what, text, expected in (
                ("version 1.0", '{"version": "1.0", "speech": {"speed": 1.6, "pitch": 1.3, "inflection": true}}',
                 (1.0, 1.0)),
                ("version 1.0 by its switch", '{"speech": {"speed": 1.6, "pitch": 1.3, "inflection": true}}',
                 (1.0, 1.0)),
                ("version 1.0, forced", '{"version": "1.0", "speech": {"speed": 1.6, "pitch": 1.3}, '
                 '"force": {"speed": true, "pitch": true}}', (1.6, 1.3)),
                ("version 2.0", '{"version": "2.0", "speech": {"speed": 1.6, "pitch": 1.3}}', (1.6, 1.3)),
                ("no version", '{"speech": {"speed": 1.6, "pitch": 1.3}}', (1.6, 1.3))):
            settings_file(text)
            if synth is None:
                synth = new_synth()
            run(synth, ["Dobar dan", IndexCommand(1)])
            read = (synth._laprdusSpeed, synth._laprdusPitch)
            check("the speed and pitch of a file without the inflection level: " + what, read == expected, read)
    finally:
        if synth is not None:
            synth.terminate()
        write_settings()


def test_a_switch_of_the_wrong_kind_is_not_on():
    """A switch of settings.json that is no true or false is not on for
    being there: text that says which is taken ("false" is off), a number is
    on unless it is zero, and anything else (other text, a list, an object,
    null) is the switch's default, as in the engine: the force switches and
    the emoji off, the user's dictionaries on. Until 2026-12-15 every text
    that is not empty was on, so "force": {"speed": "false"} forced the
    rate, and "user_enabled": null turned the user's dictionaries off
    (I-73)."""
    settings = os.path.join(APPDATA, "Laprdus", "settings.json")

    def settings_file(force, emoji, user_enabled):
        """The three force switches as `force`, a JSON value; no key at all
        for a value of None."""
        def key(name, value, more=""):
            return "" if value is None else '"%s": %s%s' % (name, value, more)
        forced = "" if force is None else '"speed": %s, "pitch": %s, "volume": %s' % (force, force, force)
        with open(settings, "w", encoding="utf-8") as f:
            f.write('{"version": "2.0", "speech": {%s"speed": 2.0, "inflection_level": 0.5}, '
                    '"force": {%s}, "dictionaries": {%s}}'
                    % (key("emoji", emoji, ", "), forced, key("user_enabled", user_enabled)))
        _mtime[0] += 5
        os.utime(settings, (_mtime[0], _mtime[0]))

    def read(synth):
        """The switches the driver has after its next look at the file:
        the three force switches, the emoji, the user's dictionaries."""
        out = b"".join(run(synth, ["Biokovo", IndexCommand(1)]))
        engine = synth._engine
        dictionaries = out == spoken(synth, "Bijokovo")
        with_emoji = spoken(synth, "Dobar \U0001F600 dan")
        engine.set_emoji_enabled(False)
        without = spoken(synth, "Dobar \U0001F600 dan")
        emoji = with_emoji != without
        engine.set_emoji_enabled(emoji)
        return (synth._forceSpeed, synth._forcePitch, synth._forceVolume, emoji, dictionaries)

    on, off, default = (True,) * 5, (False,) * 5, (False, False, False, False, True)
    path = _write_user_file("user.json", [{"grapheme": "Biokovo", "phoneme": "Bijokovo"}])
    settings_file("true", "true", "true")
    synth = new_synth()
    try:
        check("switches that are true are on", read(synth) == on, read(synth))
        settings_file("false", "false", "false")
        check("switches that are false are off", read(synth) == off, read(synth))
        settings_file(None, None, None)
        check("switches that are not there are their defaults: the user's dictionaries on, the others off",
              read(synth) == default, read(synth))
        for value in ('"false"', '"False "', '"no"', '"off"', '"0"', "0", "0.0"):
            settings_file("true", "true", "true")
            read(synth)
            settings_file(value, value, value)
            check("a switch written as %s is off" % value, read(synth) == off, read(synth))
        for value in ('"true"', '" TRUE"', '"yes"', '"on"', '"1"', "1", "2.5"):
            settings_file("false", "false", "false")
            read(synth)
            settings_file(value, value, value)
            check("a switch written as %s is on" % value, read(synth) == on, read(synth))
        for value in ('"fast"', '""', "[]", "[true]", "{}", '{"on": true}', "null", "NaN"):
            # From everything on and from everything off: the default is
            # the switch's own, not what the last reading left
            for before in ("true", "false"):
                settings_file(before, before, before)
                read(synth)
                settings_file(value, value, value)
                check("a switch written as %s is its default (after %s)" % (value, before),
                      read(synth) == default, read(synth))
        check("... and the rate after such switches is read", synth._laprdusSpeed == 2.0, synth._laprdusSpeed)
    finally:
        synth.terminate()
        os.remove(path)
        write_settings()


def test_a_hand_edited_user_dictionary_keeps_its_entries():
    """A user.json with trailing commas applies whole; one that is not JSON
    in another way keeps every entry that can be read, and the engine's
    report, which the driver writes to NVDA's log, names the file. Until
    2026-12-15 one trailing comma left the dictionary without an entry."""
    write_settings()
    path = os.path.join(APPDATA, "Laprdus", "user.json")

    def user_file(content):
        with open(path, "w", encoding="utf-8") as f:
            f.write(content)
        _mtime[0] += 5
        os.utime(path, (_mtime[0], _mtime[0]))

    user_file('{"entries": [{"grapheme": "Biokovo", "phoneme": "Bijokovo",},],}')
    synth = new_synth()
    try:
        out = b"".join(run(synth, ["Biokovo", IndexCommand(1)]))
        check("a user.json with trailing commas applies", out == spoken(synth, "Bijokovo"))
        check("... and is not reported", synth._engine.get_user_dictionary_report() == "",
              synth._engine.get_user_dictionary_report())
        user_file('{"entries": [{"grapheme": "Biokovo", "phoneme": "Biokova"} '
                  '{"grapheme": "Velebit" "phoneme": "Velebitu"}]}')
        out = b"".join(run(synth, ["Biokovo", IndexCommand(2)]))
        check("a user.json that is not JSON keeps the entries that can be read", out == spoken(synth, "Biokova"))
        report = synth._engine.get_user_dictionary_report()
        check("... and the report names the file",
              report.startswith("user.json: ") and report.endswith("1 of 2 entries read"), report)

        class OlderLibrary:
            """A library built before the report: every function but that one."""

            def __init__(self, library):
                self._library = library

            def __getattr__(self, name):
                if name == "laprdus_get_user_dictionary_report":
                    raise AttributeError(name)
                return getattr(self._library, name)

        engine = synth._engine
        library = engine._lib
        engine._lib = OlderLibrary(library)
        try:
            check("a library without the report has nothing to report", engine.get_user_dictionary_report() == "")
            out = b"".join(run(synth, ["Biokovo", IndexCommand(3)]))
            check("... and speaks as before", out == spoken(synth, "Biokova"))
        finally:
            engine._lib = library
    finally:
        os.remove(path)
        synth.terminate()


def test_english():
    """English (2026-12-08) is three languages, its reference accents:
    General American, Standard Southern British and General Australian."""
    check("the three accents of English end the language list",
          list(drv.LANGUAGES)[-3:] == ["en_us", "en_gb", "en_au"])
    for tag, language in (
        ("en_US", "en_us"), ("en-US", "en_us"), ("en_us", "en_us"), ("EN_us", "en_us"),
        ("en_GB", "en_gb"), ("en-gb", "en_gb"), ("en_gb", "en_gb"),
        ("en_AU", "en_au"), ("en-AU", "en_au"), ("en_au", "en_au"),
        # Another region: the reference accent nearest to it (the engine's choice)
        ("en_NZ", "en_au"), ("en_IE", "en_gb"), ("en_CA", "en_us"),
    ):
        check("the tag %s is %s" % (tag, language), drv._language_from_tag(tag) == language)
        check("... whatever English is chosen", drv._language_from_tag(tag, "en_au" if language != "en_au" else "en_gb") == language)

    # English alone: the English of the Language setting, else the accent of
    # Windows's region, else American
    lib = sys.modules[drv.__name__ + "._laprdus"]
    real_region = lib.system_region
    try:
        for region, language in ((None, "en_us"), ("US", "en_us"), ("GB", "en_gb"), ("AU", "en_au"),
                                 ("HR", "en_us"), ("NZ", "en_us")):
            lib.system_region = lambda region=region: region
            for tag in ("en", "EN", "eng", "en_001"):
                check("%s in the region %s is %s" % (tag, region, language), drv._language_from_tag(tag) == language)
                check("... and the chosen English where there is one", drv._language_from_tag(tag, "en_au") == "en_au")

        write_settings("sounds")
        text = "The meeting is on 03/04/2027, at half past nine."
        rendered = {}
        for language in ("en_us", "en_gb", "en_au"):
            synth = new_synth()
            synth._set_language(language)
            S.run_gui()
            check("the Language setting holds %s" % language, synth._get_language() == language)
            check("%s lists Michael, John and Chris alone" % language, names(synth) == ["Michael", "John", "Chris"])
            check("%s: the voice stays Zvonko, named Michael" % language,
                  synth._get_voice() == "zvonko" and synth.availableVoices["zvonko"].displayName == "Michael")
            rendered[language] = spoken(synth, text)
            check("%s: the driver speaks what the engine speaks" % language,
                  len(rendered[language]) > 40000 and b"".join(run(synth, [text, IndexCommand(1)])) == rendered[language])
            other = "en_gb" if language != "en_gb" else "en_au"
            check("%s: what the driver says it speaks a stretch in" % language,
                  synth.languageSpoken(None) == language and synth.languageSpoken("en") == language
                  and synth.languageSpoken("en_" + other[3:].upper()) == other
                  and synth.languageSpoken("hr_HR") == "hr" and synth.languageSpoken("de") == language)
            synth.terminate()
        check("the three accents are three renderings", len(set(rendered.values())) == 3)
        check("the language list names the three", new_languages()[-3:] == ["en_us", "en_gb", "en_au"])

        # An English stretch of Croatian text
        croatian = new_synth()
        in_croatian = spoken(croatian, text)
        for tag, language in (("en_GB", "en_gb"), ("en_US", "en_us"), ("en-AU", "en_au")):
            out = b"".join(run(croatian, [LangChangeCommand(tag), text, IndexCommand(1)]))
            check("a stretch in %s of a Croatian sequence is spoken in that accent" % tag,
                  out == rendered[language] != in_croatian)
        lib.system_region = lambda: "AU"
        out = b"".join(run(croatian, [LangChangeCommand("en"), text, IndexCommand(2)]))
        check("English alone under a Croatian setting is the accent of Windows's region", out == rendered["en_au"])
        lib.system_region = lambda: None
        out = b"".join(run(croatian, [LangChangeCommand("en"), text, IndexCommand(3)]))
        check("... and American where Windows names none of the three", out == rendered["en_us"])
        check("the driver says so to the speech filter",
              croatian.languageSpoken("en") == "en_us" and croatian.languageSpoken(None) == "hr"
              and croatian.languageSpoken("sl") == "sl")
        out = b"".join(run(croatian, [text, IndexCommand(4)]))
        check("the next sequence is Croatian again", out == in_croatian)
        croatian.terminate()

        # A voice that does not speak English: Zvonko speaks the stretch, and
        # choosing English switches the voice to Zvonko (Michael)
        for voice in ("josip", "dalmacija_klapa"):
            synth = new_synth()
            synth._set_voice(voice)
            out = b"".join(run(synth, [LangChangeCommand("en_GB"), text, IndexCommand(1)]))
            check("an English stretch for %s is spoken by Zvonko" % voice, out == rendered["en_gb"])
            check("... and %s stays the voice" % voice, synth._get_voice() == voice)
            synth._set_language("en_gb")
            S.run_gui()
            check("choosing English switches %s to Zvonko, named Michael" % voice,
                  synth._get_voice() == "zvonko" and S.CHANGED_VOICES[-1:] == [("zvonko", "Michael")])
            synth.terminate()
    finally:
        lib.system_region = real_region

    # English is spelled by the names of its letters whatever the switch says
    # (the maintainer's rule of 2026-12-02 for a language whose spelling is
    # not phonemic): NVDA's voice settings do not show the switch in English
    write_settings("sounds")
    synth = new_synth()
    typed = [CharacterModeCommand(True), "b", CharacterModeCommand(False), IndexCommand(1)]
    panel = S.VoiceSettingsPanel(synth)
    S.WINDOWS[:] = [S.Window(panel)]
    check("Croatian shows the switch of letter sounds",
          synth.isSupported("letterSounds") and "letterSounds" in panel.shownSettings())
    sound = run(synth, typed)
    for language in ("en_us", "en_gb", "en_au"):
        synth._set_language(language)
        S.run_gui()
        check("%s does not" % language, not synth.isSupported("letterSounds"))
        check("... and the open panel hides it, and only it",
              panel.shownSettings() == [s for s in panel.controls if s != "letterSounds"])
        synth._engine.set_spelling_mode(False)
        name = spelled(synth, "b")
        synth._engine.set_spelling_mode(True)
        out = run(synth, typed)
        check("a typed letter is named in %s with the switch on" % language,
              out and out[-1] == name and synth._get_letterSounds())
    synth._set_language("hr")
    S.run_gui()
    check("back in Croatian the panel shows the switch again, on",
          synth.isSupported("letterSounds") and "letterSounds" in panel.shownSettings() and synth._get_letterSounds())
    out = run(synth, typed)
    check("... and the letter is sounded", out and sound and out[-1] == sound[-1])
    S.WINDOWS[:] = []
    synth.terminate()


def new_languages():
    """The Language setting's list of a driver, by NVDA's codes."""
    synth = new_synth()
    try:
        return list(synth.availableLanguages)
    finally:
        synth.terminate()


def test_settings_from_the_file_are_taken_once():
    """The volume boost and the reading settings were read from settings.json
    until 2026-12-01; since then they are NVDA's own, each taken from the
    file the first time NVDA has no saved value of it (the maintainer's
    decision), against a model of NVDA's configuration (nvda_config.py)."""
    import nvda_config as C
    saved_conf = S.config.conf
    try:
        def start(conf):
            S.config.conf = conf
            synth = drv.SynthDriver()
            synth.initSettings()
            return synth

        def read(synth):
            e = synth._engine
            return (e.get_volume_boost(), e.get_spelling_mode(), e.get_number_mode(), e.get_sentence_pause(),
                    e.get_comma_pause(), e.get_newline_pause(), e.get_spelling_speed())

        path = os.path.join(APPDATA, "Laprdus", "settings.json")
        with open(path, "w", encoding="utf-8") as f:
            json.dump({"speech": {"volume_boost": True}, "spelling": {"mode": "names", "speed": 80},
                       "numbers": {"mode": "digits"}, "pauses": {"sentence": 300, "comma": 100, "newline": 0}}, f)
        _mtime[0] += 5
        os.utime(path, (_mtime[0], _mtime[0]))

        # A fresh NVDA: everything from the file; NVDA keeps what is not its default
        conf = C.ConfigManager(spec={"speech": {}})
        synth = start(conf)
        check("a fresh NVDA takes the settings from settings.json", read(synth) == (75, False, 1, 300, 100, 0, 80),
              read(synth))
        section = conf["speech"]["laprdus"]
        check("... and keeps them as its own",
              section.isSet("volumeBoostLevel") and section.isSet("letterSounds") and section.isSet("pauseAfterSentence")
              and section["spellingSpeed"] == 80)
        check("... but not a value equal to its default", not section.isSet("pauseAfterComma"))
        synth.terminate()

        # A later change of the file: NVDA's values stay, the default one too
        with open(path, "w", encoding="utf-8") as f:
            json.dump({"speech": {"volume_boost": False}, "spelling": {"mode": "sounds"}, "pauses": {"comma": 700}}, f)
        _mtime[0] += 5
        os.utime(path, (_mtime[0], _mtime[0]))
        synth = start(conf)
        check("NVDA's settings stay when the file changes", read(synth) == (75, False, 1, 300, 100, 0, 80),
              read(synth))
        synth._checkConfigChanged()
        check("... also when the driver sees the file change", read(synth) == (75, False, 1, 300, 100, 0, 80))
        synth.terminate()

        # An NVDA that had the driver before 2026-12-01: its saved settings are
        # loaded, the new ones taken from the file; a saved value wins
        conf = C.ConfigManager(base={"speech": {"laprdus": {"voice": "zvonko", "letterSounds": "True"}}},
                               spec={"speech": {}})
        with open(path, "w", encoding="utf-8") as f:
            json.dump({"spelling": {"mode": "names"}, "numbers": {"mode": "digits"}}, f)
        synth = start(conf)
        check("an upgrade takes the file's values, a value NVDA saved wins",
              synth._get_letterSounds() and synth._get_numbersAsDigits())
        synth.terminate()

        # A file that is there and cannot be read (I-115): nothing is noted as
        # taken, and the first start that can read it takes the values
        whole = json.dumps({"speech": {"volume_boost": True}, "spelling": {"mode": "names"},
                            "pauses": {"sentence": 300, "comma": 250}, "comment": "\u010d"}, ensure_ascii=False)

        def write(content):
            with open(path, "wb") as f:
                f.write(content)
            _mtime[0] += 5
            os.utime(path, (_mtime[0], _mtime[0]))

        for what, content in (("that is not UTF-8", whole.encode("cp1250")),
                              ("with a slip in its JSON", whole.replace('"spelling":', '"spelling"').encode("utf-8")),
                              ("that is empty", b"")):
            conf = C.ConfigManager(spec={"speech": {}})
            write(content)
            synth = start(conf)
            check("a settings.json %s leaves NVDA's defaults" % what,
                  read(synth) == (50, True, 0, 100, 100, 100, 50), read(synth))
            check("... and nothing is noted as taken", not conf["speech"]["laprdus"].get(drv._SEEDED_KEY),
                  conf["speech"]["laprdus"].get(drv._SEEDED_KEY))
            # What the user sets in the meantime is NVDA's
            synth._set_pauseAfterComma(700)
            synth.saveSettings()
            synth.terminate()
            write(whole.encode("utf-8"))
            synth = start(conf)
            check("... the next start that can read it takes the values, but not over one set in NVDA",
                  read(synth) == (75, False, 0, 300, 700, 100, 50), read(synth))
            synth.terminate()
            write(b"{}")
            synth = start(conf)
            check("... once", read(synth) == (75, False, 0, 300, 700, 100, 50), read(synth))
            synth.terminate()

        # No file at all: there is nothing to take, and a file written later is SAPI5's
        os.remove(path)
        conf = C.ConfigManager(spec={"speech": {}})
        synth = start(conf)
        synth.terminate()
        write(whole.encode("utf-8"))
        synth = start(conf)
        check("without a settings.json there is nothing to take, later neither",
              read(synth) == (50, True, 0, 100, 100, 100, 50), read(synth))
        synth.terminate()

        # A configuration that cannot be read does not stop the driver
        class Broken(dict):
            def __getitem__(self, key):
                if key == "laprdus":
                    raise RuntimeError("a configuration that cannot be read")
                return dict.__getitem__(self, key)
        S.config.conf = {"speech": Broken(saved_conf["speech"])}
        synth = drv.SynthDriver()
        synth._seedSettingsOnce()
        check("a configuration that cannot be read leaves the driver working",
              bool(run(synth, ["Dobar dan", IndexCommand(1)])))
        synth.terminate()
    finally:
        S.config.conf = saved_conf


def test_the_rate_boost_of_version_1_keeps_its_speed():
    """In version 1.0 the rate boost stretched the upper half of NVDA's rate
    slider (50 = 1.0x, 100 = 4.0x); now it makes every position three times
    faster. What 1.0 saved is converted once, in every profile (I-287)."""
    import nvda_config as C
    saved_conf = S.config.conf

    def configuration(base=None, disk=None):
        # NVDA's validator makes numbers and switches of what an ini file has
        spec = {"speech": {"laprdus": {"rate": C.Spec(50), "rateBoost": C.Spec(False)}}}
        return C.ConfigManager(base={"speech": {"laprdus": base}} if base else None, disk=disk, spec=spec)

    def start(conf):
        S.config.conf = conf
        synth = drv.SynthDriver()
        synth.initSettings()
        return synth

    def factor(rate, boost):
        return drv._nvda_to_rate_factor(rate) * (drv.RATE_BOOST if boost else 1.0)

    def speaks_at(synth, expected):
        return abs(factor(synth._get_rate(), synth._get_rateBoost()) - expected) < 0.031

    def factor_in_1(rate):
        return 0.5 + rate / 100.0 if rate <= 50 else 1.0 + (rate - 50) * 0.06

    def own(conf, name=None):
        section = (conf.profiles[0] if name is None else conf._getProfile(name))["speech"]["laprdus"]
        return section.get("rate"), section.get("rateBoost")

    write_settings()
    try:
        off = [rate for rate in range(101) if abs(factor(*drv._rate_of_version_1(rate)) - factor_in_1(rate)) > 0.031]
        check("every position sounds as it did, to a step of the slider", off == [], off)
        check("the boost stays off up to twice the speed", drv._rate_of_version_1(66) == (98, False)
              and drv._rate_of_version_1(67) == (17, True) and drv._rate_of_version_1(100) == (67, True))

        # As 1.0 saved them: text, as an ini file has it, and nothing that is NVDA's default
        for saved, expected in (({"voice": "josip", "rateBoost": "True"}, 1.0),
                                ({"voice": "josip", "rate": "80", "rateBoost": "True"}, 2.8),
                                ({"voice": "josip", "rate": "80"}, 1.6),
                                ({"voice": "josip", "rate": "30", "rateBoost": "True"}, 0.8)):
            conf = configuration(dict(saved))
            synth = start(conf)
            before = synth._get_rate(), synth._get_rateBoost()
            check("%r of version 1.0 is %.1fx still" % (saved, expected), speaks_at(synth, expected), before)
            synth.saveSettings()
            synth.terminate()
            synth = start(conf)
            check("... and at the next start", (synth._get_rate(), synth._get_rateBoost()) == before)
            synth.terminate()

        # Profiles: one with a rate alone, one with a boost alone, one with neither, and one
        # that cannot be read
        conf = configuration({"voice": "josip", "rate": "60", "rateBoost": "True"}, {
            "brzo": {"speech": {"laprdus": {"rate": "90"}}}, "sporo": {"speech": {"laprdus": {"rateBoost": "False"}}},
            "glasno": {"speech": {"laprdus": {"volume": 90}}}, "drugi": {"speech": {"espeak": {"rateBoost": "True"}}},
            "prazan": {}})
        conf.disk["pokvaren"] = 1  # no profile
        synth = start(conf)
        check("the base configuration: 1.6x without the boost", own(conf) == (80, False) and speaks_at(synth, 1.6),
              own(conf))
        check("a profile with a rate alone gets both", own(conf, "brzo") == (57, True), own(conf, "brzo"))
        # (its rate was the base configuration's, which is another one now)
        check("a profile without the boost keeps its speed", own(conf, "sporo") == (60, False), own(conf, "sporo"))
        check("... and one that has neither", own(conf, "glasno") == (None, None))
        check("... and another synthesizer's", conf._getProfile("drugi")["speech"]["espeak"] == {"rateBoost": "True"})
        check("what was converted is saved with NVDA's configuration", conf._dirtyProfiles == {"brzo", "sporo"})
        synth.terminate()

        # NVDA's factory defaults forget the base configuration, not the profiles
        conf.profiles[0].clear()
        conf._rebuild()
        synth = start(conf)
        check("a converted profile is not converted again", own(conf, "brzo") == (57, True), own(conf, "brzo"))
        synth.terminate()

        # This version's own: a boost at 50 is three times the speed
        conf = configuration({"voice": "zvonko", "language": "hr", "rateBoost": "True"})
        synth = start(conf)
        check("a boost saved by this version stays", speaks_at(synth, 3.0) and own(conf) == (None, "True"), own(conf))
        synth.terminate()
        conf = configuration()
        synth = start(conf)
        synth._set_rateBoost(True)
        synth.saveSettings()
        synth.terminate()
        synth = start(conf)
        check("... in a new installation too", speaks_at(synth, 3.0), own(conf))
        synth.terminate()

        # An NVDA that keeps its profiles otherwise
        conf = configuration({"voice": "josip", "rateBoost": "True"})
        conf.listProfiles = lambda: 1 // 0
        synth = start(conf)
        check("an NVDA whose profiles cannot be listed still gets the driver, unconverted",
              own(conf) == (None, "True") and bool(run(synth, ["Dobar dan", IndexCommand(1)])))
        synth.terminate()
    finally:
        S.config.conf = saved_conf


def test_the_volume_boost_was_a_switch():
    """Until 2026-12-31 the volume boost was a switch, saved as volumeBoost.
    Every profile that has it gets the slider's position that sounds the same,
    once, and the switch goes."""
    import nvda_config as C
    saved_conf = S.config.conf

    def start(conf):
        S.config.conf = conf
        synth = drv.SynthDriver()
        synth.initSettings()
        return synth

    def configuration(base, disk=None, active=()):
        spec = {"speech": {"laprdus": {"volumeBoostLevel": C.Spec(50)}}}
        return C.ConfigManager(base={"speech": {"laprdus": base}}, disk=disk, active=active, spec=spec)

    def own(conf, name=None):
        section = (conf.profiles[0] if name is None else conf._getProfile(name))["speech"]["laprdus"]
        return section.get("volumeBoost"), section.get("volumeBoostLevel")

    try:
        write_settings(volume_boost=90)
        for saved, expected in (("True", 75), ("False", 50), (True, 75)):
            conf = configuration({"voice": "zvonko", "language": "hr", "volumeBoost": saved})
            synth = start(conf)
            check("a switch saved as %r is %d" % (saved, expected),
                  own(conf) == (None, expected) and synth._get_volumeBoostLevel() == expected
                  and synth._engine.get_volume_boost() == expected, own(conf))
            synth._set_volumeBoostLevel(60)
            synth.saveSettings()
            synth.terminate()
            synth = start(conf)
            check("... once: the slider stays where the user puts it", synth._get_volumeBoostLevel() == 60)
            synth.terminate()

        # NVDA does not save a switch that is off, its default. The file's value was
        # taken once, and is not taken again under the new name.
        conf = configuration({"voice": "zvonko", "language": "hr",
                              "takenFromSettingsFile": "letterSounds volumeBoost"})
        synth = start(conf)
        check("a switch that was off, and so not saved, is 50 and not the file's", synth._get_volumeBoostLevel() == 50,
              synth._get_volumeBoostLevel())
        taken = conf.profiles[0]["speech"]["laprdus"][drv._SEEDED_KEY].split()
        check("... and the list of what was taken has the new name", "volumeBoostLevel" in taken
              and "volumeBoost" not in taken, taken)
        synth.terminate()

        conf = configuration({"voice": "zvonko", "volumeBoost": "True"}, {
            "tiho": {"speech": {"laprdus": {"volumeBoost": "False"}}},
            "novi": {"speech": {"laprdus": {"volumeBoost": "True", "volumeBoostLevel": 20}}},
            "brzo": {"speech": {"laprdus": {"rate": 80}}}, "drugi": {"speech": {"espeak": {"volumeBoost": "True"}}},
            "prazan": {}}, active=("tiho",))
        conf.disk["pokvaren"] = 1  # no profile
        synth = start(conf)
        check("every profile gets its own", (own(conf), own(conf, "tiho")) == ((None, 75), (None, 50)))
        check("... the active one is heard", synth._get_volumeBoostLevel() == 50)
        check("a slider that is there stays", own(conf, "novi") == (None, 20), own(conf, "novi"))
        check("a profile without the switch gets nothing", own(conf, "brzo") == (None, None))
        check("another synthesizer's stays", conf._getProfile("drugi")["speech"]["espeak"] == {"volumeBoost": "True"})
        check("what was converted is saved with NVDA's configuration", {"tiho", "novi"} <= conf._dirtyProfiles,
              conf._dirtyProfiles)
        synth.terminate()
    finally:
        S.config.conf = saved_conf


def test_voice_dictionaries_follow_the_names():
    """NVDA names a voice dictionary after the voice's name, and the names
    changed (2026-12-02, I-13): the driver copies the dictionaries of the old
    names once, at its start, and loads the dictionary of the voice's name in
    the saved language (NVDA sets the voice before the language) and after a
    change of language. The copy itself: test_voice_dictionaries.py."""
    folder = os.path.join(S.dictFormatUpgrade.voiceDictsPath, "laprdus")
    shutil.rmtree(folder, ignore_errors=True)
    os.makedirs(folder)

    def path(name):
        return os.path.join(folder, "laprdus-%s.dic" % name)

    for name in ("Stojan", "Laprdus Josip (Croatian)"):
        with open(path(name), "w", encoding="utf-8") as f:
            f.write(name)
    write_settings()
    try:
        synth = new_synth()
        check("at the start, a beta's dictionary of Stojan is Krešimir's", os.path.exists(path("Krešimir")))
        check("... and Franciszek's in Polish", os.path.exists(path("Franciszek")))
        check("... and 1.0's dictionary of Josip is Josip's", os.path.exists(path("Josip")))
        check("... once: NVDA's configuration records it",
              S.config.conf["speech"]["laprdus"].get("voiceDictionariesCopied") == "1")
        synth.terminate()
        os.remove(path("Krešimir"))
        synth = drv.SynthDriver()
        synth.initSettings()
        check("a later start copies nothing", not os.path.exists(path("Krešimir")))

        # Stojan saved with Serbian: NVDA sets the voice while the language
        # is still Croatian
        conf = S.config.conf["speech"]
        synth._set_language("hr")
        conf["laprdus"] = dict(conf["laprdus"], voice="stojan", language="sr")
        del S.LOADED_VOICE_DICTS[:]
        synth.loadSettings()
        check("Stojan saved with Serbian has Stojan's dictionary",
              S.LOADED_VOICE_DICTS[-1:] == ["Stojan"], S.LOADED_VOICE_DICTS)
        synth._set_language("hr")
        check("... and Krešimir's after a change to Croatian",
              S.LOADED_VOICE_DICTS[-1:] == ["Krešimir"], S.LOADED_VOICE_DICTS)
        synth.terminate()
    finally:
        shutil.rmtree(folder, ignore_errors=True)


def test_settings_order():
    ids = [getattr(s, "id", s) for s in drv.SynthDriver._allSettings]
    check("the Language setting comes before the Voice setting",
          ids[:2] == ["language", "voice"])


if __name__ == "__main__":
    test_settings_order()
    test_spelling_mode()
    test_letter_sounds_only_where_letters_are_sounded()
    test_capital_pitch(force_pitch=False)
    test_capital_pitch(force_pitch=True)
    test_rate_and_volume()
    test_volume_boost()
    test_voice_quality()
    test_voice_tags()
    test_a_document_the_user_reads_is_text()
    test_pause_between_words()
    test_delayed_description()
    test_items_and_phone_numbers()
    test_carried_periods_and_the_settings_file()
    test_cancel()
    test_polish()
    test_half_an_emoji_costs_no_text()
    test_the_output_device_of_nvda()
    test_terminate_while_speaking()
    test_voices_follow_the_language()
    test_a_language_the_voice_does_not_speak_switches_to_zvonko()
    test_saved_settings_load_cleanly()
    test_a_stretch_the_voice_does_not_speak_is_spoken_by_zvonko()
    test_user_dictionaries_by_language()
    test_user_dictionaries_without_a_readable_settings_file()
    test_a_value_of_the_wrong_kind_costs_only_itself()
    test_the_speed_of_a_file_without_the_inflection_level()
    test_a_switch_of_the_wrong_kind_is_not_on()
    test_a_hand_edited_user_dictionary_keeps_its_entries()
    test_english()
    test_settings_from_the_file_are_taken_once()
    test_the_rate_boost_of_version_1_keeps_its_speed()
    test_the_volume_boost_was_a_switch()
    test_voice_dictionaries_follow_the_names()
    print("%d failed" % len(failures))
    sys.exit(1 if failures else 0)

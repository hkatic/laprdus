# Laprdus synthesizer driver for Linda, the fork of the NVDA screen reader for Linux.
#
# It is the NVDA add-on's driver (src/platform/windows/nvda/addon/synthDrivers/laprdus)
# without what is Windows's or an older NVDA's, and it has the settings NVDA's voice
# settings show, under the same ids. What a setting does and why the threads are as
# they are is the same in both: a fix of one usually belongs in the other.
# .claude/rules/linda.md lists where they differ.
#
# Python 3.13 and later (Linda's).

import contextlib
import json
import os
import queue
import threading
import time
from collections import OrderedDict
from collections.abc import Callable, Iterable
from dataclasses import dataclass, field

import addonHandler
import config
import globalVars
import languageHandler
import nvwave
import speechDictHandler
import synthDriverHandler
from autoSettingsUtils.driverSetting import BooleanDriverSetting, NumericDriverSetting
from autoSettingsUtils.utils import StringParameterInfo
from logHandler import log
from speech.commands import (
    BreakCommand,
    CharacterModeCommand,
    IndexCommand,
    LangChangeCommand,
    PitchCommand,
    RateCommand,
    VolumeCommand,
)
from synthDriverHandler import VoiceInfo, synthDoneSpeaking, synthIndexReached

from . import _laprdus

try:
    addonHandler.initTranslation()
except addonHandler.AddonError:
    # Not in an add-on's folder (a test): Linda's own translations
    pass

# The voice of every language until the user chooses one, and the one that speaks
# where the voice chosen does not speak the language (the engine's stand-in)
DEFAULT_VOICE = "zvonko"
DEFAULT_LANGUAGE = "hr"

# The settings hidden while the language is one whose letters have no sounds to be
# spelled by. Their values are kept for the other languages.
_BY_SOUND_SETTINGS = ("letterSounds",)

# The engine's audio: 16-bit mono
SAMPLE_RATE = 22050
_BYTES_PER_FRAME = 2

# The longest silence a text begins with by itself, ms: a voiceless stop's closure
# (measured: 22). A longer one is a pause that was asked for.
_OWN_LEADING_SILENCE_MS = 30

# How many times faster Rate boost makes every position of the slider
RATE_BOOST = 3.0

# The step of the slider for the pause between words, ms: a pause of a few
# milliseconds between words is heard, so it is finer than the others' 10
_WORD_PAUSE_STEP = 5

# The settings Linda's prosody commands change. Linda raises the pitch of a
# capital letter it spells with PitchCommand(offset=...) before the letter and
# PitchCommand() after it, for a synthesizer that lists the command.
_PROSODY_SETTINGS = {PitchCommand: "pitch", RateCommand: "rate", VolumeCommand: "volume"}


def _languageFromTag(tag: str | None, setting: str | None = None) -> str | None:
    """The language of the engine ("hr") a tag asks for ("hr_HR", "sr-Latn-RS",
    "slv"); None for no tag and for a language Laprdus does not speak. `setting` is
    the Language setting: the English that "en" alone means, when it is one."""
    if not tag:
        return None
    return _laprdus.language(str(tag).strip(), setting if setting and setting.startswith("en") else None)


def _languageDescription(code: str) -> str | None:
    """Linda's name for a language of the engine ("en_gb"); it writes a region in
    capitals."""
    language, _separator, region = code.partition("_")
    return languageHandler.getLanguageDescription(f"{language}_{region.upper()}" if region else language)


def _factor(value: float) -> float:
    """What a position of the rate or the pitch slider multiplies the voice's
    own by: 0 is half, 50 as it is, 100 double."""
    return 0.5 + value / 100 if value <= 50 else value / 50


def _prosodyChange(command) -> tuple[int, float] | None:
    """The change a prosody command asks for, as (offset, multiplier) on the
    slider's scale; None for a return to the setting.

    The command's newValue would resolve it against the saved setting. The driver
    resolves it against what it applies, so that a rate or a pitch forced in
    settings.json is changed too.
    """
    if command.isDefault:
        return None
    return command._offset, command._multiplier


def _changed(value: float, change: tuple[int, float] | None) -> float:
    if change is None:
        return value
    offset, multiplier = change
    return max(0, min(100, value + offset if offset else value * multiplier))


def _percent(value) -> int:
    """A setting from 0 to 100, 50 for a value that is no number."""
    try:
        value = round(float(value))
    except (TypeError, ValueError, OverflowError):
        value = 50
    return max(0, min(100, value))


def _pause(value, default: int = 100, step: int = 10) -> int:
    """A pause: whole milliseconds, 0 to 2000, in the steps of its slider."""
    try:
        value = round(float(value) / step) * step
    except (TypeError, ValueError, OverflowError):
        value = default
    return max(0, min(2000, value))


def _wordPause(value) -> int:
    return _pause(value, default=0, step=_WORD_PAUSE_STEP)


# --- settings.json
#
# The file of the Laprdus programs, ~/.config/Laprdus/settings.json. The driver
# only reads it, and only what the voice settings have no control for. A value of
# the wrong kind is that setting's default and costs no other setting, as in the
# engine (UserSettings::parse in src/common/config.rs).


def _number(value, default: float) -> float:
    try:
        value = float(value)
    except (TypeError, ValueError):
        return default
    # NaN is the one number that does not equal itself
    return default if value != value or value in (float("inf"), float("-inf")) else value


def _switch(value, default: bool) -> bool:
    if isinstance(value, str):
        text = value.strip().lower()
        if text in ("true", "1", "yes", "on"):
            return True
        if text in ("false", "0", "no", "off"):
            return False
        return default
    if isinstance(value, (bool, int, float)) and value == value:
        return bool(value)
    return default


def _withoutTrailingCommas(text: str) -> str:
    """JSON text without the commas before a closing } or ], outside strings: the
    engine forgives them too (without_trailing_commas in src/common/config.rs)."""
    out = []
    inString = escaped = False
    for at, c in enumerate(text):
        if inString:
            inString = escaped or c != '"'
            escaped = not escaped and c == "\\"
        elif c == '"':
            inString = True
        elif c == "," and text[at + 1 :].lstrip()[:1] in ("}", "]"):
            continue
        out.append(c)
    return "".join(out)


@dataclass
class _Item:
    """One thing the speech thread does: speak a text, spell it, or be silent."""

    text: str = ""
    #: The index Linda is told of when this item begins
    index: int | None = None
    spelled: bool = False
    #: Silence of this length (ms) and no text
    breakMs: int = 0
    #: The language a LangChangeCommand asked for; None is the Language setting's
    language: str | None = None
    #: The changes the prosody commands in force ask for, by setting
    prosody: dict[str, tuple[int, float]] = field(default_factory=dict)
    #: Whether the text goes on that of the item before, so that its voice tags hold
    continues: bool = False


def _convertVolumeBoost(synth: str):
    """The volume boost was a switch until 2026-12-31. Every configuration profile that
    has it gets the slider's position that sounds the same, 75 for on and 50 for off.
    The slider has an id of its own: Linda refuses a saved "True" for a number, and
    would take another synthesizer.

    The profiles' own sections are read and written: Linda's combined one has the
    active profiles alone, and no key can be deleted from it."""
    conf = config.conf
    profiles = [conf.profiles[0]]
    for name in conf.listProfiles():
        try:
            profiles.append(conf._getProfile(name))
        except Exception:
            log.debugWarning(f"Laprdus: the profile {name} could not be read", exc_info=True)
    for profile in profiles:
        section = profile.get("speech", {}).get(synth)
        if not section or "volumeBoost" not in section:
            continue
        on = str(section.pop("volumeBoost")).lower() == "true"
        section.setdefault("volumeBoostLevel", 75 if on else 50)
        if profile is not conf.profiles[0]:
            conf._dirtyProfiles.add(profile.name)
        # What Linda may have read of it already
        cache = conf["speech"][synth]._cache
        cache.pop("volumeBoost", None)
        cache.pop("volumeBoostLevel", None)


def _customSettings() -> list[BooleanDriverSetting | NumericDriverSetting]:
    """The settings after Linda's own: those NVDA's voice settings show, in their
    order and with their ids. The labels are translated by the NVDA add-on's
    catalogues, so they are the same to the letter."""

    def quality(setting: str, label: str, name: str) -> NumericDriverSetting:
        return NumericDriverSetting(
            setting,
            label,
            availableInSettingsRing=True,
            defaultVal=50,
            minStep=1,
            normalStep=5,
            largeStep=10,
            displayName=name,
        )

    def pause(setting: str, label: str, name: str) -> NumericDriverSetting:
        return NumericDriverSetting(
            setting,
            label,
            defaultVal=100,
            minVal=0,
            maxVal=2000,
            minStep=10,
            normalStep=50,
            largeStep=200,
            displayName=name,
        )

    return [
        quality("volumeBoostLevel", _("Volume boost"), _("Volume boost")),
        quality("headSize", _("&Head size"), _("Head size")),
        quality("breathiness", _("Breathi&ness"), _("Breathiness")),
        quality("roughness", _("Ro&ughness"), _("Roughness")),
        quality("brightness", _("Bri&ghtness"), _("Brightness")),
        quality("bass", _("B&ass"), _("Bass")),
        quality("mid", _("Midrange"), _("Midrange")),
        quality("treble", _("Treble"), _("Treble")),
        BooleanDriverSetting(
            "letterSounds",
            _("Spell letters b&y their sounds"),
            defaultVal=True,
            displayName=_("Spell letters by their sounds"),
        ),
        BooleanDriverSetting(
            "numbersAsDigits",
            _("Spea&k numbers digit by digit"),
            defaultVal=False,
            displayName=_("Speak numbers digit by digit"),
        ),
        BooleanDriverSetting(
            "voiceTags",
            _("Back&quote voice tags"),
            defaultVal=False,
            displayName=_("Backquote voice tags"),
        ),
        pause("pauseAfterSentence", _("Pause a&fter a sentence (ms)"), _("Pause after a sentence")),
        pause("pauseAfterComma", _("Pause after a comma (ms)"), _("Pause after a comma")),
        pause("pauseAtNewline", _("Pause at a ne&w line (ms)"), _("Pause at a new line")),
        NumericDriverSetting(
            "pauseBetweenWords",
            _("Pause between words (ms)"),
            defaultVal=0,
            minVal=0,
            maxVal=2000,
            minStep=_WORD_PAUSE_STEP,
            normalStep=_WORD_PAUSE_STEP,
            largeStep=50,
            displayName=_("Pause between words"),
        ),
        NumericDriverSetting(
            "spellingSpeed",
            _("Spelling speed"),
            defaultVal=50,
            minStep=1,
            normalStep=5,
            largeStep=10,
            displayName=_("Spelling speed"),
        ),
    ]


def _setting(attribute: str, convert: Callable, apply: str) -> tuple[Callable, Callable]:
    """The getter and the setter of a setting: kept in `attribute` as `convert`
    makes it, and handed to the engine by the method `apply`."""

    def getter(self):
        return getattr(self, attribute)

    def setter(self, value):
        setattr(self, attribute, convert(value))
        self._onEngine(getattr(self, apply))

    return getter, setter


class SynthDriver(synthDriverHandler.SynthDriver):
    name = "laprdus"
    description = "Laprdus"

    # The language is chosen apart from the voice and comes first: the voice list
    # shows the voices of that language, under their names in it
    _allSettings = (
        synthDriverHandler.SynthDriver.LanguageSetting(),
        synthDriverHandler.SynthDriver.VoiceSetting(),
        synthDriverHandler.SynthDriver.RateSetting(),
        synthDriverHandler.SynthDriver.RateBoostSetting(),
        synthDriverHandler.SynthDriver.PitchSetting(),
        synthDriverHandler.SynthDriver.InflectionSetting(),
        synthDriverHandler.SynthDriver.VolumeSetting(),
        *_customSettings(),
    )
    supportedCommands = {
        IndexCommand,
        CharacterModeCommand,
        BreakCommand,
        LangChangeCommand,
        PitchCommand,
        RateCommand,
        VolumeCommand,
    }
    supportedNotifications = {synthIndexReached, synthDoneSpeaking}

    def _get_supportedSettings(self):
        """The settings Linda shows for the language chosen."""
        if _laprdus.spellsBySound(self._language):
            return self._allSettings
        return tuple(setting for setting in self._allSettings if setting.id not in _BY_SOUND_SETTINGS)

    def getConfigSpec(self):
        """Of a hidden setting too, or its saved value would be read as text."""
        return self._getConfigSpecForSettings(self._allSettings)

    def saveSettings(self):
        """The hidden settings too: one that was changed before the language is kept."""
        self._saveSpecificSettings(self, self._allSettings)

    @classmethod
    def check(cls):
        # The library is not loaded here: Linda asks every driver when it lists the
        # synthesizers. One that does not load says why in the log when it is chosen.
        return os.path.isfile(_laprdus.LIBRARY)

    def __init__(self):
        super().__init__()

        # The settings, until Linda gives the saved ones (initSettings, after this)
        language = _languageFromTag(languageHandler.getLanguage())
        self._language = language or DEFAULT_LANGUAGE
        self._voice = DEFAULT_VOICE
        self._rate = 50
        self._rateBoost = False
        self._pitch = 50
        self._inflection = 50
        self._volume = 100
        self._volumeBoostLevel = 50
        self._headSize = 50
        self._breathiness = 50
        self._roughness = 50
        self._brightness = 50
        self._bass = 50
        self._mid = 50
        self._treble = 50
        self._letterSounds = True
        self._numbersAsDigits = False
        self._voiceTags = False
        self._pauseAfterSentence = 100
        self._pauseAfterComma = 100
        self._pauseAtNewline = 100
        self._pauseBetweenWords = 0
        self._spellingSpeed = 50

        # settings.json: the voice's own rate and pitch, which the sliders scale,
        # and whether Linda's sliders are ignored
        self._ownSpeed = 1.0
        self._ownPitch = 1.0
        self._ownVolume = 1.0
        self._forceSpeed = False
        self._forcePitch = False
        self._forceVolume = False

        # The language the engine speaks now: a LangChangeCommand may have moved it
        # away from the setting for a part of an utterance
        self._engineLanguage = None
        self._loadingSettings = False

        # Bumped by cancel(). An utterance carries the count of the moment it was
        # given, and the speech thread drops it, wherever it has got to with it, when
        # that is no longer the count.
        self._cancelCount = 0
        self._closing = False
        # The silence owed after the last spelled character: the cancel count it was
        # spoken under, its length (ms) and when the character ended
        self._owedPause = (0, 0, 0.0)
        # The utterances, each with its cancel count; None ends the thread
        self._utterances = queue.SimpleQueue()
        # The engine is used by one thread at a time. The speech thread holds the lock
        # while it works on an item; a setting changed meanwhile waits in _engineCalls.
        self._engineLock = threading.Lock()
        self._callsLock = threading.Lock()
        self._engineCalls = []
        self._speechThread = None
        self._player = None
        self._hooks = None

        self._engine = _laprdus.Engine()
        try:
            self._configFolder = _laprdus.configDirectory()
            # The files' times come first: one that changes while it is read is read again
            self._configTimes = self._configFileTimes()
            self._engine.loadBundledDictionaries()
            self._loadVoice()
            self._loadSharedSettings()
            # Made here, so that the sound device is ready for the first word. Another
            # device chosen in Linda makes Linda start the synthesizer anew.
            self._player = nvwave.WavePlayer(
                channels=1,
                samplesPerSec=SAMPLE_RATE,
                bitsPerSample=16,
                outputDevice=config.conf["audio"]["outputDevice"],
            )
            self._speechThread = threading.Thread(target=self._speechLoop, name="laprdus.speech", daemon=True)
            self._speechThread.start()
            # Last: what follows a failure here is not terminate()
            from ._speechHooks import SpeechHooks

            self._hooks = SpeechHooks(self)
        except BaseException:
            self._close()
            raise
        log.debug(f"Laprdus {_laprdus.version()}, configuration in {self._configFolder}")

    def initSettings(self):
        try:
            _convertVolumeBoost(self.name)
        except Exception:
            log.warning("Laprdus: the volume boost of the version before could not be converted", exc_info=True)
        try:
            super().initSettings()
        except BaseException:
            # A value in Linda's configuration that is out of range. Linda takes another
            # synthesizer and forgets this driver, which its thread would keep alive: it
            # would save the defaults over the settings not loaded yet.
            self._close()
            self._unregisterConfigSaveAction()
            raise

    def terminate(self):
        self._close()
        # Saves the settings
        super().terminate()

    def _close(self):
        if self._hooks is not None:
            self._hooks.remove()
            self._hooks = None
        if not self._endSpeechThread():
            # The thread is in the engine or the player: they are left to it, and go
            # with the driver when it is done. An engine destroyed under it would take
            # Linda down.
            log.warning("Laprdus: the speech thread does not end")
            return
        self._player = None
        self._engine.destroy()

    def _endSpeechThread(self) -> bool:
        """End the speech thread wherever it is; False when it has not ended after a
        second. A stop that comes just before the thread renders or feeds something
        does not reach it, so both are repeated."""
        self._closing = True
        self._cancelCount += 1
        self._utterances.put(None)
        thread = self._speechThread
        if thread is None or not thread.is_alive():
            return True
        deadline = time.monotonic() + 1.0
        while thread.is_alive() and time.monotonic() < deadline:
            self._player.stop()
            self._engine.cancel()
            thread.join(timeout=0.02)
        return not thread.is_alive()

    # --- Speaking

    def speak(self, speechSequence):
        items = self._itemsOf(speechSequence)
        if items:
            self._utterances.put((self._cancelCount, items))

    def cancel(self):
        self._cancelCount += 1
        # The sound first: the engine's call lets another thread run
        self._player.stop()
        self._engine.cancel()

    def pause(self, switch):
        self._player.pause(switch)

    def _itemsOf(self, speechSequence: Iterable) -> list[_Item]:
        """What the speech thread is to do for a speech sequence."""
        items = []
        texts = []
        # The index that belongs to the next text
        index = None
        spelling = False
        # None is the Language setting; every sequence starts from it
        language = None
        # Linda repeats the changes in force at the start of every sequence
        prosody = {}
        continues = False

        def add(text: str, spelled: bool = False):
            nonlocal index, continues
            items.append(_Item(text, index, spelled, 0, language, dict(prosody), continues and not spelled))
            index = None
            # A spelled character begins no utterance in the engine: a text after one
            # would go on the text before it, with its voice tags
            continues = continues or (not spelled and len(text.strip()) > 1)

        def flush():
            text = " ".join(texts)
            texts.clear()
            if text.strip():
                add(text)

        for item in speechSequence:
            if isinstance(item, str):
                if not spelling:
                    texts.append(item)
                elif text := item.strip():
                    add(text, spelled=len(text) == 1)
                continue
            # What came so far keeps its language, its prosody and its index
            flush()
            if isinstance(item, IndexCommand):
                if index is not None:
                    # Linda waits for every index, or it does not go on with say all
                    items.append(_Item(index=index))
                index = item.index
            elif isinstance(item, CharacterModeCommand):
                spelling = item.state
            elif isinstance(item, LangChangeCommand):
                # A language Laprdus does not speak is read in that of the setting
                language = _languageFromTag(item.lang, self._language)
            elif isinstance(item, BreakCommand):
                if item.time > 0:
                    items.append(_Item(breakMs=int(item.time)))
            elif setting := _PROSODY_SETTINGS.get(type(item)):
                change = _prosodyChange(item)
                if change is None:
                    prosody.pop(setting, None)
                else:
                    prosody[setting] = change
            else:
                log.debugWarning(f"Laprdus: unknown speech command {type(item).__name__}")
        flush()
        if index is not None:
            items.append(_Item(index=index))
        return items

    def _stale(self, generation: int) -> bool:
        """Whether what was given under this cancel count is no longer to be heard."""
        return generation != self._cancelCount or self._closing

    def _speechLoop(self):
        while (utterance := self._utterances.get()) is not None:
            generation, items = utterance
            for item in items:
                if self._stale(generation):
                    break
                with self._engineLock:
                    self._makeEngineCalls()
                    self._speakItem(item, generation)
                    self._makeEngineCalls()
                # One that came while the lock was being let go
                while self._engineCalls:
                    with self._engineLock:
                        self._makeEngineCalls()
            if self._utterances.empty() and not self._stale(generation):
                synthDoneSpeaking.notify(synth=self)

    def _onEngine(self, call: Callable[[], None]):
        """Make a call that changes the engine: now, or, while the speech thread works
        with it, when the thread is done with its item. A voice changed in the middle
        of a synthesis would be replaced under it, and Linda must not wait."""
        with self._callsLock:
            self._engineCalls.append(call)
        if self._engineLock.acquire(blocking=False):
            try:
                self._makeEngineCalls()
            finally:
                self._engineLock.release()

    def _makeEngineCalls(self):
        """Make the calls that wait. With _engineLock held."""
        while True:
            with self._callsLock:
                if not self._engineCalls:
                    return
                call = self._engineCalls.pop(0)
            try:
                call()
            except Exception:
                log.error("Laprdus: a setting could not be applied", exc_info=True)

    def _speakItem(self, item: _Item, generation: int):
        """Do one item, in the speech thread. The index is reported when its sound
        begins, so that Linda has the next text ready while this one plays, and always:
        without it say all would stop."""
        reported = item.index is None

        def report():
            nonlocal reported
            if not reported and not self._stale(generation):
                reported = True
                synthIndexReached.notify(synth=self, index=item.index)

        try:
            self._reloadChangedConfig()
            if item.breakMs:
                self._playBreak(item.breakMs, generation)
            elif text := item.text.strip():
                self._applyLanguage(item.language)
                self._applyProsody(item.prosody)
                if item.spelled or len(text) == 1:
                    self._playSpelled(text, generation, report)
                else:
                    self._playText(item, generation, report)
        except Exception:
            log.error("Laprdus: a text could not be spoken", exc_info=True)
        finally:
            report()

    def _feed(self, generation: int, data: bytes | None, size: int | None = None) -> bool:
        """Play samples, or silence of `size` bytes for None; False when the utterance
        was cancelled.

        Silence is not fed as samples: Linda leaves out silent samples at the start of
        what is played. A feed that begins after the player was stopped plays whole, so
        one that cancel() came just before is stopped here.
        """
        if self._stale(generation):
            return False
        self._player.feed(data, size)
        if self._stale(generation):
            self._player.stop()
            return False
        return True

    def _feedSilence(self, generation: int, ms: float) -> bool:
        frames = int(SAMPLE_RATE * ms / 1000)
        return frames <= 0 or self._feed(generation, None, frames * _BYTES_PER_FRAME)

    def _feedOwedPause(self, generation: int) -> bool:
        """The silence owed after a spelled character, less the time that has passed
        since, so that a word spelled letter by letter keeps its cadence."""
        owedBy, ms, ended = self._owedPause
        self._owedPause = (0, 0, 0.0)
        if ms <= 0 or owedBy != generation:
            return not self._stale(generation)
        return self._feedSilence(generation, ms - (time.monotonic() - ended) * 1000)

    def _playBreak(self, ms: int, generation: int):
        """A silence of Linda's own. It takes the place of the one owed: Linda's delayed
        character descriptions come a second after the character, whatever the spelling
        speed."""
        self._owedPause = (0, 0, 0.0)
        self._engine.notePause()
        if self._feedSilence(generation, ms):
            self._player.idle()

    def _playSpelled(self, text: str, generation: int, report: Callable[[], None]):
        samples, pauseMs = self._engine.spell(text)
        report()
        if samples and self._feedOwedPause(generation) and self._feed(generation, samples):
            self._player.idle()
            self._owedPause = (generation, pauseMs, time.monotonic())

    def _playText(self, item: _Item, generation: int, report: Callable[[], None]):
        started = False
        # Until the first sound: a pause between words or of a voice tag can stand
        # before it, and Linda would leave it out
        leading = True

        def onAudio(samples: bytes) -> bool:
            nonlocal started, leading
            if not started:
                started = True
                report()
                if not self._feedOwedPause(generation):
                    return True
            if leading:
                sound = samples.lstrip(b"\0")
                leading = not sound
                size = (len(samples) - len(sound)) // _BYTES_PER_FRAME * _BYTES_PER_FRAME
                if size > SAMPLE_RATE * _OWN_LEADING_SILENCE_MS // 1000 * _BYTES_PER_FRAME:
                    if not self._feed(generation, None, size):
                        return True
                    samples = samples[size:]
            return bool(samples) and not self._feed(generation, samples)

        if self._engine.speak(item.text, onAudio, item.continues) and started:
            self._player.idle()

    # --- What the engine is told

    def _loadVoice(self):
        """Make the engine speak with the Voice setting. The dictionaries stay."""
        self._engine.setVoice(self._voice)
        # The voice's own character: a child's, a grandmother's
        self._engine.set("pitch", 1.0)
        self._engineLanguage = None
        self._applyLanguage()
        self._applySettings()

    def _applyLanguage(self, language: str | None = None):
        language = language or self._language
        if language != self._engineLanguage:
            self._engine.setLanguage(language)
            self._engineLanguage = language

    def _applySettings(self):
        self._applyProsody()
        self._applyInflection()
        self._applyQuality()
        self._applyReading()

    def _applyProsody(self, changes: dict[str, tuple[int, float]] | None = None):
        """The rate, the pitch and the volume: the sliders, changed as the prosody
        commands of a text ask. With a value forced in settings.json the slider is
        ignored and a change starts from its middle."""
        changes = changes or {}
        self._applyRate(changes.get("rate"))
        self._applyPitch(changes.get("pitch"))
        self._applyVolume(changes.get("volume"))

    def _applyRate(self, change: tuple[int, float] | None = None):
        value = _changed(50 if self._forceSpeed else self._rate, change)
        self._engine.set("speed", self._ownSpeed * _factor(value))
        self._engine.set("acceleration", RATE_BOOST if self._rateBoost and not self._forceSpeed else 1.0)

    def _applyPitch(self, change: tuple[int, float] | None = None):
        value = _changed(50 if self._forcePitch else self._pitch, change)
        self._engine.set("user_pitch", self._ownPitch * _factor(value))

    def _applyVolume(self, change: tuple[int, float] | None = None):
        value = _changed(100 if self._forceVolume else self._volume, change)
        self._engine.set("volume", value / 100 * (self._ownVolume if self._forceVolume else 1.0))

    def _applyInflection(self):
        self._engine.set("inflection_level", self._inflection / 100)

    def _applyQuality(self):
        self._engine.set("head_size", self._headSize)
        self._engine.set("breathiness", self._breathiness)
        self._engine.set("roughness", self._roughness)
        self._engine.set("brightness", self._brightness)
        self._engine.set("bass", self._bass)
        self._engine.set("mid", self._mid)
        self._engine.set("treble", self._treble)

    def _applyReading(self):
        self._engine.set("volume_boost", self._volumeBoostLevel)
        self._engine.set("spelling_mode", self._letterSounds)
        self._engine.set("number_mode", self._numbersAsDigits)
        self._engine.set("voice_tags", self._voiceTags)
        self._engine.set("sentence_pause", self._pauseAfterSentence)
        self._engine.set("comma_pause", self._pauseAfterComma)
        self._engine.set("newline_pause", self._pauseAtNewline)
        self._engine.set("word_pause", self._pauseBetweenWords)
        self._engine.set("spelling_speed", self._spellingSpeed)

    # --- settings.json and the user's dictionaries

    def _configFileTimes(self) -> dict[str, tuple[int, ...]]:
        """What tells that a JSON file of the configuration folder was changed:
        settings.json and the user's dictionaries of every kind and language. The time
        alone does not: every file Nix puts there is a link to one of 1970."""
        times = {}
        try:
            with os.scandir(self._configFolder) as entries:
                for entry in entries:
                    if entry.name.endswith(".json"):
                        with contextlib.suppress(OSError):  # a link to nothing, a file that has just gone
                            stat = entry.stat()
                            times[entry.name] = (stat.st_mtime_ns, stat.st_ctime_ns, stat.st_ino, stat.st_size)
        except OSError:
            # No folder
            pass
        return times

    def _reloadChangedConfig(self):
        """Read the configuration again when a file of it was changed, added or removed
        since. In the speech thread, before every item."""
        times = self._configFileTimes()
        if times == self._configTimes:
            return
        self._configTimes = times
        log.debug("Laprdus: the configuration was changed and is read again")
        try:
            self._loadSharedSettings()
        except Exception:
            log.error("Laprdus: the changed configuration could not be read", exc_info=True)

    def _readSettingsFile(self) -> dict:
        """settings.json, read as the engine reads it; empty without the file or when it
        is no JSON object."""
        path = os.path.join(self._configFolder, "settings.json")
        try:
            with open(path, encoding="utf-8-sig") as f:
                text = f.read()
            try:
                settings = json.loads(text)
            except ValueError:
                settings = json.loads(_withoutTrailingCommas(text))
        except FileNotFoundError:
            return {}
        except (OSError, ValueError) as e:
            log.warning(f"Laprdus: {path} could not be read, its settings are the defaults: {e}")
            return {}
        return settings if isinstance(settings, dict) else {}

    def _loadSharedSettings(self):
        settings = self._readSettingsFile()

        def section(name: str) -> dict:
            value = settings.get(name)
            return value if isinstance(value, dict) else {}

        speech = section("speech")
        force = section("force")
        self._forceSpeed = _switch(force.get("speed"), False)
        self._forcePitch = _switch(force.get("pitch"), False)
        self._forceVolume = _switch(force.get("volume"), False)
        self._ownSpeed = _number(speech.get("speed"), 1.0)
        self._ownPitch = _number(speech.get("pitch"), 1.0)
        self._ownVolume = _number(speech.get("volume"), 1.0)
        # Version 1.0 ignored a rate and a pitch that were not forced, and so does the
        # engine with a file of its (UserSettings::parse)
        version = settings.get("version")
        old = version.startswith("1") if isinstance(version, str) else "inflection" in speech
        if old and "inflection_level" not in speech:
            if not self._forceSpeed:
                self._ownSpeed = 1.0
            if not self._forcePitch:
                self._ownPitch = 1.0
        self._applyProsody()
        self._engine.set("emoji_enabled", _switch(speech.get("emoji"), False))
        self._engine.set("spelling_pause", _pause(section("pauses").get("spelling", 200), default=200))

        if not _switch(section("dictionaries").get("user_enabled"), True):
            self._engine.clearUserDictionaries()
            return
        if problems := self._engine.loadUserDictionaries():
            log.warning(f"Laprdus: a dictionary is no valid JSON, what could be read of it is used ({problems})")
        log.debug(f"Laprdus: the user's accents: {self._engine.accentReport()}")

    # --- The settings

    _get_rate, _set_rate = _setting("_rate", _percent, "_applyRate")
    _get_rateBoost, _set_rateBoost = _setting("_rateBoost", bool, "_applyRate")
    _get_pitch, _set_pitch = _setting("_pitch", _percent, "_applyPitch")
    _get_inflection, _set_inflection = _setting("_inflection", _percent, "_applyInflection")
    _get_volume, _set_volume = _setting("_volume", _percent, "_applyVolume")
    _get_volumeBoostLevel, _set_volumeBoostLevel = _setting("_volumeBoostLevel", _percent, "_applyReading")
    _get_headSize, _set_headSize = _setting("_headSize", _percent, "_applyQuality")
    _get_breathiness, _set_breathiness = _setting("_breathiness", _percent, "_applyQuality")
    _get_roughness, _set_roughness = _setting("_roughness", _percent, "_applyQuality")
    _get_brightness, _set_brightness = _setting("_brightness", _percent, "_applyQuality")
    _get_bass, _set_bass = _setting("_bass", _percent, "_applyQuality")
    _get_mid, _set_mid = _setting("_mid", _percent, "_applyQuality")
    _get_treble, _set_treble = _setting("_treble", _percent, "_applyQuality")
    _get_letterSounds, _set_letterSounds = _setting("_letterSounds", bool, "_applyReading")
    _get_numbersAsDigits, _set_numbersAsDigits = _setting("_numbersAsDigits", bool, "_applyReading")
    _get_voiceTags, _set_voiceTags = _setting("_voiceTags", bool, "_applyReading")
    _get_pauseAfterSentence, _set_pauseAfterSentence = _setting("_pauseAfterSentence", _pause, "_applyReading")
    _get_pauseAfterComma, _set_pauseAfterComma = _setting("_pauseAfterComma", _pause, "_applyReading")
    _get_pauseAtNewline, _set_pauseAtNewline = _setting("_pauseAtNewline", _pause, "_applyReading")
    _get_pauseBetweenWords, _set_pauseBetweenWords = _setting("_pauseBetweenWords", _wordPause, "_applyReading")
    _get_spellingSpeed, _set_spellingSpeed = _setting("_spellingSpeed", _percent, "_applyReading")

    def _get_voice(self):
        return self._voice

    def _set_voice(self, value):
        """Any voice of the engine is taken, one of another language too: Linda sets the
        voice before the language when it loads the settings (loadSettings puts the two
        right afterwards)."""
        voice = _laprdus.voiceId(value) if value else None
        if voice is None:
            log.warning(f"Laprdus: no voice {value!r}, {DEFAULT_VOICE} is used")
            voice = DEFAULT_VOICE
        if voice != self._voice:
            self._voice = voice
            self._onEngine(self._loadVoice)

    def _get_availableVoices(self):
        """The voices of the chosen language, under their names in it, and the voice in
        use: Linda looks it up here for its speech dictionary, and a driver whose voice
        is missing does not load."""
        # The language is a setting of its own, so a voice has none
        voices = OrderedDict(
            (voice, VoiceInfo(voice, name, None)) for voice, name in _laprdus.voices(self._language).items()
        )
        if self._voice not in voices:
            voices[self._voice] = VoiceInfo(self._voice, _laprdus.voiceName(self._voice), None)
        return voices

    def _get_availableLanguages(self):
        return OrderedDict(
            (code, StringParameterInfo(code, _languageDescription(code) or name))
            for code, name in _laprdus.languages().items()
        )

    def _get_language(self):
        return self._language

    def languageSpoken(self, tag: str | None = None) -> str:
        """The language a text after a LangChangeCommand for `tag` is spoken in: the
        rules for the text before Linda's symbols ask (_speechFilter.laprdus_english)."""
        return _languageFromTag(tag, self._language) or self._language

    def _set_language(self, value):
        language = _languageFromTag(value, self._language)
        if language is None:
            log.warning(f"Laprdus: no language {value!r}, {self._language} is kept")
            return
        if language == self._language:
            return
        self._language = language
        self._onEngine(self._applyLanguage)
        if self._loadingSettings:
            # loadSettings puts the voice right when it is done
            return
        if _laprdus.voiceSpeaks(self._voice, language):
            # The voice has another name now, and Linda names its dictionary after it
            self._voiceNameChanged()
        else:
            # Josip, and Slovenian: the default voice from now on
            synthDriverHandler.changeVoice(self, DEFAULT_VOICE)
        self._afterGui(self._refreshVoicePanels)

    def _voiceNameChanged(self):
        if globalVars.settingsRing is not None:
            # The ring keeps the voices it has listed
            globalVars.settingsRing.updateSupportedSettings(self)
        speechDictHandler.loadVoiceDict(self)

    def loadSettings(self, onlyChanged=False):
        self._loadingSettings = True
        try:
            super().loadSettings(onlyChanged)
            # Linda loads the settings shown for the language it finds, before it sets
            # the saved one
            hidden = [setting for setting in self._allSettings if setting.id in _BY_SOUND_SETTINGS]
            self._loadSpecificSettings(self, hidden, onlyChanged)
        finally:
            self._loadingSettings = False
        if _laprdus.voiceSpeaks(self._voice, self._language):
            # Linda loaded the dictionary of the voice's name in the language before, and
            # the ring has that language's voices where the voice is the same one
            self._voiceNameChanged()
        else:
            # A configuration profile with the language alone, or a file edited by hand
            log.debugWarning(f"Laprdus: {self._voice} does not speak {self._language}, {DEFAULT_VOICE} is used")
            synthDriverHandler.changeVoice(self, DEFAULT_VOICE)
            config.conf["speech"][self.name]["voice"] = DEFAULT_VOICE
        self._afterGui(self._refreshVoicePanels)

    @staticmethod
    def _afterGui(call: Callable[[], None]):
        """Make a call when Linda's window is done with the change it is in the middle of."""
        import wx

        # There is no window yet when Linda starts its synthesizer
        if wx.GetApp() is not None:
            wx.CallAfter(call)

    def _refreshVoicePanels(self):
        """Give an open voice settings panel the language that was chosen elsewhere, in
        the settings ring, with its voices and settings; Linda does it for a choice in
        the panel."""
        import wx
        from gui.settingsDialogs import VoiceSettingsPanel

        voices = [(voice.id, voice.displayName) for voice in self.availableVoices.values()]
        language = list(self.availableLanguages).index(self._language)
        windows = list(wx.GetTopLevelWindows())
        while windows:
            window = windows.pop()
            if not window:
                # Destroyed
                continue
            windows.extend(window.GetChildren())
            if (
                isinstance(window, VoiceSettingsPanel)
                and window.getSettings() is self
                and (
                    [(voice.id, voice.displayName) for voice in getattr(window, "_voices", ())] != voices
                    # The voices have the same names in every English
                    or window.languageList.GetSelection() != language
                )
            ):
                window.updateDriverSettings()

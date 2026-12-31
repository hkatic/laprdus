# -*- coding: utf-8 -*-
# LaprdusTTS NVDA SynthDriver
# Croatian/Serbian/Bosnian/Slovenian/Polish/Spanish text-to-speech synthesizer for NVDA
# Compatible with NVDA 2019.3 to 2026.1

import queue as Queue
import threading
from collections import OrderedDict

import addonHandler
import synthDriverHandler
from synthDriverHandler import synthIndexReached, synthDoneSpeaking, VoiceInfo
from logHandler import log
import time
import os as _os
import tempfile as _tempfile

# String types - Python 3 only (NVDA 2019.3+ requires Python 3)
string_types = (str,)

def _secure_mode():
    """Whether NVDA runs in secure mode (the sign-in and other secure screens)."""
    try:
        import globalVars
        return bool(getattr(globalVars.appArgs, "secure", False))
    except Exception:
        return False


# Debug file logging - only enabled when debug flag file exists
# To enable: create an empty file named "laprdus_debug" in the temp directory
# The file holds the beginning of every text NVDA speaks and every spelled
# character, which may be personal (the user guide, 7.2, says so). It is
# never written in NVDA's secure mode, where NVDA keeps no log either:
# secure screens show passwords.
_DEBUG_ENABLED = not _secure_mode() and _os.path.exists(_os.path.join(_tempfile.gettempdir(), "laprdus_debug"))
_DEBUG_LOG_PATH = _os.path.join(_tempfile.gettempdir(), "laprdus_debug.log") if _DEBUG_ENABLED else None

# The default voice of every language; the language is a setting of its own
# (see _default_language). Since 2026-12-01 a voice speaks the languages it
# has a name in: Zvonko, Stojan and Mirsad every language under a name of
# each (Stojan is Krešimir in Croatian, Zvonko Boštjan in Slovenian and
# Janusz in Polish, Mateo in Spanish), the singing voices every language but
# Spanish, Josip, Detence, Baba and Đedo Croatian, Serbian and Bosnian. The
# voice list follows the Language setting.
DEFAULT_VOICE = "zvonko"

# The languages of the engine, as NVDA language codes, in the
# engine's order (laprdus_get_language_info), with their native names
# for when NVDA has no description of its own
LANGUAGES = OrderedDict([
    ("hr", "Hrvatski"),
    ("sr", "Srpski"),
    ("bs", "Bosanski"),
    ("sl", "Slovenščina"),
    ("pl", "Polski"),
    # Latin American Spanish (es-419), one profile for every tag of Spanish
    ("es", "Español"),
    # English is three languages, its reference accents: General American,
    # Standard Southern British and General Australian (2026-12-08)
    ("en_us", "English (United States)"),
    ("en_gb", "English (United Kingdom)"),
    ("en_au", "English (Australia)"),
])
DEFAULT_LANGUAGE = "hr"
# English where nothing says which: the engine's own choice
DEFAULT_ENGLISH = "en_us"

# Three-letter ISO codes a LangChangeCommand or a saved setting might carry
_LANGUAGE_ALIASES = {
    "hrv": "hr",
    "srp": "sr",
    "bos": "bs",
    "slv": "sl",
    "pol": "pl",
    "spa": "es",
    "eng": "en",
}

# Voice ids of earlier versions and the ids that replaced them. The DLL
# accepts the old ones, but NVDA's voice combo compares the saved id with
# the keys of availableVoices, so the driver normalizes them. Vlado was
# removed on 2026-12-01: a saved Vlado is Josip (NVDA's voice dictionary of
# Vlado, laprdus-Vlado.dic, becomes Josip's where he has none:
# _OLD_VOICE_NAMES).
LEGACY_VOICE_IDS = {
    "vlado": "josip",
    "djed": "djedo",
    "dijete": "detence",
    "baka": "baba",
    "klapa": "dalmacija_klapa",
    "pjevac": "lika_velebit",
    "pevac": "solunac",
    "solist": "sarajevo_bembasa",
}


# Voices that were removed, and whose voice dictionary goes to the voice
# that replaced them only where that voice has none of its own
_REMOVED_VOICE_IDS = ("vlado",)

# The names the Laprdus voices had in NVDA before 2026-12-01, with the voice
# each named (its id now; "vlado" for Vlado). NVDA names a voice dictionary
# after the voice's name (speechDicts/voiceDicts.v1/laprdus/laprdus-<name>.dic),
# and the names changed: 1.0's "Laprdus Josip (Croatian)" is "Josip", and
# since 2026-12-01 a formant voice has a name in each language (Stojan is
# Krešimir in Croatian, Zvonko is Boštjan in Slovenian). The entries a user
# wrote for a voice under an old name are copied once to the files of its
# names now (_copy_old_voice_dictionaries; until 2026-12-02 they silently
# stopped applying). Kept for this copy alone, as LEGACY_VOICE_IDS keeps the
# old ids; the names are those of the voice registry's history
# (src/core/voice_registry.cpp until November 2026, src/common/voice.rs),
# which the driver showed as they were. The names of the presets since
# 2026-10-16 and of Josip, Detence, Baba and Đedo in the languages they speak
# have not changed.
_OLD_VOICE_NAMES = (
    # 1.0 (February 2026)
    ("Laprdus Josip (Croatian)", "josip"),
    ("Laprdus Vlado (Serbian)", "vlado"),
    ("Laprdus Detence (Croatian)", "detence"),
    ("Laprdus Baba (Croatian)", "baba"),
    ("Laprdus Djedo (Serbian)", "djedo"),
    # 2026-02-08 to 2026-10-16
    ("Laprdus Đedo (Serbian)", "djedo"),
    ("Laprdus Zvonko (Croatian)", "zvonko"),
    ("Laprdus Stojan (Serbian)", "stojan"),
    ("Laprdus Mirsad (Bosnian)", "mirsad"),
    ("Laprdus Zvonko Orguljaš (Croatian)", "orguljas"),
    ("Laprdus Klapa Zvonko (Croatian)", "dalmacija_klapa"),
    ("Laprdus Stojan Trubač (Serbian)", "trubac"),
    ("Laprdus Stojan Harmonikaš (Serbian)", "harmonikas"),
    ("Laprdus Mirsad Sevdalija (Bosnian)", "sevdalija"),
    ("Laprdus Mirsad Sazlija (Bosnian)", "sazlija"),
    ("Laprdus Zvonko Pjevač (Croatian)", "lika_velebit"),
    ("Laprdus Stojan Pevač (Serbian)", "solunac"),
    ("Laprdus Mirsad Solist (Bosnian)", "sarajevo_bembasa"),
    ("Laprdus Zvonko Bećarac (Croatian)", "becarac"),
    # 2026-10-16 to 2026-12-01: one name in every language
    ("Vlado", "vlado"),
    ("Zvonko", "zvonko"),
    ("Stojan", "stojan"),
    ("Mirsad", "mirsad"),
)

# The key of NVDA's configuration that says the old voice dictionaries were
# copied (not a setting: NVDA keeps a key it does not know)
_VOICE_DICTIONARIES_KEY = "voiceDictionariesCopied"


def _copy_old_voice_dictionaries(folder, names_of, file_name):
    """Copy the voice dictionaries of the old names (_OLD_VOICE_NAMES) in
    `folder` to the files of the voices' names now where those are missing.

    names_of(voice_id) gives a voice's names now, file_name(name) the file of
    a name. For each missing file, a dictionary of the voice itself wins over
    one of a voice it replaced (Vlado's for Josip), then the newest. Nothing
    is overwritten or removed: the old file stays. Returns the (source,
    target) paths copied."""
    import shutil

    candidates = {}
    for old_name, old_id in _OLD_VOICE_NAMES:
        source = _os.path.join(folder, file_name(old_name))
        if not _os.path.isfile(source):
            continue
        try:
            modified = _os.path.getmtime(source)
        except OSError:
            continue
        voice_id = _normalize_voice_id(old_id)
        replaced = old_id in _REMOVED_VOICE_IDS
        for name in names_of(voice_id):
            target = _os.path.join(folder, file_name(name))
            if _os.path.normcase(target) != _os.path.normcase(source):
                candidates.setdefault(target, []).append((replaced, -modified, source))
    copied = []
    for target in sorted(candidates):
        if _os.path.exists(target):
            continue
        source = min(candidates[target])[2]
        try:
            shutil.copyfile(source, target)
        except (IOError, OSError):
            log.debugWarning("LaprdusTTS: could not copy %s to %s" % (source, target), exc_info=True)
            continue
        copied.append((source, target))
    return copied


def _voice_dictionaries_folder(synth_name):
    """NVDA's folder of this synthesizer's voice dictionaries: WritePaths
    (NVDA 2023.2 and later), dictFormatUpgrade.voiceDictsPath (earlier), or
    the configuration folder's speechDicts\\voiceDicts.v1."""
    base = None
    try:
        from NVDAState import WritePaths
        base = WritePaths.voiceDictsDir
    except Exception:
        pass
    if not base:
        try:
            from speechDictHandler import dictFormatUpgrade
            base = dictFormatUpgrade.voiceDictsPath
        except Exception:
            pass
    if not base:
        import globalVars
        base = _os.path.join(globalVars.appArgs.configPath, "speechDicts", "voiceDicts.v1")
    return _os.path.join(base, synth_name)


def _voice_dictionary_file_name(synth_name, voice_name):
    """The file name NVDA gives a voice's dictionary: "laprdus-Krešimir.dic"
    (speechDictHandler.dictFormatUpgrade.createVoiceDictFileName)."""
    try:
        from speechDictHandler import dictFormatUpgrade
        return dictFormatUpgrade.createVoiceDictFileName(synth_name, voice_name)
    except Exception:
        pass
    try:
        import api
        voice_name = api.filterFileName(voice_name)
    except Exception:
        pass
    return "%s-%s.dic" % (synth_name, voice_name)


def _default_voice():
    """Voice of a new installation: Zvonko, whatever the language.

    The language, not the voice, follows NVDA's language (_default_language).
    NVDA saves the voice the user picks, so this only applies until then.
    """
    return DEFAULT_VOICE


def _english_from_tag(tag, chosen_english=None):
    """Which English ("en_us", "en_gb", "en_au") an English tag asks for.

    The engine decides (laprdus_resolve_language): English with a region is
    the accent of that region ("en_GB"), or the reference accent nearest to
    it ("en_NZ" is Australian); English alone ("en") is `chosen_english`,
    the English of the Language setting when that is an English, else the
    accent of the region of Windows, else American.
    """
    code = None
    try:
        from . import _laprdus
        code = _laprdus.resolve_language(str(tag).strip(), chosen_english, _laprdus.system_region())
    except Exception:
        # No library yet
        code = None
    language = (code or "").lower().replace("-", "_")
    if language in LANGUAGES and language.startswith("en"):
        return language
    return chosen_english if chosen_english in LANGUAGES else DEFAULT_ENGLISH


def _language_from_tag(tag, chosen_english=None):
    """The Laprdus language ("hr", "sr", "bs", "sl", "pl", "es", "en_us",
    "en_gb", "en_au") a language tag asks for, or None when it is empty or one
    Laprdus does not speak.

    Accepts NVDA's forms ("hr", "hr_HR", "sr_Latn", "bs_BA", "sl_SI", "pl"),
    BCP 47 ones ("hr-HR", "sr-Latn-RS") and ISO 639-2 codes ("hrv", "srp",
    "bos", "slv", "pol").
    English is the accent of its region, and without one what
    _english_from_tag() says (`chosen_english`: the Language setting when it
    is an English).
    """
    if not tag:
        return None
    try:
        primary = str(tag).strip().lower().replace("-", "_").split("_")[0]
    except Exception:
        return None
    primary = _LANGUAGE_ALIASES.get(primary, primary)
    if primary == "en":
        return _english_from_tag(tag, chosen_english)
    return primary if primary in LANGUAGES else None


def _is_english(language):
    """Whether a language of LANGUAGES is one of the English accents."""
    return bool(language) and str(language).startswith("en")


def _default_language():
    """Language of a new installation: NVDA's language when Laprdus speaks
    it (Croatian, Serbian, Bosnian, Slovenian, Polish, Spanish, or English in
    the accent of the region of Windows' regional format, else American),
    otherwise Croatian.

    NVDA saves the language the user picks, so this only applies until then.
    """
    try:
        import languageHandler
        lang = _language_from_tag(languageHandler.getLanguage())
    except Exception:
        lang = None
    return lang or DEFAULT_LANGUAGE


def _normalize_voice_id(voice_id):
    """Map a voice id of an earlier version onto the current one."""
    if not voice_id:
        return voice_id
    return LEGACY_VOICE_IDS.get(voice_id, voice_id)


def _without_trailing_commas(text):
    """JSON text without the commas before a closing } or ], outside strings:
    the engine forgives them too (without_trailing_commas in
    src/common/config.rs; change the two together)."""
    out = []
    in_string = escaped = False
    for at, c in enumerate(text):
        if in_string:
            in_string = escaped or c != '"'
            escaped = not escaped and c == '\\'
        elif c == '"':
            in_string = True
        elif c == ',' and text[at + 1:].lstrip()[:1] in ('}', ']'):
            continue
        out.append(c)
    return ''.join(out)


def _debug_log(msg):
    """Log debug message to file if debug mode is enabled."""
    if not _DEBUG_ENABLED or _DEBUG_LOG_PATH is None:
        return
    try:
        with open(_DEBUG_LOG_PATH, "a", encoding="utf-8") as f:
            f.write("[%s] %s\n" % (time.strftime("%H:%M:%S"), msg))
    except Exception:
        pass

# Initialize translation support for the addon
addonHandler.initTranslation()

# Import driver settings with fallback for different NVDA versions
try:
    from autoSettingsUtils.driverSetting import NumericDriverSetting, BooleanDriverSetting
    HAS_AUTO_SETTINGS = True
except ImportError:
    HAS_AUTO_SETTINGS = False

# Import speech commands with fallback for different NVDA versions
try:
    from speech.commands import IndexCommand, CharacterModeCommand, BreakCommand, LangChangeCommand
except ImportError:
    try:
        from speech import IndexCommand, CharacterModeCommand, BreakCommand, LangChangeCommand
    except ImportError:
        # Fallback for very old NVDA versions
        IndexCommand = None
        CharacterModeCommand = None
        BreakCommand = None
        LangChangeCommand = None

# The prosody commands: NVDA raises the pitch of a capital letter it spells
# with PitchCommand(offset=capPitchChange) before the letter and PitchCommand()
# after it, and only when the synthesizer lists PitchCommand among its
# supported commands (speech.getSpellingSpeech sets the change to 0
# otherwise). RateCommand and VolumeCommand work the same way.
try:
    from speech.commands import PitchCommand, RateCommand, VolumeCommand
except ImportError:
    try:
        from speech import PitchCommand, RateCommand, VolumeCommand
    except ImportError:
        PitchCommand = None
        RateCommand = None
        VolumeCommand = None

# Prosody command class -> the setting it changes
_PROSODY_SETTINGS = dict(
    (cls, name)
    for cls, name in ((PitchCommand, "pitch"), (RateCommand, "rate"), (VolumeCommand, "volume"))
    if cls is not None
)


def _prosody_setting(item):
    """The setting ("pitch", "rate", "volume") a prosody command changes, or None."""
    for cls, name in _PROSODY_SETTINGS.items():
        if isinstance(item, cls):
            return name
    return None


def _prosody_change(item):
    """The change a prosody command asks for, as (offset, multiplier) on
    NVDA's 0-100 scale, or None when it returns to the default.

    NVDA builds the command with either an offset (the capital pitch change
    is PitchCommand(offset=30)) or a multiplier (SSML-like prosody), never
    both; its newValue property would resolve them against the saved
    setting, but the driver resolves them itself against the slider it
    actually applies, so forced Laprdus values get the change too.
    """
    if getattr(item, "isDefault", False):
        return None
    offset = getattr(item, "_offset", None)
    multiplier = getattr(item, "_multiplier", None)
    if offset is None or multiplier is None:
        try:
            offset = item.offset
            multiplier = 1 if offset else item.multiplier
        except Exception:
            return None
    if not offset and multiplier == 1:
        return None
    return (offset, multiplier)


def _apply_prosody_change(value, change):
    """Apply an (offset, multiplier) change to a 0-100 slider value."""
    if not change:
        return value
    offset, multiplier = change
    if offset:
        value = value + offset
    else:
        value = value * multiplier
    return max(0, min(100, value))

# The entries of the Language combo: id plus display name
try:
    from autoSettingsUtils.utils import StringParameterInfo
except ImportError:
    try:
        from driverHandler import StringParameterInfo
    except ImportError:
        class StringParameterInfo(object):
            """Minimal stand-in for NVDA's StringParameterInfo."""
            def __init__(self, id, displayName):
                self.id = id
                self.displayName = displayName


def _setting_id(setting):
    """A setting's id (NVDA's settings are DriverSetting objects)."""
    return getattr(setting, "id", setting)


def _language_setting():
    """NVDA's standard Language setting (the "Language" combo of the voice
    settings and of the synth settings ring), saved by NVDA as
    speech.laprdus.language."""
    factory = getattr(synthDriverHandler.SynthDriver, "LanguageSetting", None)
    if factory is not None:
        return factory()
    from autoSettingsUtils.driverSetting import DriverSetting
    return DriverSetting(
        "language",
        # Translators: Label for the language setting of the synthesizer
        _("&Language"),
        availableInSettingsRing=True,
        # Translators: Label for the language setting in the synth settings ring
        displayName=_("Language"),
    )

# =============================================================================
# Constants
# =============================================================================

# Audio format: 22050 Hz, 16-bit mono
SAMPLE_RATE = 22050
BITS_PER_SAMPLE = 16
CHANNELS = 1
# The beginning of a text's sound, 100 ms, fed on its own while NVDA ducks the
# sound of other programs (see _feed)
FIRST_PIECE = SAMPLE_RATE // 10 * 2 * CHANNELS

# Rate configuration
RATE_MIN = 0.5          # Rate at the bottom of NVDA's slider
RATE_MAX = 2.0          # Rate at the top of NVDA's slider
RATE_BOOST = 3.0        # Rate boost multiplies every slider position
# The rate from NVDA's slider scales the Laprdus rate from settings.json (the
# voice's normal). Rate boost, as in other synthesizers, makes every position
# of the slider about three times faster: it is the engine's acceleration
# (the "acceleration" from settings.json is not used under NVDA), so the
# formant voices reach 6x and the recorded voices stop at their 4x.


def _nvda_to_rate_factor(nvda_rate):
    """Convert NVDA rate (0-100) to rate factor: 0 → 0.5x, 50 → 1.0x, 100 → 2.0x."""
    if nvda_rate <= 50:
        return RATE_MIN + (nvda_rate / 50.0) * (1.0 - RATE_MIN)
    return 1.0 + ((nvda_rate - 50) / 50.0) * (RATE_MAX - 1.0)


def _rate_of_version_1(nvda_rate):
    """The rate (0-100) and the rate boost that speak as version 1.0 did at
    `nvda_rate` with its boost on. There the boost stretched the upper half of
    the slider alone: 50 was 1.0x, 100 was 4.0x."""
    if nvda_rate <= 50:
        return nvda_rate, False
    factor = 1.0 + (nvda_rate - 50) / 50.0 * 3.0
    boost = factor > RATE_MAX
    if boost:
        factor /= RATE_BOOST
    # _nvda_to_rate_factor() the other way
    rate = (factor - RATE_MIN) * 100 if factor <= 1.0 else 50 + (factor - 1.0) * 50
    return int(round(rate)), boost


# The key in a section of NVDA's configuration whose rate boost of version 1.0
# was converted (not a setting: NVDA keeps a key it does not know)
_RATE_CONVERTED_KEY = "rateBoostConverted"


def _convert_rates_of_version_1(conf, synth_name):
    """Give the settings version 1.0 saved in NVDA, in the base configuration
    and in every profile, the rate and the rate boost that sound as they did
    (_rate_of_version_1): since 2.0 the boost makes every position three times
    faster, so whoever had it on at 50 heard three times the speed after the
    update (ISSUES.md I-287).

    Once: nothing is done when a profile has a language, a setting 1.0 did not
    have, or one of the keys this version writes. A profile that has one of the
    two settings takes the other from the base configuration, and gets both."""
    sections = _profile_sections(conf, synth_name)
    if any(key in section for _name, section in sections for key in ("language", _SEEDED_KEY, _RATE_CONVERTED_KEY)):
        return
    base = dict(sections[0][1]) if sections and sections[0][0] is None else {}
    converted = []
    for name, section in sections:
        if "rate" in section or "rateBoost" in section:
            rate = int(section.get("rate", base.get("rate", 50)))
            if _flag(section.get("rateBoost", base.get("rateBoost"))):
                converted.append((name, section, rate) + _rate_of_version_1(rate))
            elif "rate" not in section and _flag(base.get("rateBoost")):
                # The boost is off here, and the rate the base configuration's, which changes
                converted.append((name, section, rate, rate, False))
    for name, section, old, rate, boost in converted:
        section["rate"], section["rateBoost"], section[_RATE_CONVERTED_KEY] = rate, boost, "1"
        if name is not None:
            conf._dirtyProfiles.add(name)
        log.info("LaprdusTTS: rate %d with the rate boost of version 1.0 is now %d, boost %s (%s)" % (
            old, rate, boost, name or "base configuration"))
    if converted:
        # What NVDA may have read of them already
        cache = conf["speech"][synth_name]._cache
        for key in ("rate", "rateBoost"):
            cache.pop(key, None)


# The volume boost was a switch, volumeBoost, until 2026-12-31. The slider has
# an id of its own: NVDA refuses a saved "True" for a number, and would take
# another synthesizer. Never use the old id again.
_OLD_VOLUME_BOOST_KEY = "volumeBoost"
_VOLUME_BOOST_KEY = "volumeBoostLevel"
# The positions that sound as the switch did
_VOLUME_BOOST_ON = 75
_VOLUME_BOOST_OFF = 50


def _volumeBoostLevel(value):
    """The volume boost as a position of 0-100: of the switch it was in
    settings.json (true or false) too."""
    if isinstance(value, (bool, str)):
        return _VOLUME_BOOST_ON if _switch(value, False) else _VOLUME_BOOST_OFF
    return _clampQuality(value)


def _profile_sections(conf, synth_name):
    """The synthesizer's own settings in the base configuration (name None)
    and in every profile, as (name, section), where there are any. The
    profiles' own sections are read and written, as at the add-on's
    installation (_profiles in installTasks.py), since NVDA's combined one has
    the active profiles alone."""
    load = conf._getProfile
    profiles = [(None, conf.profiles[0])]
    for name in conf.listProfiles():
        try:
            profiles.append((name, load(name)))
        except Exception:
            log.debugWarning("LaprdusTTS: could not read the profile %s" % name, exc_info=True)
    sections = [(name, profile.get("speech", {}).get(synth_name)) for name, profile in profiles]
    return [(name, section) for name, section in sections if section]


def _convert_volume_boost(conf, synth_name):
    """Give every profile that has the volume boost as the switch it was the
    slider's position that sounds the same (75 for on, 50 for off), and take
    the switch out. Where the switch was taken from settings.json once
    (_SEEDED_KEY), the slider counts as taken: NVDA does not save a switch
    that is off, and the file's value must not come over it."""
    changed = False
    for name, section in _profile_sections(conf, synth_name):
        found = False
        if _OLD_VOLUME_BOOST_KEY in section:
            level = _volumeBoostLevel(section[_OLD_VOLUME_BOOST_KEY])
            if _VOLUME_BOOST_KEY not in section:
                section[_VOLUME_BOOST_KEY] = level
            del section[_OLD_VOLUME_BOOST_KEY]
            found = True
            log.info("LaprdusTTS: the volume boost is a slider now, at %s (%s)" % (
                section[_VOLUME_BOOST_KEY], name or "base configuration"))
        taken = str(section.get(_SEEDED_KEY) or "").split()
        if _OLD_VOLUME_BOOST_KEY in taken:
            taken = set(taken) - {_OLD_VOLUME_BOOST_KEY} | {_VOLUME_BOOST_KEY}
            section[_SEEDED_KEY] = " ".join(sorted(taken))
            found = True
        if found:
            changed = True
            if name is not None:
                conf._dirtyProfiles.add(name)
    if changed:
        # What NVDA may have read of them already
        cache = conf["speech"][synth_name]._cache
        for key in (_OLD_VOLUME_BOOST_KEY, _VOLUME_BOOST_KEY, _SEEDED_KEY):
            cache.pop(key, None)


def _nvda_to_laprdus_pitch(nvda_pitch):
    """Convert NVDA pitch (0-100) to Laprdus user_pitch (0.5-2.0).

    0 → 0.5x, 50 → 1.0x (neutral), 100 → 2.0x
    This maps to user_pitch range which preserves formants.
    """
    if nvda_pitch <= 50:
        # 0-50 maps to 0.5-1.0
        return 0.5 + (nvda_pitch / 50.0) * 0.5
    else:
        # 50-100 maps to 1.0-2.0
        return 1.0 + ((nvda_pitch - 50) / 50.0)


def _nvda_to_laprdus_volume(nvda_volume):
    """Convert NVDA volume (0-100) to Laprdus volume (0.0-1.0)."""
    return nvda_volume / 100.0


def _nvda_to_inflection_level(nvda_inflection):
    """Convert NVDA inflection (0-100) to the Laprdus inflection level (0.0-1.0).

    0 → monotone, 50 → the measured pitch movements, 100 → twice them.
    """
    return nvda_inflection / 100.0




# =============================================================================
# Custom Settings Factory Functions (only if autoSettingsUtils is available)
# =============================================================================

def _clampQuality(value):
    """A voice quality value as the engine takes it: an integer 0-100."""
    try:
        value = int(round(float(value)))
    except (TypeError, ValueError, OverflowError):
        value = 50
    return max(0, min(100, value))


# The step of NVDA's slider for the pause between words, ms: a pause of a few
# milliseconds between the words is heard, so it is finer than the others' 10
_WORD_PAUSE_STEP = 5


def _pause(value, default=100, step=10):
    """A pause as the engine takes it: whole milliseconds, 0-2000, in the
    steps of NVDA's slider; the default for a value that is no number."""
    try:
        value = int(round(float(value) / step)) * step
    except (TypeError, ValueError, OverflowError):
        value = default
    return max(0, min(2000, value))


def _number(value, default):
    """A number of settings.json. A value that is none (text that is not a
    number, a list, null, not finite) reads as the default, as in the
    engine (UserSettings::parse in src/common/config.rs), and costs no other
    setting: until 2026-12-15 float() raised on it, and the settings read
    after it kept the values of the last reading (I-66). A number written
    as text ("1.5") is taken, as it always was here."""
    try:
        value = float(value)
    except (TypeError, ValueError):
        return default
    # NaN is the only number that does not equal itself
    if value != value or value in (float("inf"), float("-inf")):
        return default
    return value


def _switch(value, default):
    """A switch of settings.json: true or false, or the default for a value
    that is neither, as in the engine (UserSettings::parse), which takes a
    real true or false alone. Until 2026-12-15 the value was used as Python
    takes it, so any text that is not empty was on: "force": {"speed":
    "false"} forced the rate, and "user_enabled": null turned the user's
    dictionaries off (I-73). Text that says which (true, yes, on, 1; false,
    no, off, 0) and a number, zero or not, are taken, as they always were
    here; other text, a list, an object and null are the default."""
    if isinstance(value, bool):
        return value
    if isinstance(value, str):
        text = value.strip().lower()
        if text in ("true", "1", "yes", "on"):
            return True
        if text in ("false", "0", "no", "off"):
            return False
        return default
    if isinstance(value, (int, float)):
        # NaN, the only number that does not equal itself, says nothing
        return default if value != value else value != 0
    return default


def _flag(value):
    """A switch as NVDA's configuration gives it."""
    if isinstance(value, str):
        return value.strip().lower() in ("true", "1", "yes", "on")
    return bool(value)


# The settings that were read from the shared settings.json until 2026-12-01
# and are NVDA's own since (the maintainer's decision): the setting's id, the
# section and key of settings.json and the conversion of its value. Each is
# taken once from the file, the first time this driver sees no saved value
# of it (_seedSettingsOnce), so nobody loses what the Laprdus Configurator set;
# after that the Configurator's values of these apply to SAPI5 only.
_SETTINGS_FROM_FILE = (
    (_VOLUME_BOOST_KEY, "speech", "volume_boost", _volumeBoostLevel),
    ("letterSounds", "spelling", "mode", lambda mode: str(mode).strip().lower() != "names"),
    ("numbersAsDigits", "numbers", "mode", lambda mode: str(mode).strip().lower() == "digits"),
    ("pauseAfterSentence", "pauses", "sentence", _pause),
    ("pauseAfterComma", "pauses", "comma", _pause),
    ("pauseAtNewline", "pauses", "newline", _pause),
    ("spellingSpeed", "spelling", "speed", _clampQuality),
)
# The key of NVDA's configuration that lists the settings taken from the file
# already (not a setting: NVDA keeps a key it does not know)
_SEEDED_KEY = "takenFromSettingsFile"

# The settings shown only while the Language setting is a language spelled
# by the sounds of its letters (Croatian, Serbian, Bosnian, Slovenian): the
# maintainer's rule of 2026-12-02. Polish, and any language like it later,
# is spelled by the letter names whatever the switch says, so NVDA's voice
# settings do not show it then; its value is kept, and saved, for the other
# languages (SynthDriver._get_supportedSettings).
_BY_SOUND_SETTINGS = ("letterSounds",)
# Whether the engine spells a language by sound, by language code
_spellsBySound = {}


def _spells_by_sound(language):
    """Whether the engine spells a language ("hr", "pl") by the sounds of its
    letters (laprdus_language_spells_by_sound, asked once per language)."""
    known = _spellsBySound.get(language)
    if known is None:
        try:
            from . import _laprdus
            known = bool(_laprdus.language_spells_by_sound(language))
        except Exception:
            # No library yet: show the switch, as before
            return True
        _spellsBySound[language] = known
    return known


def _createCustomSettings():
    """The add-on's own settings in NVDA's voice settings (and some in the
    synth settings ring), saved by NVDA as speech.laprdus.<id>:

    - after the volume, the volume boost (2026-12-01; since 2026-12-31 a
      slider, 0-100, 50 = the level as it is, 75 the switch it was before);
    - the voice quality settings (head size, breathiness, roughness and
      brightness, 0-100 each, 50 = the voice as it is, after synthesizer A's
      voice parameters; a listener asked for them in NVDA, November 2026);
    - bass, midrange and treble (0-100, 50 = the sound as it is; 2026-12-01,
      the midrange 2026-12-02);
    - the reading settings of the shared settings.json until 2026-12-01:
      letters spelled by their sounds, numbers digit by digit, the pauses
      after a sentence, after a comma and at a new line, and the spelling
      speed, taken from that file once (_SETTINGS_FROM_FILE);
    - among those, the voice tags (off) and the pause between words (0;
      2026-12-22), NVDA's own from the start: they are not taken from the file.

    The values of the Laprdus Configurator for all of these apply to SAPI5
    only, as its inflection settings do; the emoji, the spelling pause, the
    force switches and the user dictionaries stay in settings.json. Never use
    the ids sentencePause, commaPause, newlinePause, digitByDigit or
    inflectionEnabled: settings of builds before 1.0 kept them, and a value
    may still be saved (installTasks.py); nor volumeBoost, the switch of the
    builds before 2026-12-31 (_convert_volume_boost).
    """
    if not HAS_AUTO_SETTINGS:
        return []
    return [
        NumericDriverSetting(
            _VOLUME_BOOST_KEY,
            # Translators: Label for the volume boost setting (louder or quieter speech, 50 as it is) in NVDA's voice settings
            _("Volume boost"),
            availableInSettingsRing=True, defaultVal=50, minStep=1, normalStep=5, largeStep=10,
            # Translators: Label for the volume boost setting in the synth settings ring
            displayName=_("Volume boost")),
        NumericDriverSetting(
            "headSize",
            # Translators: Label for the head size setting (the length of the vocal tract) in NVDA's voice settings
            _("&Head size"),
            availableInSettingsRing=True, defaultVal=50, minStep=1, normalStep=5, largeStep=10,
            # Translators: Label for the head size setting in the synth settings ring
            displayName=_("Head size")),
        NumericDriverSetting(
            "breathiness",
            # Translators: Label for the breathiness setting (breath noise in the voice) in NVDA's voice settings
            _("Breathi&ness"),
            availableInSettingsRing=True, defaultVal=50, minStep=1, normalStep=5, largeStep=10,
            # Translators: Label for the breathiness setting in the synth settings ring
            displayName=_("Breathiness")),
        NumericDriverSetting(
            "roughness",
            # Translators: Label for the roughness setting (a smooth to a rasping voice) in NVDA's voice settings
            _("Ro&ughness"),
            availableInSettingsRing=True, defaultVal=50, minStep=1, normalStep=5, largeStep=10,
            # Translators: Label for the roughness setting in the synth settings ring
            displayName=_("Roughness")),
        NumericDriverSetting(
            "brightness",
            # Translators: Label for the brightness setting (a dull to a sharp tone) in NVDA's voice settings
            _("Bri&ghtness"),
            availableInSettingsRing=True, defaultVal=50, minStep=1, normalStep=5, largeStep=10,
            # Translators: Label for the brightness setting in the synth settings ring
            displayName=_("Brightness")),
        NumericDriverSetting(
            "bass",
            # Translators: Label for the bass setting (the low frequencies, below 200 Hz) in NVDA's voice settings
            _("B&ass"),
            availableInSettingsRing=True, defaultVal=50, minStep=1, normalStep=5, largeStep=10,
            # Translators: Label for the bass setting in the synth settings ring
            displayName=_("Bass")),
        NumericDriverSetting(
            "mid",
            # Translators: Label for the midrange setting (the middle frequencies, around 1 kHz) in NVDA's voice settings
            _("Midrange"),
            availableInSettingsRing=True, defaultVal=50, minStep=1, normalStep=5, largeStep=10,
            # Translators: Label for the midrange setting in the synth settings ring
            displayName=_("Midrange")),
        NumericDriverSetting(
            "treble",
            # Translators: Label for the treble setting (the high frequencies, above 4 kHz) in NVDA's voice settings
            _("Treble"),
            availableInSettingsRing=True, defaultVal=50, minStep=1, normalStep=5, largeStep=10,
            # Translators: Label for the treble setting in the synth settings ring
            displayName=_("Treble")),
        BooleanDriverSetting(
            "letterSounds",
            # Translators: Label for the setting that spells letters by their sounds (b, c) instead of their names (be, ce)
            _("Spell letters b&y their sounds"),
            defaultVal=True,
            # Translators: Name of the setting that spells letters by their sounds
            displayName=_("Spell letters by their sounds")),
        BooleanDriverSetting(
            "numbersAsDigits",
            # Translators: Label for the setting that speaks numbers digit by digit (one two three for 123)
            _("Spea&k numbers digit by digit"),
            defaultVal=False,
            # Translators: Name of the setting that speaks numbers digit by digit
            displayName=_("Speak numbers digit by digit")),
        BooleanDriverSetting(
            "voiceTags",
            # Translators: Label for the setting that follows voice tags in the text: a backquote and a code, such as `vs75 for the rate
            _("Back&quote voice tags"),
            defaultVal=False,
            # Translators: Name of the setting that follows voice tags in the text
            displayName=_("Backquote voice tags")),
        NumericDriverSetting(
            "pauseAfterSentence",
            # Translators: Label for the pause after a sentence, in milliseconds
            _("Pause a&fter a sentence (ms)"),
            defaultVal=100, minVal=0, maxVal=2000, minStep=10, normalStep=50, largeStep=200,
            # Translators: Name of the pause after a sentence
            displayName=_("Pause after a sentence")),
        NumericDriverSetting(
            "pauseAfterComma",
            # Translators: Label for the pause after a comma, in milliseconds
            _("Pause after a comma (ms)"),
            defaultVal=100, minVal=0, maxVal=2000, minStep=10, normalStep=50, largeStep=200,
            # Translators: Name of the pause after a comma
            displayName=_("Pause after a comma")),
        NumericDriverSetting(
            "pauseAtNewline",
            # Translators: Label for the pause at a new line, in milliseconds
            _("Pause at a ne&w line (ms)"),
            defaultVal=100, minVal=0, maxVal=2000, minStep=10, normalStep=50, largeStep=200,
            # Translators: Name of the pause at a new line
            displayName=_("Pause at a new line")),
        NumericDriverSetting(
            "pauseBetweenWords",
            # Translators: Label for the pause between words, in milliseconds
            _("Pause between words (ms)"),
            defaultVal=0, minVal=0, maxVal=2000,
            minStep=_WORD_PAUSE_STEP, normalStep=_WORD_PAUSE_STEP, largeStep=50,
            # Translators: Name of the pause between words
            displayName=_("Pause between words")),
        NumericDriverSetting(
            "spellingSpeed",
            # Translators: Label for the spelling speed (lower values add longer pauses between spelled characters)
            _("Spelling speed"),
            defaultVal=50, minStep=1, normalStep=5, largeStep=10,
            # Translators: Name of the spelling speed setting
            displayName=_("Spelling speed")),
    ]


# =============================================================================
# SynthDriver Implementation
# =============================================================================

class SynthDriver(synthDriverHandler.SynthDriver):
    """LaprdusTTS NVDA synthesizer driver."""

    # Driver identification
    name = "laprdus"
    description = "Laprdus"

    # Supported settings - MUST be a tuple
    # Base settings always available, in the order NVDA's voice settings and
    # synth settings ring show them. The language (Croatian, Serbian, Bosnian,
    # Slovenian, Polish, Spanish) is chosen separately from the voice and comes
    # first: the voice list shows the voices of that language, under their names
    # in it.
    _baseSettings = [
        _language_setting(),
        synthDriverHandler.SynthDriver.VoiceSetting(),
        synthDriverHandler.SynthDriver.RateSetting(),
        synthDriverHandler.SynthDriver.RateBoostSetting(),
        synthDriverHandler.SynthDriver.PitchSetting(),
        synthDriverHandler.SynthDriver.InflectionSetting(),
        synthDriverHandler.SynthDriver.VolumeSetting(),
    ]
    # Add custom settings if autoSettingsUtils is available
    _baseSettings.extend(_createCustomSettings())
    # Every setting of the driver, in their order; supportedSettings is the
    # part NVDA shows for the language chosen
    _allSettings = tuple(_baseSettings)

    def _get_supportedSettings(self):
        """The settings NVDA shows, loads and saves (NVDA reads them from the
        instance only, 2019.3 to 2026): every setting, except those of
        _BY_SOUND_SETTINGS while the Language setting is a language spelled
        by the letter names (Polish). NVDA's voice settings panel hides such
        a setting's control when the language changes and shows it again
        (updateDriverSettings, called by _refreshVoicePanels); its value is
        loaded and saved all the same (loadSettings, saveSettings), and its
        spec registered (getConfigSpec)."""
        language = getattr(self, "_language", None)
        if not language or _spells_by_sound(language):
            return self._allSettings
        return tuple(setting for setting in self._allSettings if _setting_id(setting) not in _BY_SOUND_SETTINGS)

    def _hasSetting(self, setting_id):
        """Whether the driver has a setting, shown in this language or not."""
        return any(_setting_id(setting) == setting_id for setting in self._allSettings)

    def _bySoundSettings(self):
        return [setting for setting in self._allSettings if _setting_id(setting) in _BY_SOUND_SETTINGS]

    def getConfigSpec(self):
        """The spec of every setting, also of one not shown in this language,
        which NVDA's initSettings registers: a switch saved while Croatian was
        chosen is read as a boolean while Polish is."""
        return self._getConfigSpecForSettings(self._allSettings)

    def saveSettings(self):
        """NVDA's saving of the settings shown, and of those not shown in this
        language: the switch set in Croatian is kept when the panel's
        language is changed to Polish before OK."""
        super(SynthDriver, self).saveSettings()
        supported = set(_setting_id(setting) for setting in self.supportedSettings)
        hidden = [setting for setting in self._bySoundSettings() if _setting_id(setting) not in supported]
        if hidden:
            try:
                self._saveSpecificSettings(self, hidden)
            except Exception:
                log.debugWarning("LaprdusTTS: could not save the settings not shown", exc_info=True)

    # Supported speech commands - use set literal. LangChangeCommand
    # (NVDA's automatic language switching) switches among Croatian,
    # Serbian, Bosnian, Slovenian, Polish and Spanish for the text that follows
    # it; other languages fall back to the Language setting. The voice never
    # changes: in a language it does not speak (Josip in Slovenian, Polish or
    # Spanish) the engine has Zvonko speak that text.
    # PitchCommand makes NVDA send its capital pitch change (the "Capital
    # pitch change percentage" of the voice settings) around a spelled
    # capital letter; without it NVDA sets that change to zero for this
    # synthesizer and capitals sound like small letters.
    supportedCommands = {
        IndexCommand,
        CharacterModeCommand,
        BreakCommand,
        LangChangeCommand,
        PitchCommand,
        RateCommand,
        VolumeCommand,
    } - {None}  # Remove None if any imports failed

    # Supported notifications - MUST include both per NVDA docs
    supportedNotifications = {synthIndexReached, synthDoneSpeaking}

    @classmethod
    def check(cls):
        """Check if the driver is available."""
        # Temporarily simplified to isolate discovery issues
        return True

    def __init__(self):
        """Initialize the synthesizer."""
        super(SynthDriver, self).__init__()

        _debug_log("=== LaprdusTTS Initializing ===")
        log.debug("LaprdusTTS: Initializing...")

        # Import here to avoid issues during check()
        from . import _laprdus
        self._laprdus = _laprdus

        # Create the engine
        self._engine = _laprdus.LaprdusEngine()

        # The text keeps its dates and the periods between its digits
        # through NVDA's symbol processing by the add-on's global plugin
        # (globalPlugins/laprdus/_speechFilter.py), which does the same for
        # the Laprdus SAPI5 voices.

        # Audio player - import nvwave here
        import nvwave
        self._nvwave = nvwave
        self._player = None

        # Threading
        self._speakQueue = Queue.Queue()
        self._speakThread = None
        self._isSpeaking = False
        self._shouldStop = threading.Event()
        self._spellingDone = threading.Event()  # Signaled when spelling item completes
        # The silence owed after the last spelled character (ms) and when
        # its audio ended: see _feedPendingPause
        self._pendingPauseMs = 0
        self._pendingPauseAt = 0.0
        # Bumped by cancel(). Every queued item carries the count of the
        # moment it was queued; the speech thread drops an item whose count
        # is no longer the current one, wherever it has got to with it. (An
        # item the thread had already taken off the queue used to be played
        # to its end when cancel() came while it was still being
        # synthesized: there was nothing in the player to stop yet.)
        self._cancelCount = 0
        self._speakLock = threading.Lock()  # Protects _isSpeaking state
        self._playerLock = threading.Lock()  # Protects _player and _syncPlayer access
        # The engine is not thread safe: the speech thread holds this lock
        # while it works on an item, and a setting NVDA changes meanwhile on
        # its own thread waits in _pendingEngineCalls (see _onEngine)
        self._engineLock = threading.Lock()
        self._pendingLock = threading.Lock()
        self._pendingEngineCalls = []

        # Voice settings (NVDA scale 0-100)
        self._rate = 50
        self._pitch = 50
        self._volume = 100
        self._inflection = 50
        self._rateBoost = False

        # Laprdus rate and pitch from settings.json: the voice's normal,
        # which NVDA's sliders scale
        self._laprdusSpeed = 1.0
        self._laprdusPitch = 1.0
        self._laprdusVolume = 1.0  # used when the Laprdus volume is forced

        # Force flags - when True, Laprdus config values override NVDA sliders
        self._forceSpeed = False
        self._forcePitch = False
        self._forceVolume = False

        # Config file change detection: when settings.json and every user
        # dictionary (user.json ... accents_sl.json) were last changed, as
        # the engine read them (_configFileTimes)
        self._settingsMtime = 0  # Last modification time of settings.json
        self._userFileTimes = {}

        # Voice selection
        self._voice = _default_voice()
        # The voice lists, one per language (the voices of a language under
        # their names in it), and whether NVDA is loading the settings
        self._voicesByLanguage = {}
        self._loadingSettings = False

        # Voice quality: NVDA's own settings (NVDA restores the saved values
        # through loadSettings after __init__); 50 is the voice as it is
        self._headSize = 50
        self._breathiness = 50
        self._roughness = 50
        self._brightness = 50
        # Bass, midrange and treble, the volume boost and the reading
        # settings: NVDA's own too (since 2026-12-01, the midrange
        # 2026-12-02), taken once from settings.json
        self._bass = 50
        self._mid = 50
        self._treble = 50
        self._volumeBoostLevel = _VOLUME_BOOST_OFF
        self._letterSounds = True
        self._numbersAsDigits = False
        self._pauseAfterSentence = 100
        self._pauseAfterComma = 100
        self._pauseAtNewline = 100
        self._pauseBetweenWords = 0
        self._voiceTags = False
        self._spellingSpeed = 50

        # Language selection: the Language setting (NVDA restores the saved
        # one through loadSettings after __init__) and the language the
        # engine speaks at the moment, which a LangChangeCommand may move
        # away from the setting for part of an utterance
        self._language = _default_language()
        self._engineLanguage = None
        self._availableLanguages = None  # Cached language dict

        # Current playback sample rate (for rate changes)
        self._currentSampleRate = SAMPLE_RATE

        # Initialize with default voice and language
        self._engine.set_voice(self._voice)
        self._applyLanguage(self._language)

        # Apply voice character pitch (Issue 2: voice derivatives)
        # set_pitch(1.0) triggers effective_pitch = voice_base_pitch * 1.0
        self._engine.set_pitch(1.0)

        # The bundled dictionaries, with the files of single languages
        # (internal_sl.json, emoji_sl.json)
        self._engine.load_bundled_dictionaries()

        # Apply initial settings
        self._applySettings()

        # Load shared settings from settings.json (written by laprdgui.exe)
        # This also loads user dictionaries if enabled. The files' times are
        # taken first: one changed meanwhile is read again before speaking.
        self._userFileTimes = self._configFileTimes()
        self._loadSharedSettings()

        # Start background speech thread
        self._startSpeakThread()

        # Before NVDA loads the voice's dictionary (initSettings and
        # loadSettings come after __init__)
        self._copyOldVoiceDictionaries()

        log.debug("LaprdusTTS: Initialized successfully")

    def _startSpeakThread(self):
        """Start the background speech thread."""
        self._shouldStop.clear()
        self._speakThread = threading.Thread(target=self._speakThreadFunc)
        self._speakThread.daemon = True
        self._speakThread.start()

    def _speakThreadFunc(self):
        """Background thread for speech processing."""
        while not self._shouldStop.is_set():
            try:
                item = self._speakQueue.get(timeout=0.1)
            except Queue.Empty:
                continue

            if item is None:
                # Poison pill - exit thread
                break

            while True:
                with self._engineLock:
                    self._runPendingEngineCalls()
                    if item is not None:
                        (text, index, useSpelledSynthesis, isSpellingItem, breakMs, lang, prosody,
                         generation, continues) = item
                        item = None
                        self._synthesizeAndPlay(text, index, useSpelledSynthesis, isSpellingItem,
                                                breakMs, lang, prosody, generation, continues)
                        self._runPendingEngineCalls()
                # A call queued while the lock was being released
                with self._pendingLock:
                    if not self._pendingEngineCalls:
                        break

    def _onEngine(self, call):
        """Run call(), which changes the engine, without racing a synthesis.

        NVDA changes settings on its own thread (the settings ring while
        speech goes on, the voice combo), and the engine must not be changed
        while the speech thread synthesizes with it: a voice change in the
        middle of a synthesis replaced the voice under it. When the speech
        thread is busy the call waits and the thread makes it when its item
        is done, before the next one; otherwise it is made at once.
        """
        if self._engineLock.acquire(False):
            try:
                self._runPendingEngineCalls()
                call()
                # A call that asked for another one meanwhile
                self._runPendingEngineCalls()
            finally:
                self._engineLock.release()
            return
        with self._pendingLock:
            self._pendingEngineCalls.append(call)
        # The speech thread may have finished in between
        if self._engineLock.acquire(False):
            try:
                self._runPendingEngineCalls()
            finally:
                self._engineLock.release()

    def _runPendingEngineCalls(self):
        """Make the engine calls that waited for a synthesis to end. Called
        with _engineLock held."""
        while True:
            with self._pendingLock:
                if not self._pendingEngineCalls:
                    return
                call = self._pendingEngineCalls.pop(0)
            try:
                call()
            except Exception as e:
                log.error("LaprdusTTS: a deferred setting failed: %s" % str(e))

    def _stale(self, generation):
        """True for an item queued before the last cancel() (or when the
        driver is closing): nothing more of it may be played or reported."""
        return generation != self._cancelCount or self._shouldStop.is_set()

    def _queueItem(self, text, index, spelled=False, isSpelling=False, breakMs=0, lang=None,
                   prosody=None, continues=False):
        """Queue one item for the speech thread: text to speak (spelled when
        `spelled`), or, with breakMs > 0, silence of that length (NVDA's
        BreakCommand). `lang` is the language ("hr", "sr", "bs", "sl", "pl") a
        LangChangeCommand asked for, or None for the Language setting.
        `prosody` holds the changes the PitchCommand, RateCommand and
        VolumeCommand in force for this text ask for ({"pitch": (offset,
        multiplier), ...}), or None for the sliders as they are. `continues`
        says that the text goes on the utterance of the texts queued before
        it, so that what their voice tags set still holds."""
        self._speakQueue.put((text, index, spelled, isSpelling, breakMs, lang, prosody,
                              self._cancelCount, continues))

    def _applyLanguage(self, lang):
        """Make the engine speak `lang` ("hr", "sr", "bs", "sl" or "pl"; None for the
        Language setting), unless it already does.

        Called from the speech thread before every synthesis and from the
        setters when the voice or the Language setting changes.
        """
        if not self._engine:
            return
        lang = lang or self._language
        if lang == self._engineLanguage:
            return
        if self._engine.set_language(lang):
            self._engineLanguage = lang
            _debug_log("engine language: %s" % lang)
        else:
            log.warning("LaprdusTTS: engine refused language %r" % (lang,))

    @staticmethod
    def _outputDevice():
        """The output device chosen in NVDA, as an argument of WavePlayer, which
        without it plays on the system's own: whoever has NVDA in the
        headphones heard Laprdus from the speakers (ISSUES.md I-285). NVDA
        2025.1 and later keep it in the audio section, the versions before in
        the speech section; when it changes, NVDA starts the synthesizer anew."""
        import config

        for section in ("audio", "speech"):
            try:
                return {"outputDevice": config.conf[section]["outputDevice"]}
            except Exception:
                pass
        return {}

    def _getPlayer(self, sample_rate, bits_per_sample, channels):
        """Return the audio player, recreated when the format changes.

        Only the lock is held during creation, not during playback (which
        blocks), so cancel() can interrupt.
        """
        with self._playerLock:
            if self._player is None or self._currentSampleRate != sample_rate:
                if self._player is not None:
                    try:
                        self._player.close()
                    except Exception:
                        pass
                self._player = self._nvwave.WavePlayer(
                    channels=channels,
                    samplesPerSec=sample_rate,
                    bitsPerSample=bits_per_sample,
                    **self._outputDevice()
                )
                self._currentSampleRate = sample_rate
            return self._player

    def _feed(self, player, data, generation):
        """Play samples; False when the utterance was cancelled.

        A stop that comes just before feed() begins does not reach it: what is
        fed plays then, so the player is stopped again behind it (ISSUES.md
        I-286). feed() returns when what is left has room in the player's
        buffer, and most of a long clause has been heard by then. That matters
        where feed() waits before it begins, 150 ms while NVDA turns the sound
        of other programs down (audio ducking): there the first clause goes in
        two pieces, FIRST_PIECE and the rest."""
        if self._stale(generation):
            return False
        player.feed(data)
        if self._stale(generation):
            self._stopPlayers()
            return False
        return True

    @staticmethod
    def _ducksAudio():
        """Whether NVDA turns the sound of other programs down while it speaks."""
        import config

        try:
            return int(config.conf["audio"]["audioDuckingMode"]) > 0
        except Exception:
            return False

    def _feedSilence(self, player, ms, generation):
        """Feed ms of silence (16-bit mono at the player's rate)."""
        frames = int(self._currentSampleRate * ms / 1000)
        if frames > 0:
            self._feed(player, b"\x00" * (frames * 2 * CHANNELS), generation)

    def _feedPendingPause(self, player, generation):
        """Play what is left of the pause owed after the last spelled character.

        The engine leaves the silence after a spelled character out
        (synthesize_spelled with final_pause=False) and reports its length;
        the driver owes it to whatever is spoken next, less the real time
        that has already passed in silence, so spelling a word keeps its
        cadence. A break from NVDA cancels the debt instead: see
        _synthesizeAndPlay.
        """
        ms = self._pendingPauseMs
        self._pendingPauseMs = 0
        if ms <= 0:
            return
        remaining = int(ms - (time.monotonic() - self._pendingPauseAt) * 1000.0)
        if remaining > 0:
            _debug_log("pending spelling pause: %d ms of %d" % (remaining, ms))
            self._feedSilence(player, remaining, generation)

    def _finishItem(self, isSpellingItem, generation):
        """The end of an item: unblock speakCharacter(), and report that
        speech is done when nothing else is queued. An item that cancel()
        cut off reports nothing."""
        if isSpellingItem:
            self._spellingDone.set()
        if self._stale(generation):
            return
        # Immediate synthDoneSpeaking (like other synthesizers)
        # Say All is driven by synthIndexReached, not synthDoneSpeaking
        with self._speakLock:
            if self._speakQueue.empty():
                self._isSpeaking = False
                do_notify_done = True
            else:
                do_notify_done = False
        if do_notify_done:
            synthDriverHandler.synthDoneSpeaking.notify(synth=self)

    def _synthesizeAndPlay(self, text, index, useSpelledSynthesis=False, isSpellingItem=False,
                           breakMs=0, lang=None, prosody=None, generation=None, continues=False):
        """Synthesize and play audio in the background thread.

        IMPORTANT for Say All: The synthIndexReached notification must be sent
        BEFORE audio playback completes so NVDA can prepare the next segment.
        This allows continuous reading without gaps.

        Text is synthesized clause by clause and each clause is played as
        soon as it is rendered, so a long item starts speaking after its
        first clause. `generation` is the cancel count of the moment the item
        was queued: after a cancel() the item is stale, and it is dropped at
        the next look (before the synthesis, between clauses, before
        anything is played or reported); the engine is told to stop
        rendering it too.

        A spelled character is played without the silence the engine would
        put after it; that silence is owed to the next item
        (_feedPendingPause). A break item (NVDA's BreakCommand, breakMs > 0)
        is silence of its own length and cancels the debt: NVDA's delayed
        character descriptions send a one-second break between a character
        and its description, and that delay alone must set the gap, whatever
        the Laprdus spelling speed.

        `lang` is the language a LangChangeCommand chose for this text
        ("hr", "sr", "bs", "sl", "pl"), or None for the Language setting; the engine is
        switched to it here, in the speech thread, just before synthesis.
        `prosody` holds the pitch, rate and volume changes NVDA's prosody
        commands ask for this text (a capital letter is spelled with the
        pitch raised by the capital pitch change), applied here the same way.
        `continues`: the text goes on the utterance of the one before.
        """
        if generation is None:
            generation = self._cancelCount
        if self._stale(generation):
            if isSpellingItem:
                self._spellingDone.set()
            return

        # Check if config files changed and reload if needed
        try:
            self._checkConfigChanged()
        except Exception as e:
            _debug_log("_synthesizeAndPlay: config check error: %s" % str(e))
            log.warning("LaprdusTTS: could not reload the changed settings: %s" % str(e))

        if self._stale(generation):
            if isSpellingItem:
                self._spellingDone.set()
            return

        self._isSpeaking = True

        if breakMs > 0:
            self._pendingPauseMs = 0
            try:
                # The words around it are this far apart, whatever the
                # pause between words
                self._engine.note_host_pause()
                player = self._getPlayer(self._currentSampleRate, BITS_PER_SAMPLE, CHANNELS)
                _debug_log("break: %d ms" % breakMs)
                self._feedSilence(player, breakMs, generation)
                player.idle()
            except Exception as e:
                log.error("LaprdusTTS: Break playback error: %s" % str(e))
            # Falls through to the index and done handling of an empty item

        # Handle empty/whitespace-only text (e.g., orphaned trailing IndexCommand)
        # Just report the index and done - no synthesis needed
        if not text or not text.strip():
            if index is not None and not self._stale(generation):
                _debug_log("synthIndexReached for empty text, index=%s" % index)
                synthDriverHandler.synthIndexReached.notify(synth=self, index=index)
            self._finishItem(isSpellingItem, generation)
            return

        # Check if text is a single character - always use spelled synthesis for single chars
        stripped_text = text.strip()
        is_single_char = len(stripped_text) == 1

        # CRITICAL for Say All: the index is reported BEFORE the audio is
        # played, so NVDA can prepare the next segment while this one plays;
        # once, and never for an item that was cancelled
        reported = []

        def reportIndex():
            if index is not None and not reported and not self._stale(generation):
                reported.append(True)
                _debug_log("synthIndexReached notified BEFORE playback, index=%s" % index)
                synthDriverHandler.synthIndexReached.notify(synth=self, index=index)

        try:

            log.debug("LaprdusTTS: Synthesizing text='%s' spelled=%s single_char=%s" % (
                text[:50], useSpelledSynthesis, is_single_char))

            # The language of this text: the LangChangeCommand's or the setting's
            self._applyLanguage(lang)
            # Its pitch, rate and volume: the sliders, changed as NVDA's
            # prosody commands for this text ask (the capital pitch change)
            self._applyProsody(prosody)
            # Use spelled synthesis for single characters or when explicitly requested
            if is_single_char or useSpelledSynthesis:
                # For single characters, use the stripped text
                synth_text = stripped_text if is_single_char else text
                result = self._engine.synthesize_spelled(synth_text, final_pause=False)
                if result is None:
                    log.debug("LaprdusTTS: Synthesis returned None for: %s" % text[:50])
                elif not self._stale(generation):
                    samples, sample_rate, bits_per_sample, channels, owedPauseMs = result
                    # Use actual sample rate from synthesis - rate control is handled by
                    # the engine via set_speed() (durations), not by playback sample rate
                    player = self._getPlayer(sample_rate, bits_per_sample, channels)
                    reportIndex()
                    # Play audio (outside the player lock so cancel() can
                    # interrupt), after the pause still owed from the last
                    # spelled character
                    self._feedPendingPause(player, generation)
                    if self._feed(player, samples, generation):
                        player.idle()
                        # The silence after a spelled character is owed to the
                        # next item, unless cancel() cut this one off
                        if owedPauseMs > 0 and not self._stale(generation):
                            self._pendingPauseMs = owedPauseMs
                            self._pendingPauseAt = time.monotonic()
            else:
                player = self._getPlayer(SAMPLE_RATE, BITS_PER_SAMPLE, CHANNELS)
                started = []

                def onAudio(data):
                    """One clause from the engine; true stops the synthesis."""
                    if self._stale(generation):
                        return True
                    if not started:
                        started.append(True)
                        reportIndex()
                        self._feedPendingPause(player, generation)
                        if len(data) > FIRST_PIECE and self._ducksAudio():
                            if not self._feed(player, data[:FIRST_PIECE], generation):
                                return True
                            data = data[FIRST_PIECE:]
                    return not self._feed(player, data, generation)

                done = self._engine.synthesize_streaming(text, onAudio, continues=continues)
                if done is None:
                    log.debug("LaprdusTTS: Synthesis returned None for: %s" % text[:50])
                if started and not self._stale(generation):
                    player.idle()

            # Nothing was played (no audio, or the synthesis failed): the
            # index is still reported
            reportIndex()

        except Exception as e:
            log.error("LaprdusTTS: Synthesis error: %s" % str(e))
        finally:
            self._finishItem(isSpellingItem, generation)

    def speak(self, speechSequence):
        """
        Speak the given speech sequence.

        Processes the sequence in a single pass, tracking CharacterModeCommand
        state per-item. Only single characters in CharacterMode blocks use
        spelled synthesis; multi-character text always uses normal synthesis.

        Args:
            speechSequence: List of text strings and speech commands
        """
        # Debug: Log the speech sequence to file
        _debug_log("speak() called with %d items" % len(speechSequence))
        for i, item in enumerate(speechSequence):
            if isinstance(item, string_types):
                _debug_log("  [%d] Text: '%s'" % (i, item[:50] if len(item) > 50 else item))
            elif CharacterModeCommand is not None and isinstance(item, CharacterModeCommand):
                _debug_log("  [%d] CharacterModeCommand(state=%s)" % (i, item.state))
            elif IndexCommand is not None and isinstance(item, IndexCommand):
                _debug_log("  [%d] IndexCommand(index=%s)" % (i, item.index))
            elif BreakCommand is not None and isinstance(item, BreakCommand):
                _debug_log("  [%d] BreakCommand(time=%s)" % (i, item.time))
            elif LangChangeCommand is not None and isinstance(item, LangChangeCommand):
                _debug_log("  [%d] LangChangeCommand(lang=%s)" % (i, item.lang))
            elif _prosody_setting(item):
                _debug_log("  [%d] %s(%s)" % (i, type(item).__name__,
                                               "default" if _prosody_change(item) is None
                                               else "offset=%s, multiplier=%s" % _prosody_change(item)))
            else:
                _debug_log("  [%d] Unknown: %s" % (i, type(item).__name__))

        # Unified single-pass processing of the speech sequence
        # Tracks CharacterModeCommand state to correctly handle spelling vs normal speech
        state = {
            "char_mode": False,
            "pendingIndex": None,  # Index that will be associated with the NEXT text
            # Language of the text from here on: None is the Language
            # setting; a LangChangeCommand for one of the engine's languages
            # sets it for the rest of the utterance (the next utterance
            # starts from the setting again), one for any other language,
            # or with None, returns to the setting, as the synthesizer B driver does
            "lang": None,
            # Whether a text of this utterance is queued already: the later
            # ones go on it
            "continues": False,
        }
        textParts = []
        # The prosody changes in force: setting -> (offset, multiplier).
        # NVDA sends PitchCommand(offset=capPitchChange) before a spelled
        # capital letter and PitchCommand() after it, and repeats the
        # changes still in force at the start of every sequence it pushes,
        # so each speak() call starts from the sliders.
        prosody = {}

        def prosodyItem():
            return dict(prosody) if prosody else None

        def flush():
            """Queue the text accumulated so far with the pending index."""
            if textParts:
                text = " ".join(textParts)
                if text.strip():
                    self._queueItem(text, state["pendingIndex"], lang=state["lang"],
                                    prosody=prosodyItem(), continues=state["continues"])
                    state["pendingIndex"] = None
                    # One character is spelled, which begins no utterance in
                    # the engine: the next text would go on the one before
                    # this, with its voice tags
                    state["continues"] = state["continues"] or len(text.strip()) > 1
                del textParts[:]

        for item in speechSequence:
            if CharacterModeCommand is not None and isinstance(item, CharacterModeCommand):
                # Flush accumulated text before mode change
                flush()
                state["char_mode"] = item.state
                _debug_log("CharacterMode changed to %s" % item.state)

            elif isinstance(item, string_types):
                if state["char_mode"]:
                    # In character mode: spell single chars, speak multi-char normally
                    stripped = item.strip()
                    if stripped:
                        if len(stripped) == 1:
                            _debug_log("Queue char-mode single char: '%s'" % stripped)
                            self._queueItem(stripped, state["pendingIndex"], spelled=True,
                                            lang=state["lang"], prosody=prosodyItem())
                        else:
                            _debug_log("Queue char-mode multi-char: '%s'" % stripped[:50])
                            self._queueItem(stripped, state["pendingIndex"],
                                            lang=state["lang"], prosody=prosodyItem(),
                                            continues=state["continues"])
                            state["continues"] = True
                        state["pendingIndex"] = None
                else:
                    textParts.append(item)

            elif LangChangeCommand is not None and isinstance(item, LangChangeCommand):
                # The text so far keeps its language; what follows gets the
                # new one. The voice does not change.
                flush()
                state["lang"] = _language_from_tag(item.lang, self._chosenEnglish())
                _debug_log("Language changed to %s (requested %s)" % (
                    state["lang"] or "setting (%s)" % self._language, item.lang))

            elif _prosody_setting(item):
                # The text so far keeps its pitch, rate and volume; what
                # follows gets the change, until the command that returns
                # to the default
                flush()
                setting = _prosody_setting(item)
                change = _prosody_change(item)
                if change is None:
                    prosody.pop(setting, None)
                else:
                    prosody[setting] = change
                _debug_log("Prosody %s: %s" % (setting, change if change else "default"))

            elif IndexCommand is not None and isinstance(item, IndexCommand):
                # Flush any accumulated text with the pending index
                flush()
                # Report orphaned pending index (consecutive IndexCommands)
                # NVDA tracks every index in _indexesSpeaking; unreported ones
                # make _synthStillSpeaking() return True, blocking Say All
                if state["pendingIndex"] is not None:
                    self._queueItem("", state["pendingIndex"])
                # Store this index for the NEXT text segment
                state["pendingIndex"] = item.index
                _debug_log("IndexCommand: pendingIndex=%s" % item.index)

            elif BreakCommand is not None and isinstance(item, BreakCommand):
                # Silence of the given length after the text so far. NVDA's
                # delayed character descriptions send one, of a second,
                # before the description that follows a spelled character.
                flush()
                if item.time > 0:
                    self._queueItem("", None, breakMs=int(item.time))

        # Flush remaining text with the last pending index
        flush()
        pendingIndex = state["pendingIndex"]

        # Handle orphaned trailing index - CRITICAL for Say All
        # NVDA's speech manager adds IndexCommand at end of every utterance
        # via _ensureEndUtterance() and tracks it in _indexesSpeaking.
        # If we don't report it, _synthStillSpeaking() stays True
        # and no new speech is ever pushed to the synth.
        if pendingIndex is not None:
            self._queueItem("", pendingIndex)

    def cancel(self):
        """Cancel current speech."""
        _debug_log("cancel() called, queue size=%d" % self._speakQueue.qsize())

        # Signal spelling completion to unblock any waiting speak() call
        self._spellingDone.set()

        # Playback cut off here owes no pause to what comes next
        self._cancelCount += 1
        self._pendingPauseMs = 0

        # Clear the queue
        while not self._speakQueue.empty():
            try:
                self._speakQueue.get_nowait()
            except Queue.Empty:
                break

        # Cancel engine synthesis
        if self._engine:
            self._engine.cancel()

        self._stopPlayers()

        with self._speakLock:
            self._isSpeaking = False

    def _stopPlayers(self):
        """Stop both players (with lock to prevent race with background thread)"""
        with self._playerLock:
            if self._player:
                self._player.stop()

            if hasattr(self, '_syncPlayer') and self._syncPlayer:
                self._syncPlayer.stop()

    def speakCharacter(self, character):
        """
        Speak a single character using the spelling dictionary.

        This method is called by NVDA when spelling out text character by character.
        It uses the spelling dictionary to pronounce characters correctly in Croatian.

        Note: This method blocks until the character has been spoken, which is
        required by NVDA's spelling mode contract.

        Args:
            character: A single character string to speak
        """
        log.debug("LaprdusTTS: speakCharacter() called with '%s'" % character)

        # Clear the event before queuing
        self._spellingDone.clear()

        # Queue the character for spelled synthesis with isSpellingItem=True
        self._queueItem(character, None, spelled=True, isSpelling=True)

        # Wait for completion (blocks as required by NVDA contract)
        self._spellingDone.wait(timeout=2.0)

    def pause(self, switch):
        """
        Pause or resume speech.

        Args:
            switch: True to pause, False to resume
        """
        with self._playerLock:
            if self._player:
                self._player.pause(switch)

    def _endSpeechThread(self):
        """End the speech thread wherever it is; False when it has not ended
        after a second.

        It may be in the engine or in the player's feed(), which returns only
        when there is room for more audio: at a slow rate that is seconds.
        Both are stopped again and again: a stop that comes just before the
        thread starts a clause, or feeds one, does not reach it, and NVDA
        gives only one before it closes a synthesizer. The player's own stop()
        can take longer with an audio device that has died: in NVDA up to
        2020.3 it waits for the device, as close() did here before.
        """
        self._shouldStop.set()
        self._cancelCount += 1
        self._speakQueue.put(None)  # Poison pill
        thread = self._speakThread
        deadline = time.monotonic() + 1.0
        while thread and thread.is_alive() and time.monotonic() < deadline:
            if self._engine:
                self._engine.cancel()
            try:
                self._stopPlayers()
            except Exception as e:
                log.debugWarning("LaprdusTTS: could not stop the player: %s" % str(e))
            thread.join(timeout=0.02)
        return not (thread and thread.is_alive())

    def terminate(self):
        """Clean up resources."""
        log.debug("LaprdusTTS: Terminating...")

        # Stop speech thread, and the synthesis it may be in the middle of
        threadEnded = self._endSpeechThread()

        # Clean up players (with lock to prevent race with background thread)
        with self._playerLock:
            if self._player:
                try:
                    self._player.close()
                except Exception:
                    pass
                self._player = None

            if hasattr(self, '_syncPlayer') and self._syncPlayer:
                try:
                    self._syncPlayer.close()
                except Exception:
                    pass
                self._syncPlayer = None

        # Clean up engine. Never while the thread is inside it: its call
        # would go on in freed memory and take NVDA down (until 2026-12-24 the
        # engine was destroyed whether the thread had ended or not). The
        # thread holds the driver and the driver the engine, which destroys
        # itself when both are done with it.
        if self._engine and threadEnded:
            self._engine.destroy()
            self._engine = None
        elif self._engine:
            log.debugWarning("LaprdusTTS: the speech thread is still busy, the engine is left to it")

        log.debug("LaprdusTTS: Terminated")

    def _applySettings(self):
        """Apply current voice settings to the engine."""
        if self._engine:
            # Apply voice character pitch (base_pitch for derived voices)
            # set_pitch(1.0) → effective_pitch = voice_base_pitch * 1.0
            # This ensures derived voices (Detence, Baba, Đedo) sound correct
            self._engine.set_pitch(1.0)
            self._applyVolume()
            self._applyPitch()
            self._applyRate()
            self._applyInflection()
            self._applyVoiceQuality()
            self._applyReading()

    def _applyVoiceQuality(self):
        """Hand NVDA's head size, breathiness, roughness and brightness to
        the engine (after a voice change too: every voice takes them)."""
        if self._engine:
            self._engine.set_head_size(self._headSize)
            self._engine.set_breathiness(self._breathiness)
            self._engine.set_roughness(self._roughness)
            self._engine.set_brightness(self._brightness)
            self._engine.set_bass(self._bass)
            self._engine.set_mid(self._mid)
            self._engine.set_treble(self._treble)

    def _applyReading(self):
        """Hand NVDA's volume boost and reading settings to the engine: the
        letters by their sounds or names, numbers whole or digit by digit,
        the voice tags, the sentence, comma and newline pauses, the pause
        between words and the spelling speed."""
        if self._engine:
            self._engine.set_volume_boost(self._volumeBoostLevel)
            self._engine.set_spelling_mode(self._letterSounds)
            self._engine.set_number_mode(1 if self._numbersAsDigits else 0)
            self._engine.set_sentence_pause(self._pauseAfterSentence)
            self._engine.set_comma_pause(self._pauseAfterComma)
            self._engine.set_newline_pause(self._pauseAtNewline)
            self._engine.set_word_pause(self._pauseBetweenWords)
            self._engine.set_voice_tags(self._voiceTags)
            self._engine.set_spelling_speed(self._spellingSpeed)

    def _applyProsody(self, prosody):
        """Apply the pitch, rate and volume for one queued item: the sliders,
        changed as the item's prosody commands ask (`prosody` maps "pitch",
        "rate", "volume" to (offset, multiplier); None or an empty dict is
        the sliders alone). Called in the speech thread before every
        synthesis, so the item after a raised capital letter comes back down.
        """
        prosody = prosody or {}
        self._applyPitch(prosody.get("pitch"))
        self._applyRate(prosody.get("rate"))
        self._applyVolume(prosody.get("volume"))

    def _applyRate(self, change=None):
        """Apply the speech rate (segment durations, the pitch stays).

        The Laprdus rate from settings.json is the voice's normal and NVDA's
        rate slider (50 = 1.0x) scales it, and rate boost multiplies the
        result by RATE_BOOST; a forced Laprdus rate ignores both. `change`
        is a RateCommand's (offset, multiplier) on the slider's scale: with
        a forced rate it applies to the slider's middle, so the command
        still has its relative effect.
        """
        if not self._engine:
            return
        value = 50 if self._forceSpeed else self._rate
        value = _apply_prosody_change(value, change)
        speed = self._laprdusSpeed * _nvda_to_rate_factor(value)
        boost = RATE_BOOST if self._rateBoost and not self._forceSpeed else 1.0
        self._engine.set_speed(speed)
        self._engine.set_acceleration(boost)

    def _applyPitch(self, change=None):
        """Apply the user pitch (formant-preserving, no chipmunk effect).

        The Laprdus pitch from settings.json scaled by NVDA's pitch slider
        (50 = 1.0x), or the Laprdus pitch alone when forced. The voice
        character pitch of the derived voices is separate (set_pitch).
        `change` is a PitchCommand's (offset, multiplier) on the slider's
        scale, NVDA's capital pitch change above all: it raises the slider
        value (or the middle of the scale when the Laprdus pitch is forced)
        for the capital letter, so a change of 30 at the default slider
        position gives 80, about 1.6 times the pitch.
        """
        if not self._engine:
            return
        value = 50 if self._forcePitch else self._pitch
        value = _apply_prosody_change(value, change)
        pitch = self._laprdusPitch * _nvda_to_laprdus_pitch(value)
        self._engine.set_user_pitch(pitch)

    def _applyVolume(self, change=None):
        """Apply the volume: NVDA's slider, or the Laprdus volume from
        settings.json alone when forced; `change` is a VolumeCommand's
        (offset, multiplier) on the slider's scale."""
        if not self._engine:
            return
        value = 100 if self._forceVolume else self._volume
        value = _apply_prosody_change(value, change)
        volume = _nvda_to_laprdus_volume(value)
        if self._forceVolume:
            volume *= self._laprdusVolume
        self._engine.set_volume(volume)

    def _applyInflection(self):
        """Apply the inflection level (size of the pitch movements).

        NVDA's inflection slider alone sets it (50 = the measured movements,
        0 = monotone); speech.inflection_level from settings.json is not
        used under NVDA.
        """
        if not self._engine:
            return
        self._engine.set_inflection_level(_nvda_to_inflection_level(self._inflection))

    def _loadSharedSettings(self):
        """Load settings from shared settings.json (written by laprdgui.exe).

        This allows the NVDA addon to use the same configuration as SAPI5,
        providing a unified settings experience via the GUI configurator.

        Settings loaded from settings.json structure:
        - speech.speed, speech.pitch, speech.volume (with force flags)
        - speech.emoji: whether to convert emoji to text
        - pauses.spelling
        - force.speed, force.pitch, force.volume: override NVDA slider values
        - dictionaries.user_enabled: whether to load user dictionaries

        The volume boost, the spelling mode and speed, the number mode and
        the sentence, comma and newline pauses are NVDA's own settings since
        2026-12-01, taken from this file once (_seedSettingsOnce), and the
        voice quality, bass, midrange and treble always were; their keys are read here
        only by an NVDA without autoSettingsUtils.

        Without a settings.json, or with one that is not JSON, the defaults
        apply, with the user's dictionaries on: what the engine and the
        SAPI5 voices do then (UserConfig::load_settings in
        src/common/config.rs). Until 2026-12-15 nothing was loaded then,
        the user's dictionaries included.

        A value of the wrong kind ("speed": "fast") reads as its default
        and costs no other setting (_number; I-66), again as in the engine;
        so does a switch that is neither on nor off (_switch; I-73).
        """
        settings = self._readSettingsFile()
        if settings is None:
            settings = {}

        def part(name):
            # A section that is not an object counts as missing, as in the
            # engine (UserSettings::parse)
            value = settings.get(name)
            return value if isinstance(value, dict) else {}

        try:
            # Extract sections
            speech = part('speech')
            pauses = part('pauses')
            force = part('force')

            # Apply force flags - when enabled, Laprdus config values override NVDA sliders
            self._forceSpeed = _switch(force.get('speed'), False)
            self._forcePitch = _switch(force.get('pitch'), False)
            self._forceVolume = _switch(force.get('volume'), False)
            _debug_log("_loadSharedSettings: force speed=%s pitch=%s volume=%s" % (
                self._forceSpeed, self._forcePitch, self._forceVolume))

            # The Laprdus rate and pitch: NVDA's sliders scale them, or
            # with force on they are used as they are
            self._laprdusSpeed = _number(speech.get('speed'), 1.0)
            self._laprdusPitch = _number(speech.get('pitch'), 1.0)
            # A settings.json of version 1.0 (no inflection_level yet): its
            # speed and pitch were ignored unless forced, so unforced ones
            # stay normal instead of changing the rate after the upgrade
            # (the same rule as UserSettings::parse() in the engine; a
            # file written by hand that only leaves the level out is none)
            version = settings.get('version')
            if isinstance(version, str):
                isOfVersion1 = version.startswith('1')
            else:
                isOfVersion1 = 'inflection' in speech
            if isOfVersion1 and 'inflection_level' not in speech:
                if not self._forceSpeed:
                    self._laprdusSpeed = 1.0
                if not self._forcePitch:
                    self._laprdusPitch = 1.0
            self._applyRate()
            self._applyPitch()
            _debug_log("_loadSharedSettings: speed=%.2f pitch=%.2f" % (
                self._laprdusSpeed, self._laprdusPitch))

            self._laprdusVolume = _number(speech.get('volume'), 1.0)
            self._applyVolume()
            if self._forceVolume:
                _debug_log("_loadSharedSettings: forced volume=%.2f" % self._laprdusVolume)

            # The voice quality keys (speech.head_size, breathiness,
            # roughness, brightness, bass, mid, treble) are SAPI5's: under NVDA
            # they are NVDA's own settings (see _createCustomSettings), so the
            # file's values are not read here. Nor are the volume boost and
            # the reading settings, taken from the file once
            # (_seedSettingsOnce), except by an NVDA without those settings.
            if not HAS_AUTO_SETTINGS:
                for setting_id, section, key, convert in _SETTINGS_FROM_FILE:
                    value = part(section).get(key)
                    if value is not None:
                        setattr(self, "_" + setting_id, convert(value))
                self._applyReading()

            # NVDA's inflection slider sets the intonation, not settings.json
            self._applyInflection()

            # Apply emoji setting
            emoji_enabled = _switch(speech.get('emoji'), False)
            self._engine.set_emoji_enabled(emoji_enabled)
            _debug_log("_loadSharedSettings: emoji_enabled=%s" % emoji_enabled)

            # The pause between spelled characters
            spelling_pause = _pause(pauses.get('spelling', 200), 200)
            self._engine.set_spelling_pause(spelling_pause)
            _debug_log("_loadSharedSettings: spelling pause=%d" % spelling_pause)

        except Exception as e:
            _debug_log("_loadSharedSettings: Error loading settings: %s" % str(e))
            log.warning("LaprdusTTS: Failed to load shared settings: %s" % str(e))

        # The user's dictionaries, in a step of their own: a value above
        # that could not be used must not cost the user their dictionaries
        try:
            user_dicts_enabled = _switch(part('dictionaries').get('user_enabled'), True)
            _debug_log("_loadSharedSettings: user_dicts_enabled=%s" % user_dicts_enabled)

            if user_dicts_enabled:
                self._loadUserDictionaries()
            else:
                self._engine.clear_user_dictionaries()

        except Exception as e:
            _debug_log("_loadSharedSettings: Error loading the user dictionaries: %s" % str(e))
            log.warning("LaprdusTTS: Failed to load the user dictionaries: %s" % str(e))

    def _loadUserDictionaries(self):
        """Load the user's dictionaries from %APPDATA%\\Laprdus: user.json,
        spelling.json, emoji.json and accents.json, and those of single
        languages (user_sl.json, accents_hr.json; since 2026-12-01), through
        the engine, as every platform loads them. They go before the bundled
        ones: a user's entry wins over a bundled one for the same text.

        A file that a hand edit left short of JSON keeps the entries the
        engine can read, and NVDA's log names it (since 2026-12-15; such a
        file was dropped whole, without a word).
        """
        result = self._engine.load_user_dictionaries()
        report = self._engine.get_accent_lexicon_report()
        _debug_log("_loadUserDictionaries: -> %s (accents: %s)" % (result, report))
        log.debug("LaprdusTTS: Loaded the user dictionaries (accents: %s)" % report)
        problems = self._engine.get_user_dictionary_report()
        if problems:
            _debug_log("_loadUserDictionaries: not JSON: %s" % problems)
            log.warning("LaprdusTTS: A user dictionary is not valid JSON; "
                        "the entries that could be read are used (%s)" % problems)

    @staticmethod
    def _configFileTimes():
        """When each JSON file of %APPDATA%\\Laprdus was last changed, by
        name: settings.json and every user dictionary of every language. A
        file that comes or goes changes it too."""
        import os

        folder = os.path.join(os.environ.get("APPDATA", ""), "Laprdus")
        times = {}
        try:
            names = os.listdir(folder)
        except OSError:
            return times
        for name in names:
            if name.lower().endswith(".json"):
                try:
                    times[name.lower()] = os.path.getmtime(os.path.join(folder, name))
                except OSError:
                    pass
        return times

    def _checkConfigChanged(self):
        """Check if settings.json or a user dictionary has been modified,
        added or removed.

        If any config file changed, reload all settings and dictionaries.
        Called from the background speech thread before each synthesis.
        """
        # The times seen now are remembered whether or not the reload below
        # reads the files: with the user dictionaries switched off, or
        # without a settings.json, nothing else records them, and every
        # item spoken would reload everything.
        seen = self._configFileTimes()
        if seen != self._userFileTimes:
            _debug_log("_checkConfigChanged: config files changed, reloading")
            log.debug("LaprdusTTS: Config changed, reloading settings and dictionaries")
            # Reload the bundled dictionaries first (clears old entries)
            self._engine.load_bundled_dictionaries()
            # Reload shared settings (applies all config + the user's dicts)
            self._loadSharedSettings()
            # Re-apply NVDA settings that aren't forced
            self._applySettings()
            self._userFileTimes = seen

    # =========================================================================
    # isSpeaking property - NVDA queries this to check if synth is busy
    # =========================================================================

    @property
    def isSpeaking(self):
        """Return True if currently speaking."""
        with self._speakLock:
            return self._isSpeaking or not self._speakQueue.empty()

    # =========================================================================
    # Rate property
    # =========================================================================

    def _get_rate(self):
        return self._rate

    def _set_rate(self, value):
        self._rate = value
        self._onEngine(self._applyRate)

    # =========================================================================
    # Rate Boost property
    # =========================================================================

    def _get_rateBoost(self):
        return self._rateBoost

    def _set_rateBoost(self, enable):
        if enable == self._rateBoost:
            return
        # Toggle boost and re-apply rate to use new range
        self._rateBoost = enable
        self._onEngine(self._applyRate)

    # =========================================================================
    # Pitch property
    # =========================================================================

    def _get_pitch(self):
        return self._pitch

    def _set_pitch(self, value):
        self._pitch = value
        self._onEngine(self._applyPitch)

    # =========================================================================
    # Inflection property
    # =========================================================================

    def _get_inflection(self):
        return self._inflection

    def _set_inflection(self, value):
        self._inflection = value
        self._onEngine(self._applyInflection)

    # =========================================================================
    # Volume property
    # =========================================================================

    def _get_volume(self):
        return self._volume

    def _set_volume(self, value):
        self._volume = value
        # With force volume on, the Laprdus volume stays whatever the slider says
        self._onEngine(self._applyVolume)

    # =========================================================================
    # Voice quality properties (NVDA's own settings, see _createCustomSettings)
    # =========================================================================

    def _get_headSize(self):
        return self._headSize

    def _set_headSize(self, value):
        self._headSize = _clampQuality(value)
        self._onEngine(self._applyVoiceQuality)

    def _get_breathiness(self):
        return self._breathiness

    def _set_breathiness(self, value):
        self._breathiness = _clampQuality(value)
        self._onEngine(self._applyVoiceQuality)

    def _get_roughness(self):
        return self._roughness

    def _set_roughness(self, value):
        self._roughness = _clampQuality(value)
        self._onEngine(self._applyVoiceQuality)

    def _get_brightness(self):
        return self._brightness

    def _set_brightness(self, value):
        self._brightness = _clampQuality(value)
        self._onEngine(self._applyVoiceQuality)

    def _get_bass(self):
        return self._bass

    def _set_bass(self, value):
        self._bass = _clampQuality(value)
        self._onEngine(self._applyVoiceQuality)

    def _get_mid(self):
        return self._mid

    def _set_mid(self, value):
        self._mid = _clampQuality(value)
        self._onEngine(self._applyVoiceQuality)

    def _get_treble(self):
        return self._treble

    def _set_treble(self, value):
        self._treble = _clampQuality(value)
        self._onEngine(self._applyVoiceQuality)

    # =========================================================================
    # The volume boost and the reading settings (NVDA's own since
    # 2026-12-01, see _createCustomSettings)
    # =========================================================================

    def _get_volumeBoostLevel(self):
        return self._volumeBoostLevel

    def _set_volumeBoostLevel(self, value):
        self._volumeBoostLevel = _clampQuality(value)
        self._onEngine(self._applyReading)

    def _get_letterSounds(self):
        return self._letterSounds

    def _set_letterSounds(self, value):
        self._letterSounds = _flag(value)
        self._onEngine(self._applyReading)

    def _get_numbersAsDigits(self):
        return self._numbersAsDigits

    def _set_numbersAsDigits(self, value):
        self._numbersAsDigits = _flag(value)
        self._onEngine(self._applyReading)

    def _get_pauseAfterSentence(self):
        return self._pauseAfterSentence

    def _set_pauseAfterSentence(self, value):
        self._pauseAfterSentence = _pause(value)
        self._onEngine(self._applyReading)

    def _get_pauseAfterComma(self):
        return self._pauseAfterComma

    def _set_pauseAfterComma(self, value):
        self._pauseAfterComma = _pause(value)
        self._onEngine(self._applyReading)

    def _get_pauseAtNewline(self):
        return self._pauseAtNewline

    def _set_pauseAtNewline(self, value):
        self._pauseAtNewline = _pause(value)
        self._onEngine(self._applyReading)

    def _get_pauseBetweenWords(self):
        return self._pauseBetweenWords

    def _set_pauseBetweenWords(self, value):
        self._pauseBetweenWords = _pause(value, 0, _WORD_PAUSE_STEP)
        self._onEngine(self._applyReading)

    def _get_voiceTags(self):
        return self._voiceTags

    def _set_voiceTags(self, value):
        self._voiceTags = _flag(value)
        self._onEngine(self._applyReading)

    def _get_spellingSpeed(self):
        return self._spellingSpeed

    def _set_spellingSpeed(self, value):
        self._spellingSpeed = _clampQuality(value)
        self._onEngine(self._applyReading)

    # =========================================================================
    # Voice property
    # =========================================================================

    def _get_voice(self):
        return self._voice

    def _set_voice(self, value):
        # A voice id saved by an earlier version (djed, klapa, pjevac...)
        # is mapped onto the current one, so that NVDA's voice combo,
        # which compares against the keys of availableVoices, shows the
        # right item; an id the registry does not know falls back to the
        # default voice. Any voice of the registry is taken, also one the
        # Language setting's language does not list: NVDA sets the voice
        # before the language when it loads the settings (loadSettings
        # puts things right afterwards).
        value = _normalize_voice_id(value)
        if not value or self._laprdus.get_voice_info_by_id(value) is None:
            log.warning("LaprdusTTS: unknown voice %r, using %s" % (value, DEFAULT_VOICE))
            value = DEFAULT_VOICE
        if value != self._voice:
            self._voice = value
            self._onEngine(self._loadVoice)

    def _loadVoice(self):
        """Make the engine speak with the Voice setting. The dictionaries
        and the user's accent lexicon stay loaded across a change of voice
        (they were read again on every one)."""
        if not self._engine:
            return
        # Set the new voice - this may reload phoneme data
        self._engine.set_voice(self._voice)
        # The engine keeps the language across voice changes, but be
        # explicit: the new voice speaks the chosen language too
        self._engineLanguage = None
        self._applyLanguage(self._language)
        # Apply the voice's character pitch (base_pitch)
        # set_pitch(1.0) → effective_pitch = voice_base_pitch * 1.0
        # This makes derived voices (Detence, Baba, Đedo) sound correct
        self._engine.set_pitch(1.0)
        # Reapply user pitch preference (formant-preserving)
        self._applyPitch()
        self._applyInflection()
        self._applyVoiceQuality()
        self._applyReading()

    @property
    def availableVoices(self):
        """The voices of the Language setting's language, under their names
        in it, and the voice in use whatever the language: NVDA looks the
        voice in use up in this list (its voice dictionary is named after
        the voice's name) and fails to load the driver when it is not there.
        """
        voices = self._voicesByLanguage.get(self._language)
        if voices is None:
            voices = self._voicesByLanguage[self._language] = self._buildVoiceDict(self._language)
        if self._voice in voices:
            return voices
        name = None
        try:
            name = self._laprdus.get_voice_name(self._voice, None)
        except Exception:
            pass
        with_voice = OrderedDict(voices)
        with_voice[self._voice] = VoiceInfo(self._voice, name or self._voice, None)
        return with_voice

    def _buildVoiceDict(self, language):
        """The voices that speak `language`, in registry order, under their
        names in it (laprdus_get_voice_name: Stojan is Krešimir in "hr").

        The VoiceInfo language is None: the language is the separate
        Language setting (NVDA's VoiceInfo documents None for "the synth
        implements language separate from voices").
        """
        voices = OrderedDict()
        try:
            count = self._laprdus.get_voice_count()
            for i in range(count):
                info = self._laprdus.get_voice_info(i)
                if not info:
                    continue
                voice_id = info["id"]
                name = self._laprdus.get_voice_name(voice_id, language)
                if name:
                    voices[voice_id] = VoiceInfo(voice_id, name, None)
        except Exception as e:
            log.error("LaprdusTTS: Error building voice dict: %s" % str(e))
        if not voices:
            # Fallback to the default voice alone
            voices[DEFAULT_VOICE] = VoiceInfo(
                DEFAULT_VOICE,
                "Zvonko",
                None
            )
        return voices

    # =========================================================================
    # Language property (NVDA's LanguageSetting)
    # =========================================================================

    def _get_language(self):
        """The language the voice speaks when the text asks for none:
        "hr", "sr", "bs", "sl" or "pl" (NVDA saves it as speech.laprdus.language)."""
        return self._language

    def _chosenEnglish(self):
        """The English of the Language setting, which English without a
        region is spoken in ("en" in a LangChangeCommand), or None while the
        setting is another language."""
        language = getattr(self, "_language", None)
        return language if _is_english(language) else None

    def languageSpoken(self, tag=None):
        """The language ("hr", "en_gb") the driver speaks the text after a
        LangChangeCommand for `tag` in: the tag's, or the Language setting
        for None and for a language Laprdus does not speak. The add-on's
        speech filter asks (globalPlugins/laprdus/_speechFilter.py)."""
        return _language_from_tag(tag, self._chosenEnglish()) or self._language

    def _set_language(self, value):
        lang = _language_from_tag(value, self._chosenEnglish())
        if lang is None:
            log.warning("LaprdusTTS: unknown language %r, keeping %s" % (value, self._language))
            return
        changed = lang != self._language
        self._language = lang
        # NVDA calls loadSettings after __init__, so the engine exists by
        # then; stay safe should the order ever change
        if getattr(self, "_engine", None):
            self._onEngine(lambda: self._applyLanguage(None))
        if not changed or getattr(self, "_loadingSettings", False):
            # loadSettings() puts the voice right when it is done
            return
        if not self._laprdus.voice_speaks(self._voice, lang):
            # The user chose a language the voice does not speak (Josip,
            # Slovenian): the default voice from now on, which also renews
            # the settings ring and NVDA's voice dictionary
            self._changeVoice(DEFAULT_VOICE)
        else:
            # The same voice, named in the new language, and its dictionary
            # in NVDA, which NVDA names after the name
            self._updateSettingsRing()
            self._reloadVoiceDictionary()
        self._afterGui(self._refreshVoicePanels)
        self._afterGui(self._keepSavedVoiceValid)

    def loadSettings(self, onlyChanged=False):
        """NVDA's loading of the saved settings, which sets the voice before
        the language. A voice saved with a language it does not speak (Josip
        and Slovenian, saved by the settings ring, which saves the language
        alone) becomes the default voice, in the configuration too."""
        self._loadingSettings = True
        try:
            super(SynthDriver, self).loadSettings(onlyChanged)
        finally:
            self._loadingSettings = False
        # NVDA loads the settings shown for the language of the moment it
        # starts, before the saved language is set: the switch hidden in
        # Polish is loaded here whatever the language (_get_supportedSettings)
        try:
            self._loadSpecificSettings(self, self._bySoundSettings(), onlyChanged)
        except Exception:
            log.debugWarning("LaprdusTTS: could not load the settings not shown", exc_info=True)
        if not self._laprdus.voice_speaks(self._voice, self._language):
            log.info("LaprdusTTS: voice %s does not speak %s, using %s" % (self._voice, self._language, DEFAULT_VOICE))
            self._changeVoice(DEFAULT_VOICE)
            self._keepSavedVoiceValid()
        else:
            # NVDA loaded the voice's dictionary when it set the voice, under
            # the voice's name in the language of that moment: the saved
            # language comes after the voice (Stojan saved with Serbian was
            # loaded as Krešimir)
            self._reloadVoiceDictionary()
        self._seedSettingsOnce()
        self._markVoiceDictionariesCopied()
        self._afterGui(self._refreshVoicePanels)

    def initSettings(self):
        """NVDA's first setup of the settings (when this synthesizer has
        none saved it saves the defaults instead of loading them), then the
        settings of _SETTINGS_FROM_FILE taken from settings.json once. Before
        both, the rate boost of version 1.0 and the volume boost that was a
        switch."""
        try:
            import config

            _convert_rates_of_version_1(config.conf, self.name)
        except Exception:
            log.debugWarning("LaprdusTTS: could not convert the rate boost of version 1.0", exc_info=True)
        try:
            import config

            _convert_volume_boost(config.conf, self.name)
        except Exception:
            log.debugWarning("LaprdusTTS: could not convert the volume boost", exc_info=True)
        super(SynthDriver, self).initSettings()
        self._seedSettingsOnce()
        self._markVoiceDictionariesCopied()

    def _readSettingsFile(self):
        """The shared settings.json as a dict, read as the engine reads it
        (UserSettings::parse in src/common/config.rs: a byte order mark and
        trailing commas are forgiven): empty without such a file, None when
        there is one that cannot be read or is no JSON object."""
        import json
        import os

        settings_path = os.path.join(os.environ.get("APPDATA", ""), "Laprdus", "settings.json")
        if not os.path.exists(settings_path):
            _debug_log("_readSettingsFile: settings.json not found at %s" % settings_path)
            return {}
        try:
            self._settingsMtime = os.path.getmtime(settings_path)
            with open(settings_path, "r", encoding="utf-8-sig") as f:
                content = f.read()
            try:
                settings = json.loads(content)
            except ValueError:
                settings = json.loads(_without_trailing_commas(content))
        except Exception as e:
            _debug_log("_readSettingsFile: Error: %s" % str(e))
            log.warning("LaprdusTTS: Failed to read settings.json: %s" % str(e))
            return None
        return settings if isinstance(settings, dict) else None

    def _seedSettingsOnce(self):
        """Take each setting of _SETTINGS_FROM_FILE from settings.json the
        first time NVDA has no saved value of it, and save it in NVDA (the
        maintainer's decision of 2026-12-01: these settings were read from
        the file until then). The settings taken are listed under
        _SEEDED_KEY, so a value equal to NVDA's default, which NVDA does not
        save, is not taken again: after this, changes in the file reach
        SAPI5 only. NVDA's "reset to factory defaults" forgets the list too,
        and the file's values are taken again. A file that is there and
        cannot be read (another program holds it, a slip in its JSON) notes
        nothing as taken, so the next loading of the settings tries again
        (I-115). Nothing here may stop the driver from loading."""
        try:
            import config

            section = config.conf["speech"][self.name]
        except Exception:
            return
        try:
            done = set(str(section.get(_SEEDED_KEY) or "").split())
        except Exception:
            done = set()

        def saved(setting_id):
            # A value NVDA keeps in a profile; isSet ignores the defaults
            isSet = getattr(section, "isSet", None)
            if isSet is not None:
                return isSet(setting_id)
            return setting_id in section

        try:
            pending = [entry for entry in _SETTINGS_FROM_FILE
                       if entry[0] not in done and self._hasSetting(entry[0]) and not saved(entry[0])]
        except Exception:
            log.debugWarning("LaprdusTTS: could not read NVDA's settings", exc_info=True)
            return
        if pending:
            settings = self._readSettingsFile()
            if settings is None:
                return
            for setting_id, section_name, key, convert in pending:
                try:
                    value = settings.get(section_name, {}).get(key)
                    if value is None:
                        continue
                    value = convert(value)
                    setattr(self, setting_id, value)
                    section[setting_id] = value
                    _debug_log("_seedSettingsOnce: %s = %r from settings.json" % (setting_id, value))
                except Exception:
                    log.debugWarning("LaprdusTTS: could not take %s from settings.json" % setting_id, exc_info=True)
        taken = done | set(entry[0] for entry in _SETTINGS_FROM_FILE)
        if taken != done:
            try:
                section[_SEEDED_KEY] = " ".join(sorted(taken))
            except Exception:
                log.debugWarning("LaprdusTTS: could not save which settings were taken", exc_info=True)

    def _copyOldVoiceDictionaries(self):
        """Copy the user's NVDA voice dictionaries of the voices' old names
        to the files of their names now (_copy_old_voice_dictionaries), once:
        _markVoiceDictionariesCopied records it in NVDA's configuration when
        the settings are loaded. Not in secure mode (NVDA writes no files
        there). Nothing here may stop the driver from loading."""
        self._voiceDictionariesChecked = False
        if _secure_mode():
            return
        try:
            import config

            if config.conf["speech"][self.name].get(_VOICE_DICTIONARIES_KEY):
                return
        except Exception:
            pass
        try:
            folder = _voice_dictionaries_folder(self.name)
            if _os.path.isdir(folder):
                def names_of(voice_id):
                    names = set()
                    for language in LANGUAGES:
                        name = self._laprdus.get_voice_name(voice_id, language)
                        if name:
                            names.add(name)
                    return sorted(names)

                def file_name(voice_name):
                    return _voice_dictionary_file_name(self.name, voice_name)

                for source, target in _copy_old_voice_dictionaries(folder, names_of, file_name):
                    log.info("LaprdusTTS: voice dictionary %s copied to %s"
                             % (_os.path.basename(source), _os.path.basename(target)))
            self._voiceDictionariesChecked = True
        except Exception:
            log.debugWarning("LaprdusTTS: could not copy the old voice dictionaries", exc_info=True)

    def _markVoiceDictionariesCopied(self):
        """Record in NVDA's configuration that the old voice dictionaries
        were copied, so that a dictionary written later under a name that is
        also an old one ("Zvonko") is not copied to the other names."""
        if not getattr(self, "_voiceDictionariesChecked", False):
            return
        try:
            import config

            config.conf["speech"][self.name][_VOICE_DICTIONARIES_KEY] = "1"
            self._voiceDictionariesChecked = False
        except Exception:
            log.debugWarning("LaprdusTTS: could not record the voice dictionaries' copy", exc_info=True)

    def _reloadVoiceDictionary(self):
        """Load NVDA's voice dictionary of the voice's name now
        (speechDictHandler.loadVoiceDict, as synthDriverHandler.changeVoice
        does): the name, and with it the file, follows the language."""
        try:
            import speechDictHandler

            speechDictHandler.loadVoiceDict(self)
        except Exception:
            log.debugWarning("LaprdusTTS: could not load the voice dictionary", exc_info=True)

    def _changeVoice(self, voice_id):
        """Switch the voice as NVDA does (synthDriverHandler.changeVoice): the
        settings ring and NVDA's voice dictionary follow."""
        try:
            synthDriverHandler.changeVoice(self, voice_id)
        except Exception:
            log.debugWarning("LaprdusTTS: changeVoice failed", exc_info=True)
            self.voice = voice_id

    @staticmethod
    def _afterGui(call):
        """Run call() on NVDA's GUI thread once the current event is handled
        (the settings ring and the voice settings panel are in the middle of
        theirs when they change the language); at once without wx."""
        try:
            import wx
            wx.CallAfter(call)
        except Exception:
            try:
                call()
            except Exception:
                log.debugWarning("LaprdusTTS: deferred call failed", exc_info=True)

    def _updateSettingsRing(self):
        """The synth settings ring keeps the voices it listed: give it the
        list of the new language."""
        try:
            import globalVars
            ring = getattr(globalVars, "settingsRing", None)
            if ring is not None:
                ring.updateSupportedSettings(self)
        except Exception:
            log.debugWarning("LaprdusTTS: could not update the settings ring", exc_info=True)

    def _refreshVoicePanels(self):
        """Give an open voice settings panel the voices of the language just
        chosen: NVDA fills its voice list once, when the panel opens, and
        renews it only for a change of voice. The panel's private list
        (_voices), which its voice list is indexed into, changes with it
        (the same names in NVDA 2019.3 and 2026)."""
        try:
            import wx
            from gui import settingsDialogs
        except Exception:
            return
        panelClass = getattr(settingsDialogs, "VoiceSettingsPanel", None)
        if panelClass is None:
            return
        voices = list(self.availableVoices.values())
        ids = [voice.id for voice in voices]
        pending = []
        try:
            pending.extend(wx.GetTopLevelWindows())
        except Exception:
            return
        while pending:
            window = pending.pop()
            try:
                if not window:
                    # Destroyed
                    continue
                pending.extend(window.GetChildren())
                if not isinstance(window, panelClass):
                    continue
                getSettings = getattr(window, "getSettings", None)
                if getSettings is not None and getSettings() is not self:
                    continue
                voiceList = getattr(window, "voiceList", None)
                if voiceList is None or not hasattr(window, "_voices"):
                    continue
                window._voices = voices
                voiceList.Set([voice.displayName for voice in voices])
                if self._voice in ids:
                    voiceList.SetSelection(ids.index(self._voice))
                # The settings shown follow the language: NVDA hides the
                # control of a setting no longer supported (the switch of
                # letter sounds in Polish) and shows it again, the same in
                # NVDA 2019.3 and 2026
                update = getattr(window, "updateDriverSettings", None)
                if update is not None:
                    update(changedSetting="language")
            except Exception:
                log.debugWarning("LaprdusTTS: could not refresh a voice settings panel", exc_info=True)

    def _keepSavedVoiceValid(self):
        """Where the saved language is one the saved voice does not speak (the
        settings ring saves the language it changes, not the voice), save the
        voice in use. Nothing is written while the saved two agree: a change
        in the voice settings panel is saved by OK or undone by Cancel."""
        try:
            import config
            section = config.conf["speech"][self.name]
            savedLanguage = _language_from_tag(section["language"], self._chosenEnglish())
            savedVoice = _normalize_voice_id(section["voice"])
        except Exception:
            return
        if not savedLanguage or not savedVoice or self._laprdus.voice_speaks(savedVoice, savedLanguage):
            return
        voice = self._voice if self._laprdus.voice_speaks(self._voice, savedLanguage) else DEFAULT_VOICE
        try:
            section["voice"] = voice
        except Exception:
            log.debugWarning("LaprdusTTS: could not save the voice", exc_info=True)

    def _get_availableLanguages(self):
        """The languages of the engine, keyed by NVDA language code,
        named by NVDA's own description when it has one, else by the
        registry's native name."""
        if self._availableLanguages is None:
            self._availableLanguages = self._buildLanguageDict()
        return self._availableLanguages

    def _buildLanguageDict(self):
        """Build the language dictionary from the engine (falling back to
        the built-in list)."""
        native_names = OrderedDict()
        try:
            for i in range(self._laprdus.get_language_count()):
                info = self._laprdus.get_language_info(i)
                if info and info.get("short_code"):
                    native_names[info["short_code"]] = info.get("native_name")
        except Exception as e:
            log.error("LaprdusTTS: Error building language dict: %s" % str(e))
        if not native_names:
            native_names = OrderedDict(LANGUAGES)

        try:
            import languageHandler
        except ImportError:
            languageHandler = None

        languages = OrderedDict()
        for code, native_name in native_names.items():
            description = None
            if languageHandler is not None:
                try:
                    # NVDA writes a region in capitals ("en_GB" for "en_gb")
                    parts = code.split("_")
                    locale = "_".join(parts[:1] + [part.upper() for part in parts[1:]])
                    description = languageHandler.getLanguageDescription(locale)
                except Exception:
                    description = None
            if not description:
                description = native_name or LANGUAGES.get(code) or code
            languages[code] = StringParameterInfo(code, description)
        return languages

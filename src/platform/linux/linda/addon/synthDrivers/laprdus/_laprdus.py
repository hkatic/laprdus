# Laprdus for Linda: the binding of the native library, liblaprdus.so.
#
# The library is the engine's C API (src/platform/c_api) as `cargo xtask linda`
# builds it. It is loaded from this folder by its full path, so that a Laprdus
# installed in the system is never taken in its place, and only when the driver
# starts: Linda imports every driver to list the synthesizers.
#
# The functions are declared in src/platform/c_api/include/laprdus/laprdus_api.h.
# Python 3.13 and later (Linda's).

import ctypes
import os
from collections.abc import Callable
from ctypes import POINTER, c_char_p, c_float, c_int, c_int16, c_int32, c_size_t, c_uint16, c_uint32, c_void_p

_FOLDER = os.path.dirname(os.path.abspath(__file__))
LIBRARY = os.path.join(_FOLDER, "liblaprdus.so")
VOICES = os.path.join(_FOLDER, "voices")
DICTIONARIES = os.path.join(_FOLDER, "dictionaries")

_OK = 0
_ERROR_CANCELLED = -7

# What a text is, for laprdus_synthesize_streaming_ex
_TEXT_PLAIN = 1  # plain text, also when it looks like SSML
_TEXT_CONTINUES = 4  # goes on the utterance of the text before

# The length of the pieces the audio is handed over in, ms. A clause is rendered
# whole and then cut, so the first sound does not wait for this; a stop that
# comes while a piece is on its way to the player costs one piece at most.
_PIECE_MS = 100


class _AudioFormat(ctypes.Structure):
    _fields_ = [
        ("sample_rate", c_uint32),
        ("bits_per_sample", c_uint16),
        ("channels", c_uint16),
    ]


class _VoiceInfo(ctypes.Structure):
    _fields_ = [
        ("id", c_char_p),
        ("display_name", c_char_p),
        ("language_code", c_char_p),
        ("language_lcid", c_uint16),
        ("gender", c_char_p),
        ("age", c_char_p),
        ("base_pitch", c_float),
        ("base_voice_id", c_char_p),
        ("data_filename", c_char_p),
    ]


class _LanguageInfo(ctypes.Structure):
    _fields_ = [
        ("code", c_char_p),
        ("short_code", c_char_p),
        ("lcid", c_uint16),
        ("english_name", c_char_p),
        ("native_name", c_char_p),
    ]


# The samples, their number and the user data; anything but zero stops the synthesis
_AudioCallback = ctypes.CFUNCTYPE(c_int, POINTER(c_int16), c_size_t, c_void_p)

# The settings of an engine: laprdus_set_<name>() takes a value of this type
_SETTINGS = {
    "speed": c_float,
    "acceleration": c_float,
    "pitch": c_float,
    "user_pitch": c_float,
    "volume": c_float,
    "volume_boost": c_int,
    "inflection_level": c_float,
    "head_size": c_int,
    "breathiness": c_int,
    "roughness": c_int,
    "brightness": c_int,
    "bass": c_int,
    "mid": c_int,
    "treble": c_int,
    "spelling_mode": c_int,
    "spelling_speed": c_int,
    "number_mode": c_int,
    "voice_tags": c_int,
    "sentence_pause": c_uint32,
    "comma_pause": c_uint32,
    "newline_pause": c_uint32,
    "word_pause": c_uint32,
    "spelling_pause": c_uint32,
    "emoji_enabled": c_int,
}
# The ones laprdus_get_<name>() gives back (the tests read them)
_READABLE = frozenset(_SETTINGS) - {"pitch", "volume", "emoji_enabled"}

# The other functions: the result, then the arguments. The first argument of
# most is the engine's handle.
_FUNCTIONS = {
    "create": (c_void_p,),
    "destroy": (None, c_void_p),
    "get_version": (c_char_p,),
    "get_error_message": (c_char_p, c_void_p),
    "get_config_directory": (c_size_t, c_char_p, c_size_t),
    "get_voice_count": (c_uint32,),
    "get_voice_info": (c_int, c_uint32, POINTER(_VoiceInfo)),
    "get_voice_info_by_id": (c_int, c_char_p, POINTER(_VoiceInfo)),
    "get_voice_name": (c_char_p, c_char_p, c_char_p),
    "voice_speaks": (c_int, c_char_p, c_char_p),
    "language_spells_by_sound": (c_int, c_char_p),
    "resolve_language": (c_char_p, c_char_p, c_char_p, c_char_p),
    "get_language_count": (c_uint32,),
    "get_language_info": (c_int, c_uint32, POINTER(_LanguageInfo)),
    "set_voice": (c_int, c_void_p, c_char_p, c_char_p),
    "set_language": (c_int, c_void_p, c_char_p),
    "get_speaking_voice": (c_char_p, c_void_p),
    "load_bundled_dictionaries": (c_int, c_void_p, c_char_p),
    "load_user_dictionaries": (c_int, c_void_p, c_char_p),
    "clear_user_dictionaries": (None, c_void_p),
    "get_accent_lexicon_report": (c_char_p, c_void_p),
    "get_user_dictionary_report": (c_char_p, c_void_p),
    "note_host_pause": (c_int, c_void_p, c_int32),
    "cancel": (None, c_void_p),
    "synthesize_streaming_ex": (c_int32, c_void_p, c_char_p, c_uint32, c_uint32, _AudioCallback, c_void_p),
    "synthesize_spelled_ex": (
        c_int32,
        c_void_p,
        c_char_p,
        c_int,
        POINTER(c_uint32),
        POINTER(POINTER(c_int16)),
        POINTER(_AudioFormat),
    ),
    "free_buffer": (None, POINTER(c_int16)),
}

_library: ctypes.CDLL | None = None


def _lib() -> ctypes.CDLL:
    """The library, loaded at the first call.

    :raise OSError: when it cannot be loaded: it is missing, made for another
        processor, or needs a newer C library than the system has.
    """
    global _library
    if _library is None:
        lib = ctypes.CDLL(LIBRARY)
        for name, (result, *arguments) in _FUNCTIONS.items():
            _declare(lib, name, result, *arguments)
        for name, value in _SETTINGS.items():
            _declare(lib, f"set_{name}", c_int, c_void_p, value)
        for name in _READABLE:
            _declare(lib, f"get_{name}", _SETTINGS[name], c_void_p)
        _library = lib
    return _library


def _declare(lib: ctypes.CDLL, name: str, result: type | None, *arguments: type) -> None:
    function = getattr(lib, f"laprdus_{name}")
    function.restype = result
    function.argtypes = arguments


def _text(value: bytes | None) -> str:
    return value.decode("utf-8", errors="replace") if value else ""


def version() -> str:
    """The version of the library ("2.0.0")."""
    return _text(_lib().laprdus_get_version())


def configDirectory() -> str:
    """The folder of the user's settings.json and dictionaries, which the
    engine reads: $XDG_CONFIG_HOME/Laprdus or ~/.config/Laprdus. Empty when
    there is none."""
    buffer = ctypes.create_string_buffer(4096)
    _lib().laprdus_get_config_directory(buffer, len(buffer))
    return os.fsdecode(buffer.value)


def languages() -> dict[str, str]:
    """The languages of the engine in its order: the code ("hr") and the
    language's own name ("Hrvatski")."""
    found = {}
    info = _LanguageInfo()
    for index in range(_lib().laprdus_get_language_count()):
        if _lib().laprdus_get_language_info(index, ctypes.byref(info)) == _OK:
            found[_text(info.short_code)] = _text(info.native_name)
    return found


def language(tag: str, chosenEnglish: str | None = None) -> str | None:
    """The language of the engine ("hr", "en_gb") a tag means ("hr_HR", "slv",
    "en-IE"), or None for one it does not speak.

    English is three languages, one for each accent. A tag with a region means
    the accent of that region or the nearest to it; English alone means
    chosenEnglish, else the accent of the system's region, else American.
    """
    chosen = chosenEnglish.encode() if chosenEnglish else None
    region = _systemRegion()
    code = _lib().laprdus_resolve_language(tag.encode(), chosen, region.encode() if region else None)
    info = _LanguageInfo()
    for index in range(_lib().laprdus_get_language_count()):
        if _lib().laprdus_get_language_info(index, ctypes.byref(info)) == _OK and info.code == code:
            return _text(info.short_code)
    return None


def _systemRegion() -> str | None:
    """The region of the system's language ("GB" of "en_GB.UTF-8"), read as the
    engine does for the other Laprdus programs (Language::system_region)."""
    names = [os.environ.get(name) for name in ("LC_ALL", "LC_MESSAGES", "LANG")]
    tag = next(filter(None, names), "").partition(".")[0].partition("@")[0]
    region = tag.partition("_")[2].upper()
    return region if len(region) == 2 else None


def spellsBySound(language: str) -> bool:
    """Whether the letters of a language can be spelled by their sounds. Those of
    Polish, Spanish and English have their names alone."""
    return _lib().laprdus_language_spells_by_sound(language.encode()) == 1


def voices(language: str) -> dict[str, str]:
    """The voices that speak a language, in the engine's order: the id and the
    voice's name in that language (Stojan is Krešimir in "hr")."""
    found = {}
    info = _VoiceInfo()
    for index in range(_lib().laprdus_get_voice_count()):
        if _lib().laprdus_get_voice_info(index, ctypes.byref(info)) != _OK:
            continue
        name = _text(_lib().laprdus_get_voice_name(info.id, language.encode()))
        if name:
            found[_text(info.id)] = name
    return found


def voiceId(voice: str) -> str | None:
    """The id of a voice as the engine writes it (an id of an earlier version
    is that of the voice that replaced it), or None for no voice of its."""
    info = _VoiceInfo()
    if _lib().laprdus_get_voice_info_by_id(voice.encode(), ctypes.byref(info)) != _OK:
        return None
    return _text(info.id)


def voiceName(voice: str) -> str:
    """The name of a voice in its native language."""
    return _text(_lib().laprdus_get_voice_name(voice.encode(), None))


def voiceSpeaks(voice: str, language: str) -> bool:
    """Whether a voice speaks a language: the recorded voices speak Croatian,
    Serbian and Bosnian alone."""
    return _lib().laprdus_voice_speaks(voice.encode(), language.encode()) == 1


class Engine:
    """One engine. It is not safe to use from two threads at once, but for
    cancel()."""

    def __init__(self):
        self._handle = None
        self._lib = _lib()
        self._handle = self._lib.laprdus_create()
        if not self._handle:
            raise RuntimeError("The Laprdus engine could not be created")

    def destroy(self) -> None:
        if self._handle:
            self._lib.laprdus_destroy(self._handle)
            self._handle = None

    def __del__(self):
        self.destroy()

    def _check(self, result: int, what: str) -> None:
        if result != _OK:
            raise RuntimeError(f"Laprdus: {what}: {_text(self._lib.laprdus_get_error_message(self._handle))}")

    def set(self, setting: str, value: float) -> None:
        """Set one of _SETTINGS."""
        self._check(getattr(self._lib, f"laprdus_set_{setting}")(self._handle, value), f"{setting} = {value!r}")

    def get(self, setting: str) -> float:
        """One of _READABLE."""
        return getattr(self._lib, f"laprdus_get_{setting}")(self._handle)

    def setVoice(self, voice: str) -> None:
        self._check(self._lib.laprdus_set_voice(self._handle, voice.encode(), os.fsencode(VOICES)), f"voice {voice}")

    def setLanguage(self, language: str) -> None:
        self._check(self._lib.laprdus_set_language(self._handle, language.encode()), f"language {language}")

    def speakingVoice(self) -> str:
        """The voice that speaks: Zvonko where the one chosen does not speak
        the language."""
        return _text(self._lib.laprdus_get_speaking_voice(self._handle))

    def loadBundledDictionaries(self) -> None:
        """The add-on's dictionaries, in place of those loaded before."""
        result = self._lib.laprdus_load_bundled_dictionaries(self._handle, os.fsencode(DICTIONARIES))
        self._check(result, "the bundled dictionaries")

    def loadUserDictionaries(self) -> str:
        """The user's dictionaries of every kind and language and their
        accents, in place of those loaded before.

        :return: what is wrong with a file that was not read whole, or "".
        """
        self._check(self._lib.laprdus_load_user_dictionaries(self._handle, None), "the user's dictionaries")
        return _text(self._lib.laprdus_get_user_dictionary_report(self._handle))

    def clearUserDictionaries(self) -> None:
        self._lib.laprdus_clear_user_dictionaries(self._handle)

    def accentReport(self) -> str:
        """What the user's accents came to."""
        return _text(self._lib.laprdus_get_accent_lexicon_report(self._handle))

    def notePause(self) -> None:
        """A silence of the driver's own is played now between two texts of one
        utterance: the pause between words is not added to it."""
        self._lib.laprdus_note_host_pause(self._handle, -1)

    def cancel(self) -> None:
        """Stop the synthesis under way, from any thread. One that has not
        begun is not stopped: the driver remembers that itself."""
        self._lib.laprdus_cancel(self._handle)

    def speak(self, text: str, onAudio: Callable[[bytes], bool], continues: bool = False) -> bool:
        """Synthesize a text and hand its audio over piece by piece, as soon as
        each clause is rendered.

        :param text: plain text, whatever it looks like: Linda gives its
            instructions as commands, so a text that is SSML is one the user
            is reading.
        :param onAudio: gets 16-bit mono samples; a true result stops the synthesis.
        :param continues: whether the text goes on the utterance of the one
            before it, so that its voice tags still hold.
        :return: False when it was stopped.
        """
        failure = []

        def callback(samples, count, _userData):
            try:
                return 1 if onAudio(ctypes.string_at(samples, count * 2)) else 0
            except BaseException as e:  # Must not cross the library
                failure.append(e)
                return 1

        # The library must not call a collected callback: this holds it
        cCallback = _AudioCallback(callback)
        flags = _TEXT_PLAIN | (_TEXT_CONTINUES if continues else 0)
        # (half an emoji goes: a question mark in its place would make a question of the text)
        result = self._lib.laprdus_synthesize_streaming_ex(
            self._handle, text.encode("utf-8", errors="ignore"), flags, _PIECE_MS, cCallback, None
        )
        if failure:
            raise failure[0]
        if result == _ERROR_CANCELLED:
            return False
        if result < 0:
            self._check(result, "the synthesis")
        return True

    def spell(self, text: str) -> tuple[bytes, int]:
        """Synthesize a text character by character.

        :return: 16-bit mono samples, empty when it was stopped and for a
            character that has no sound (the engine calls that a failure), and
            the silence in ms that belongs after the last character. It is not
            in the samples: a pause of Linda's (its delayed character
            descriptions) is to be as long as Linda says.
        """
        samples = POINTER(c_int16)()
        pause = c_uint32(0)
        count = self._lib.laprdus_synthesize_spelled_ex(
            self._handle,
            text.encode("utf-8", errors="ignore"),
            0,
            ctypes.byref(pause),
            ctypes.byref(samples),
            ctypes.byref(_AudioFormat()),
        )
        if count <= 0:
            return b"", 0
        try:
            return ctypes.string_at(samples, count * 2), pause.value
        finally:
            self._lib.laprdus_free_buffer(samples)

# -*- coding: utf-8 -*-
# _laprdus.py - ctypes bindings for LaprdusTTS DLL
# Python 2/3 compatible for NVDA 2019.3+

from __future__ import unicode_literals, print_function, division

import ctypes
import sys
import os

# Architecture detection
_is_64bit = sys.maxsize > 2**32

# Directory structure
_addon_dir = os.path.dirname(os.path.abspath(__file__))
_voices_dir = os.path.join(_addon_dir, "voices")
_dicts_dir = os.path.join(_addon_dir, "dictionaries")


def _is_legacy_windows():
    """Windows 7, 8 or 8.1: the systems the ordinary build of the engine,
    which needs Windows 10, does not load on."""
    try:
        version = sys.getwindowsversion()
        # platform_version is the system's real version; the plain fields
        # say 6.2 on anything newer to a program without a manifest for it.
        major = getattr(version, "platform_version", (version.major,))[0]
        return major < 10
    except Exception:
        return False


# DLL path detection. Only a 32-bit NVDA runs on Windows 7, 8 and 8.1 (NVDA
# 2023.3 and 2025.3 are the last for them), and there it loads the build made
# for those systems (cargo xtask windows-legacy); an add-on built without it
# falls back to the ordinary one.
if _is_64bit:
    _dll_name = "laprd64.dll"
elif _is_legacy_windows() and os.path.exists(os.path.join(_addon_dir, "laprd32_legacy.dll")):
    _dll_name = "laprd32_legacy.dll"
else:
    _dll_name = "laprd32.dll"
_dll_path = os.path.join(_addon_dir, _dll_name)
_phonemes_path = os.path.join(_voices_dir, "Josip.bin")  # Recorded voice data (the formant voices need none)

# Module-level library reference
_lib = None

# =============================================================================
# Error codes (matching laprdus_api.h)
# =============================================================================

LAPRDUS_OK = 0
LAPRDUS_ERROR_INVALID_HANDLE = -1
LAPRDUS_ERROR_NOT_INITIALIZED = -2
LAPRDUS_ERROR_INVALID_PATH = -3
LAPRDUS_ERROR_LOAD_FAILED = -4
LAPRDUS_ERROR_SYNTHESIS_FAILED = -5
LAPRDUS_ERROR_OUT_OF_MEMORY = -6
LAPRDUS_ERROR_CANCELLED = -7
LAPRDUS_ERROR_INVALID_PARAMETER = -8
LAPRDUS_ERROR_DECRYPTION_FAILED = -9
LAPRDUS_ERROR_FILE_NOT_FOUND = -10
LAPRDUS_ERROR_INVALID_FORMAT = -11

# =============================================================================
# ctypes Structure Definitions
# =============================================================================

class LaprdusAudioFormat(ctypes.Structure):
    """Audio format information structure."""
    _fields_ = [
        ("sample_rate", ctypes.c_uint32),
        ("bits_per_sample", ctypes.c_uint16),
        ("channels", ctypes.c_uint16),
    ]


class LaprdusVoiceInfo(ctypes.Structure):
    """Voice information structure.

    display_name is UTF-8 and may contain diacritics ("Đedo", "Orguljaš - Vila
    Velebita"): the name in the voice's native language, language_code. In
    another language a voice may have another name or none
    (get_voice_name(), voice_speaks()).
    """
    _fields_ = [
        ("id", ctypes.c_char_p),
        ("display_name", ctypes.c_char_p),
        ("language_code", ctypes.c_char_p),
        ("language_lcid", ctypes.c_uint16),
        ("gender", ctypes.c_char_p),
        ("age", ctypes.c_char_p),
        ("base_pitch", ctypes.c_float),
        ("base_voice_id", ctypes.c_char_p),
        ("data_filename", ctypes.c_char_p),
    ]


class LaprdusLanguageInfo(ctypes.Structure):
    """Language information structure (laprdus_get_language_info)."""
    _fields_ = [
        ("code", ctypes.c_char_p),          # "hr-HR", "sr-RS", "bs-BA", "sl-SI", "pl-PL", "es-419"
        ("short_code", ctypes.c_char_p),    # "hr", "sr", "bs", "sl", "pl", "es"
        ("lcid", ctypes.c_uint16),          # 0x041A, 0x081A, 0x141A, 0x0424, 0x0415, 0x580A
        ("english_name", ctypes.c_char_p),  # "Croatian", "Serbian", "Bosnian", "Slovenian", "Polish", "Spanish"
        ("native_name", ctypes.c_char_p),   # "Hrvatski", "Srpski", "Bosanski", "Slovenščina", "Polski", "Español"
    ]


# Type aliases
LaprdusHandle = ctypes.c_void_p
LaprdusStreamHandle = ctypes.c_void_p
LaprdusError = ctypes.c_int

# =============================================================================
# Library Loading
# =============================================================================

# The callback of laprdus_synthesize_streaming: samples, their number, user
# data; non-zero stops the synthesis. The library's functions are stdcall
# (LAPRDUS_CALL), hence WINFUNCTYPE.
LaprdusAudioCallback = ctypes.WINFUNCTYPE(
    ctypes.c_int, ctypes.POINTER(ctypes.c_int16), ctypes.c_size_t, ctypes.c_void_p)

LAPRDUS_ERROR_CANCELLED = -7

# What a text is, for laprdus_synthesize_streaming_ex
LAPRDUS_TEXT_PLAIN = 1      # plain text, also when it looks like SSML
LAPRDUS_TEXT_CONTINUES = 4  # goes on the utterance of the text before


def _load_library():
    """Load the LaprdusTTS DLL."""
    global _lib
    if _lib is not None:
        return _lib

    if not os.path.exists(_dll_path):
        raise OSError("LaprdusTTS DLL not found: %s" % _dll_path)

    try:
        _lib = ctypes.windll.LoadLibrary(_dll_path)
    except OSError as e:
        raise OSError("Failed to load LaprdusTTS DLL: %s" % str(e))

    # Configure function signatures
    _configure_functions(_lib)

    return _lib

def _configure_functions(lib):
    """Configure ctypes function signatures."""

    # Lifecycle functions
    lib.laprdus_create.argtypes = []
    lib.laprdus_create.restype = LaprdusHandle

    lib.laprdus_destroy.argtypes = [LaprdusHandle]
    lib.laprdus_destroy.restype = None

    lib.laprdus_init_from_file.argtypes = [
        LaprdusHandle,
        ctypes.c_char_p,
        ctypes.c_void_p,
        ctypes.c_size_t
    ]
    lib.laprdus_init_from_file.restype = LaprdusError

    lib.laprdus_is_initialized.argtypes = [LaprdusHandle]
    lib.laprdus_is_initialized.restype = ctypes.c_int

    # Voice configuration
    lib.laprdus_set_speed.argtypes = [LaprdusHandle, ctypes.c_float]
    lib.laprdus_set_speed.restype = LaprdusError

    lib.laprdus_set_pitch.argtypes = [LaprdusHandle, ctypes.c_float]
    lib.laprdus_set_pitch.restype = LaprdusError

    lib.laprdus_set_user_pitch.argtypes = [LaprdusHandle, ctypes.c_float]
    lib.laprdus_set_user_pitch.restype = LaprdusError

    lib.laprdus_set_volume.argtypes = [LaprdusHandle, ctypes.c_float]
    lib.laprdus_set_volume.restype = LaprdusError

    # Louder or quieter output, 0-100, 50 as it is (every voice)
    lib.laprdus_set_volume_boost.argtypes = [LaprdusHandle, ctypes.c_int]
    lib.laprdus_set_volume_boost.restype = LaprdusError

    lib.laprdus_get_volume_boost.argtypes = [LaprdusHandle]
    lib.laprdus_get_volume_boost.restype = ctypes.c_int

    # Size of the pitch movements and rate multiplier (every voice)
    lib.laprdus_set_inflection_level.argtypes = [LaprdusHandle, ctypes.c_float]
    lib.laprdus_set_inflection_level.restype = LaprdusError

    lib.laprdus_get_inflection_level.argtypes = [LaprdusHandle]
    lib.laprdus_get_inflection_level.restype = ctypes.c_float

    lib.laprdus_set_acceleration.argtypes = [LaprdusHandle, ctypes.c_float]
    lib.laprdus_set_acceleration.restype = LaprdusError

    lib.laprdus_get_acceleration.argtypes = [LaprdusHandle]
    lib.laprdus_get_acceleration.restype = ctypes.c_float

    # Voice quality after the voice-parameter model of a classic formant synthesizer: head size,
    # breathiness, roughness and brightness, 0-100 each, 50 = the voice
    # as it is
    lib.laprdus_set_head_size.argtypes = [LaprdusHandle, ctypes.c_int]
    lib.laprdus_set_head_size.restype = LaprdusError

    lib.laprdus_get_head_size.argtypes = [LaprdusHandle]
    lib.laprdus_get_head_size.restype = ctypes.c_int

    lib.laprdus_set_breathiness.argtypes = [LaprdusHandle, ctypes.c_int]
    lib.laprdus_set_breathiness.restype = LaprdusError

    lib.laprdus_get_breathiness.argtypes = [LaprdusHandle]
    lib.laprdus_get_breathiness.restype = ctypes.c_int

    lib.laprdus_set_roughness.argtypes = [LaprdusHandle, ctypes.c_int]
    lib.laprdus_set_roughness.restype = LaprdusError

    lib.laprdus_get_roughness.argtypes = [LaprdusHandle]
    lib.laprdus_get_roughness.restype = ctypes.c_int

    lib.laprdus_set_brightness.argtypes = [LaprdusHandle, ctypes.c_int]
    lib.laprdus_set_brightness.restype = LaprdusError

    lib.laprdus_get_brightness.argtypes = [LaprdusHandle]
    lib.laprdus_get_brightness.restype = ctypes.c_int

    # Bass, midrange and treble (0-100, 50 = the sound as it is)
    for name in ("bass", "mid", "treble"):
        getattr(lib, "laprdus_set_" + name).argtypes = [LaprdusHandle, ctypes.c_int]
        getattr(lib, "laprdus_set_" + name).restype = LaprdusError
        getattr(lib, "laprdus_get_" + name).argtypes = [LaprdusHandle]
        getattr(lib, "laprdus_get_" + name).restype = ctypes.c_int

    lib.laprdus_get_nominal_wpm.argtypes = [ctypes.c_char_p]
    lib.laprdus_get_nominal_wpm.restype = ctypes.c_float

    # Synthesis functions
    lib.laprdus_synthesize.argtypes = [
        LaprdusHandle,
        ctypes.c_char_p,
        ctypes.POINTER(ctypes.POINTER(ctypes.c_int16)),
        ctypes.POINTER(LaprdusAudioFormat)
    ]
    lib.laprdus_synthesize.restype = ctypes.c_int32

    lib.laprdus_free_buffer.argtypes = [ctypes.POINTER(ctypes.c_int16)]
    lib.laprdus_free_buffer.restype = None

    lib.laprdus_cancel.argtypes = [LaprdusHandle]
    lib.laprdus_cancel.restype = None

    lib.laprdus_synthesize_streaming.argtypes = [
        LaprdusHandle,
        ctypes.c_char_p,
        ctypes.c_uint32,
        LaprdusAudioCallback,
        ctypes.c_void_p,
    ]
    lib.laprdus_synthesize_streaming.restype = ctypes.c_int32

    # Voice tags, SSML and the pause between words (2026-12-22). A library
    # without them (none the add-on ships) reads every text as plain text.
    if hasattr(lib, "laprdus_synthesize_streaming_ex"):
        lib.laprdus_synthesize_streaming_ex.argtypes = [
            LaprdusHandle,
            ctypes.c_char_p,
            ctypes.c_uint32,
            ctypes.c_uint32,
            LaprdusAudioCallback,
            ctypes.c_void_p,
        ]
        lib.laprdus_synthesize_streaming_ex.restype = ctypes.c_int32
    if hasattr(lib, "laprdus_note_host_pause"):
        lib.laprdus_note_host_pause.argtypes = [LaprdusHandle, ctypes.c_int32]
        lib.laprdus_note_host_pause.restype = LaprdusError

    for name, value in (("voice_tags", ctypes.c_int), ("word_pause", ctypes.c_uint32)):
        if hasattr(lib, "laprdus_set_" + name):
            getattr(lib, "laprdus_set_" + name).argtypes = [LaprdusHandle, value]
            getattr(lib, "laprdus_set_" + name).restype = LaprdusError
            getattr(lib, "laprdus_get_" + name).argtypes = [LaprdusHandle]
            getattr(lib, "laprdus_get_" + name).restype = value

    # Utility functions
    lib.laprdus_get_error_message.argtypes = [LaprdusHandle]
    lib.laprdus_get_error_message.restype = ctypes.c_char_p

    lib.laprdus_get_version.argtypes = []
    lib.laprdus_get_version.restype = ctypes.c_char_p

    lib.laprdus_get_default_format.argtypes = [ctypes.POINTER(LaprdusAudioFormat)]
    lib.laprdus_get_default_format.restype = None

    lib.laprdus_error_to_string.argtypes = [LaprdusError]
    lib.laprdus_error_to_string.restype = ctypes.c_char_p

    # Voice selection functions
    lib.laprdus_get_voice_count.argtypes = []
    lib.laprdus_get_voice_count.restype = ctypes.c_uint32

    lib.laprdus_get_voice_info.argtypes = [
        ctypes.c_uint32,
        ctypes.POINTER(LaprdusVoiceInfo)
    ]
    lib.laprdus_get_voice_info.restype = LaprdusError

    lib.laprdus_get_voice_info_by_id.argtypes = [
        ctypes.c_char_p,
        ctypes.POINTER(LaprdusVoiceInfo)
    ]
    lib.laprdus_get_voice_info_by_id.restype = LaprdusError

    lib.laprdus_set_voice.argtypes = [
        LaprdusHandle,
        ctypes.c_char_p,
        ctypes.c_char_p
    ]
    lib.laprdus_set_voice.restype = LaprdusError

    lib.laprdus_get_current_voice.argtypes = [LaprdusHandle]
    lib.laprdus_get_current_voice.restype = ctypes.c_char_p

    lib.laprdus_get_default_voice.argtypes = []
    lib.laprdus_get_default_voice.restype = ctypes.c_char_p

    # Voices by language (2026-12-01): a voice's name in a language and
    # whether it speaks it. A library without them (none the add-on ships)
    # is treated as one where every voice speaks every language.
    if hasattr(lib, "laprdus_get_voice_name"):
        lib.laprdus_get_voice_name.argtypes = [ctypes.c_char_p, ctypes.c_char_p]
        lib.laprdus_get_voice_name.restype = ctypes.c_char_p
    if hasattr(lib, "laprdus_voice_speaks"):
        lib.laprdus_voice_speaks.argtypes = [ctypes.c_char_p, ctypes.c_char_p]
        lib.laprdus_voice_speaks.restype = ctypes.c_int
    # Whether a language can be spelled by the sounds of its letters
    # (2026-12-02). A library without it (none the add-on ships) is treated
    # as one that spells every language by sound.
    if hasattr(lib, "laprdus_language_spells_by_sound"):
        lib.laprdus_language_spells_by_sound.argtypes = [ctypes.c_char_p]
        lib.laprdus_language_spells_by_sound.restype = ctypes.c_int
    # Which of the three English accents a tag means (2026-12-08)
    if hasattr(lib, "laprdus_resolve_language"):
        lib.laprdus_resolve_language.argtypes = [ctypes.c_char_p, ctypes.c_char_p, ctypes.c_char_p]
        lib.laprdus_resolve_language.restype = ctypes.c_char_p

    # Language selection
    lib.laprdus_get_language_count.argtypes = []
    lib.laprdus_get_language_count.restype = ctypes.c_uint32

    lib.laprdus_get_language_info.argtypes = [
        ctypes.c_uint32,
        ctypes.POINTER(LaprdusLanguageInfo)
    ]
    lib.laprdus_get_language_info.restype = LaprdusError

    lib.laprdus_set_language.argtypes = [LaprdusHandle, ctypes.c_char_p]
    lib.laprdus_set_language.restype = LaprdusError

    lib.laprdus_get_language.argtypes = [LaprdusHandle]
    lib.laprdus_get_language.restype = ctypes.c_char_p

    # Dictionary functions
    lib.laprdus_load_dictionary.argtypes = [LaprdusHandle, ctypes.c_char_p]
    lib.laprdus_load_dictionary.restype = LaprdusError

    lib.laprdus_load_dictionary_from_memory.argtypes = [
        LaprdusHandle,
        ctypes.c_char_p,
        ctypes.c_size_t
    ]
    lib.laprdus_load_dictionary_from_memory.restype = LaprdusError

    lib.laprdus_clear_dictionary.argtypes = [LaprdusHandle]
    lib.laprdus_clear_dictionary.restype = None

    # Spelling dictionary functions
    lib.laprdus_load_spelling_dictionary.argtypes = [LaprdusHandle, ctypes.c_char_p]
    lib.laprdus_load_spelling_dictionary.restype = LaprdusError

    lib.laprdus_load_spelling_dictionary_from_memory.argtypes = [
        LaprdusHandle,
        ctypes.c_char_p,
        ctypes.c_size_t
    ]
    lib.laprdus_load_spelling_dictionary_from_memory.restype = LaprdusError

    lib.laprdus_clear_spelling_dictionary.argtypes = [LaprdusHandle]
    lib.laprdus_clear_spelling_dictionary.restype = None

    lib.laprdus_synthesize_spelled.argtypes = [
        LaprdusHandle,
        ctypes.c_char_p,
        ctypes.POINTER(ctypes.POINTER(ctypes.c_int16)),
        ctypes.POINTER(LaprdusAudioFormat)
    ]
    lib.laprdus_synthesize_spelled.restype = ctypes.c_int32

    lib.laprdus_synthesize_spelled_ex.argtypes = [
        LaprdusHandle,
        ctypes.c_char_p,
        ctypes.c_int,
        ctypes.POINTER(ctypes.c_uint32),
        ctypes.POINTER(ctypes.POINTER(ctypes.c_int16)),
        ctypes.POINTER(LaprdusAudioFormat)
    ]
    lib.laprdus_synthesize_spelled_ex.restype = ctypes.c_int32

    # Emoji dictionary functions
    lib.laprdus_load_emoji_dictionary.argtypes = [LaprdusHandle, ctypes.c_char_p]
    lib.laprdus_load_emoji_dictionary.restype = LaprdusError

    lib.laprdus_load_emoji_dictionary_from_memory.argtypes = [
        LaprdusHandle,
        ctypes.c_char_p,
        ctypes.c_size_t
    ]
    lib.laprdus_load_emoji_dictionary_from_memory.restype = LaprdusError

    lib.laprdus_set_emoji_enabled.argtypes = [LaprdusHandle, ctypes.c_int]
    lib.laprdus_set_emoji_enabled.restype = LaprdusError

    lib.laprdus_is_emoji_enabled.argtypes = [LaprdusHandle]
    lib.laprdus_is_emoji_enabled.restype = ctypes.c_int

    lib.laprdus_clear_emoji_dictionary.argtypes = [LaprdusHandle]
    lib.laprdus_clear_emoji_dictionary.restype = None

    # Append dictionary functions (for layering user dicts on top of internal)
    lib.laprdus_append_dictionary.argtypes = [LaprdusHandle, ctypes.c_char_p]
    lib.laprdus_append_dictionary.restype = LaprdusError

    lib.laprdus_append_spelling_dictionary.argtypes = [LaprdusHandle, ctypes.c_char_p]
    lib.laprdus_append_spelling_dictionary.restype = LaprdusError

    lib.laprdus_append_emoji_dictionary.argtypes = [LaprdusHandle, ctypes.c_char_p]
    lib.laprdus_append_emoji_dictionary.restype = LaprdusError

    # Accent lexicon of the formant voices (word stress, length and tone)
    lib.laprdus_load_accent_lexicon.argtypes = [LaprdusHandle, ctypes.c_char_p]
    lib.laprdus_load_accent_lexicon.restype = LaprdusError

    lib.laprdus_clear_accent_lexicon.argtypes = [LaprdusHandle]
    lib.laprdus_clear_accent_lexicon.restype = None

    # Every dictionary of a directory, with the files of single languages
    lib.laprdus_load_bundled_dictionaries.argtypes = [LaprdusHandle, ctypes.c_char_p]
    lib.laprdus_load_bundled_dictionaries.restype = LaprdusError

    lib.laprdus_load_user_dictionaries.argtypes = [LaprdusHandle, ctypes.c_char_p]
    lib.laprdus_load_user_dictionaries.restype = LaprdusError

    lib.laprdus_clear_user_dictionaries.argtypes = [LaprdusHandle]
    lib.laprdus_clear_user_dictionaries.restype = None

    lib.laprdus_get_accent_lexicon_report.argtypes = [LaprdusHandle]
    lib.laprdus_get_accent_lexicon_report.restype = ctypes.c_char_p

    # What the engine made of a hand-edited user dictionary (2026-12-15). A
    # library without it (none the add-on ships) has nothing to report.
    if hasattr(lib, "laprdus_get_user_dictionary_report"):
        lib.laprdus_get_user_dictionary_report.argtypes = [LaprdusHandle]
        lib.laprdus_get_user_dictionary_report.restype = ctypes.c_char_p

    # User dictionary utility functions
    lib.laprdus_user_dictionary_exists.argtypes = [ctypes.c_char_p]
    lib.laprdus_user_dictionary_exists.restype = ctypes.c_int

    lib.laprdus_get_user_dictionary_path.argtypes = [
        ctypes.c_char_p,
        ctypes.c_char_p,
        ctypes.c_size_t
    ]
    lib.laprdus_get_user_dictionary_path.restype = ctypes.c_size_t

    # Pause settings functions
    lib.laprdus_set_sentence_pause.argtypes = [LaprdusHandle, ctypes.c_uint32]
    lib.laprdus_set_sentence_pause.restype = LaprdusError

    lib.laprdus_set_comma_pause.argtypes = [LaprdusHandle, ctypes.c_uint32]
    lib.laprdus_set_comma_pause.restype = LaprdusError

    lib.laprdus_set_newline_pause.argtypes = [LaprdusHandle, ctypes.c_uint32]
    lib.laprdus_set_newline_pause.restype = LaprdusError

    lib.laprdus_get_sentence_pause.argtypes = [LaprdusHandle]
    lib.laprdus_get_sentence_pause.restype = ctypes.c_uint32

    lib.laprdus_get_comma_pause.argtypes = [LaprdusHandle]
    lib.laprdus_get_comma_pause.restype = ctypes.c_uint32

    lib.laprdus_get_newline_pause.argtypes = [LaprdusHandle]
    lib.laprdus_get_newline_pause.restype = ctypes.c_uint32

    lib.laprdus_set_spelling_pause.argtypes = [LaprdusHandle, ctypes.c_uint32]
    lib.laprdus_set_spelling_pause.restype = LaprdusError

    lib.laprdus_get_spelling_pause.argtypes = [LaprdusHandle]
    lib.laprdus_get_spelling_pause.restype = ctypes.c_uint32

    # Spelling mode and speed
    lib.laprdus_set_spelling_mode.argtypes = [LaprdusHandle, ctypes.c_int]
    lib.laprdus_set_spelling_mode.restype = LaprdusError

    lib.laprdus_get_spelling_mode.argtypes = [LaprdusHandle]
    lib.laprdus_get_spelling_mode.restype = ctypes.c_int

    lib.laprdus_set_spelling_speed.argtypes = [LaprdusHandle, ctypes.c_int]
    lib.laprdus_set_spelling_speed.restype = LaprdusError

    lib.laprdus_get_spelling_speed.argtypes = [LaprdusHandle]
    lib.laprdus_get_spelling_speed.restype = ctypes.c_int

    # Number mode functions
    lib.laprdus_set_number_mode.argtypes = [LaprdusHandle, ctypes.c_int]
    lib.laprdus_set_number_mode.restype = LaprdusError

    lib.laprdus_get_number_mode.argtypes = [LaprdusHandle]
    lib.laprdus_get_number_mode.restype = ctypes.c_int

# =============================================================================
# Public API Functions
# =============================================================================

def is_available():
    """Check if the LaprdusTTS library is available."""
    try:
        _load_library()
        return os.path.exists(_phonemes_path)
    except OSError:
        return False

def get_version():
    """Get the library version string."""
    lib = _load_library()
    version = lib.laprdus_get_version()
    if version:
        # Handle both Python 2 and 3
        if isinstance(version, bytes):
            return version.decode("utf-8")
        return version
    return "unknown"

def get_phonemes_path():
    """Get the path to the phonemes.bin file."""
    return _phonemes_path


def get_data_directory():
    """Get the directory containing voice data files."""
    return _voices_dir


def get_dictionaries_directory():
    """Get the directory containing dictionary files."""
    return _dicts_dir


def get_voice_count():
    """Get the number of available voices."""
    lib = _load_library()
    return lib.laprdus_get_voice_count()


def get_voice_info(index):
    """
    Get voice information by index.

    Args:
        index: Voice index (0 to count-1)

    Returns:
        dict with voice info, or None on failure
    """
    lib = _load_library()
    info = LaprdusVoiceInfo()
    result = lib.laprdus_get_voice_info(index, ctypes.byref(info))
    if result != LAPRDUS_OK:
        return None

    return _voice_info_to_dict(info)


def get_voice_info_by_id(voice_id):
    """
    Get voice information by ID.

    Args:
        voice_id: Voice ID string (e.g., "josip")

    Returns:
        dict with voice info, or None on failure
    """
    lib = _load_library()
    info = LaprdusVoiceInfo()

    if isinstance(voice_id, bytes):
        voice_id_bytes = voice_id
    else:
        voice_id_bytes = voice_id.encode("utf-8")

    result = lib.laprdus_get_voice_info_by_id(voice_id_bytes, ctypes.byref(info))
    if result != LAPRDUS_OK:
        return None

    return _voice_info_to_dict(info)


def _decode_str(s):
    """Decode a UTF-8 C string from the DLL (None stays None)."""
    if s is None:
        return None
    if isinstance(s, bytes):
        return s.decode("utf-8", errors="replace")
    return s


def _voice_info_to_dict(info):
    """Convert LaprdusVoiceInfo structure to Python dict."""
    return {
        "id": _decode_str(info.id),
        "display_name": _decode_str(info.display_name),
        "language_code": _decode_str(info.language_code),
        "language_lcid": info.language_lcid,
        "gender": _decode_str(info.gender),
        "age": _decode_str(info.age),
        "base_pitch": info.base_pitch,
        "base_voice_id": _decode_str(info.base_voice_id),
        "data_filename": _decode_str(info.data_filename),
    }


def _utf8(text):
    """A str as UTF-8 bytes for the library (None stays None)."""
    if text is None or isinstance(text, bytes):
        return text
    return text.encode("utf-8")


def get_voice_name(voice_id, language=None):
    """The name of a voice in a language ("Krešimir" for stojan in "hr",
    "Boštjan" for zvonko in "sl"), its native name for language None, and
    None for a language the voice does not speak (Josip in "sl")."""
    lib = _load_library()
    if not hasattr(lib, "laprdus_get_voice_name"):
        info = get_voice_info_by_id(voice_id)
        return info["display_name"] if info else None
    return _decode_str(lib.laprdus_get_voice_name(_utf8(voice_id), _utf8(language or None)))


def voice_speaks(voice_id, language):
    """Whether a voice speaks a language ("hr", "sl" ...): the recorded voices
    speak Croatian, Serbian and Bosnian, the others every language."""
    lib = _load_library()
    if not hasattr(lib, "laprdus_voice_speaks"):
        return True
    return lib.laprdus_voice_speaks(_utf8(voice_id), _utf8(language)) == 1


def language_spells_by_sound(language):
    """Whether the engine can spell a language ("hr", "pl" ...) by the sounds
    of its letters: only a language spelled phonemically (Croatian, Serbian,
    Bosnian, Slovenian). Polish is spelled by the letter names whatever the
    spelling mode says (the maintainer's rule of 2026-12-02)."""
    lib = _load_library()
    if not hasattr(lib, "laprdus_language_spells_by_sound"):
        return True
    return lib.laprdus_language_spells_by_sound(_utf8(language)) == 1


def resolve_language(tag, chosen_english=None, system_region=None):
    """The code of the language a tag means ("en-GB" for "en_GB", "hr-HR" for
    "hr"), or None for one the engine does not speak. English is three
    languages here, its reference accents: English with a region is the
    accent of that region, or the one nearest to it, and English alone ("en")
    is `chosen_english`, the English the user chose in the settings, else the
    accent of `system_region` ("US", "GB", "AU"), else American
    (laprdus_resolve_language)."""
    lib = _load_library()
    if not hasattr(lib, "laprdus_resolve_language"):
        return None
    return _decode_str(lib.laprdus_resolve_language(_utf8(tag), _utf8(chosen_english), _utf8(system_region)))


def system_region():
    """The region of the user's regional format in Windows ("GB" of "en-GB"),
    which says how the user writes a date; None where Windows does not say."""
    try:
        name = ctypes.create_unicode_buffer(85)
        if not ctypes.windll.kernel32.GetUserDefaultLocaleName(name, 85):
            return None
        for part in name.value.replace("_", "-").split("-")[1:]:
            if len(part) == 2 and part.isalpha():
                return part.upper()
    except Exception:
        pass
    return None


def get_default_voice():
    """Id of the default voice of every language ("zvonko")."""
    lib = _load_library()
    return _decode_str(lib.laprdus_get_default_voice()) or "zvonko"


def get_language_count():
    """Number of languages of the engine (5)."""
    lib = _load_library()
    return lib.laprdus_get_language_count()


def get_language_info(index):
    """
    Get language information by index (0 Croatian, 1 Serbian, 2 Bosnian, 3 Slovenian, 4 Polish, 5 Spanish).

    Returns:
        dict with keys code ("hr-HR"), short_code ("hr"), lcid,
        english_name ("Croatian") and native_name ("Hrvatski"),
        or None on failure
    """
    lib = _load_library()
    info = LaprdusLanguageInfo()
    result = lib.laprdus_get_language_info(index, ctypes.byref(info))
    if result != LAPRDUS_OK:
        return None
    return {
        "code": _decode_str(info.code),
        "short_code": _decode_str(info.short_code),
        "lcid": info.lcid,
        "english_name": _decode_str(info.english_name),
        "native_name": _decode_str(info.native_name),
    }


# =============================================================================
# User Dictionary Utility Functions
# =============================================================================

def user_dictionary_exists(filename):
    """Check if a user dictionary file exists in %APPDATA%/Laprdus/.

    Args:
        filename: Name of the dictionary file (e.g., "user.json").

    Returns:
        True if the file exists, False otherwise.
    """
    lib = _load_library()
    if isinstance(filename, bytes):
        filename_bytes = filename
    else:
        filename_bytes = filename.encode("utf-8")
    return bool(lib.laprdus_user_dictionary_exists(filename_bytes))


def get_user_dictionary_path(filename):
    """Get the full path to a user dictionary file.

    Args:
        filename: Name of the dictionary file (e.g., "user.json").

    Returns:
        Full path string, or None on failure.
    """
    lib = _load_library()
    if isinstance(filename, bytes):
        filename_bytes = filename
    else:
        filename_bytes = filename.encode("utf-8")

    buffer = ctypes.create_string_buffer(512)
    length = lib.laprdus_get_user_dictionary_path(filename_bytes, buffer, 512)
    if length > 0:
        return buffer.value.decode("utf-8", errors="replace")
    return None


# =============================================================================
# Engine Wrapper Class
# =============================================================================

class LaprdusEngine(object):
    """Python wrapper for the LaprdusTTS engine."""

    def __init__(self):
        """Create a new engine instance."""
        self._lib = _load_library()
        self._handle = self._lib.laprdus_create()
        if not self._handle:
            raise RuntimeError("Failed to create LaprdusTTS engine")
        self._initialized = False

    def initialize(self, phonemes_path=None):
        """Initialize the engine with phoneme data."""
        if phonemes_path is None:
            phonemes_path = _phonemes_path

        # Encode path for C API (Python 2/3 compatible)
        if isinstance(phonemes_path, bytes):
            path_bytes = phonemes_path
        else:
            path_bytes = phonemes_path.encode("utf-8")

        result = self._lib.laprdus_init_from_file(
            self._handle,
            path_bytes,
            None,  # No encryption key
            0
        )

        if result != LAPRDUS_OK:
            error_msg = self._get_error_message()
            raise RuntimeError("Failed to initialize engine: %s" % error_msg)

        self._initialized = True
        return True

    def is_initialized(self):
        """Check if the engine is initialized."""
        return self._initialized and bool(self._lib.laprdus_is_initialized(self._handle))

    def set_speed(self, speed):
        """Set speech speed (0.5 to 4.0, default 1.0).

        The formant voices multiply it by the acceleration setting.
        """
        result = self._lib.laprdus_set_speed(self._handle, ctypes.c_float(speed))
        return result == LAPRDUS_OK

    def set_pitch(self, pitch):
        """Set voice character pitch (0.25 to 4.0, default 1.0).

        This shifts formants and changes voice character.
        Used for derived voices (child, grandma, grandpa).
        For user pitch preference, use set_user_pitch instead.
        """
        result = self._lib.laprdus_set_pitch(self._handle, ctypes.c_float(pitch))
        return result == LAPRDUS_OK

    def set_user_pitch(self, pitch):
        """Set user pitch preference (0.5 to 2.0, default 1.0; formant voices 0.25 to 4.0).

        This preserves formants and keeps the voice character.
        Use this for user-controlled pitch adjustment (NVDA pitch slider).
        No chipmunk effect at higher pitches.
        """
        result = self._lib.laprdus_set_user_pitch(self._handle, ctypes.c_float(pitch))
        return result == LAPRDUS_OK

    def set_volume(self, volume):
        """Set volume (0.0 to 1.0, default 1.0)."""
        result = self._lib.laprdus_set_volume(self._handle, ctypes.c_float(volume))
        return result == LAPRDUS_OK

    def set_volume_boost(self, value):
        """Set the volume boost of every voice (0 to 100, default 50 = the
        level as it is; lower is quieter, 75 louder without distortion, 100
        the loudest, which distorts). The volume still scales the result."""
        result = self._lib.laprdus_set_volume_boost(self._handle, ctypes.c_int(int(value)))
        return result == LAPRDUS_OK

    def get_volume_boost(self):
        """The volume boost, 0 to 100."""
        return self._lib.laprdus_get_volume_boost(self._handle)

    def set_inflection_level(self, level):
        """Set the inflection level (0.0 to 1.0) of every voice.

        0.0 is a monotone, 0.5 (default) the measured pitch movements,
        1.0 twice those movements.
        """
        result = self._lib.laprdus_set_inflection_level(self._handle, ctypes.c_float(level))
        return result == LAPRDUS_OK

    def get_inflection_level(self):
        """Get the inflection level of the formant voices (0.0 to 1.0)."""
        return float(self._lib.laprdus_get_inflection_level(self._handle))

    def set_acceleration(self, acceleration):
        """Set the acceleration (0.5 to 3.0, default 1.0) of every voice.

        Multiplies the speech speed, so the top of NVDA's rate slider
        reaches a higher (or lower) rate.
        """
        result = self._lib.laprdus_set_acceleration(self._handle, ctypes.c_float(acceleration))
        return result == LAPRDUS_OK

    def get_acceleration(self):
        """Get the acceleration of the formant voices."""
        return float(self._lib.laprdus_get_acceleration(self._handle))

    # Voice quality (0-100 each, default 50 = the voice as it is), after
    # synthesizer A's voice parameters; the engine clamps the value

    def set_head_size(self, value):
        """Set the head size: the length of the vocal tract, 0 40 %
        longer (formants x0.71), 100 30 % shorter (formants x1.4).
        Every voice."""
        result = self._lib.laprdus_set_head_size(self._handle, int(value))
        return result == LAPRDUS_OK

    def get_head_size(self):
        """Get the head size (0-100)."""
        return int(self._lib.laprdus_get_head_size(self._handle))

    def set_breathiness(self, value):
        """Set the breathiness: 0 a pressed, hard voice without breath, 50 the
        voice as it is, 100 a whisper. Formant voices."""
        result = self._lib.laprdus_set_breathiness(self._handle, int(value))
        return result == LAPRDUS_OK

    def get_breathiness(self):
        """Get the breathiness (0-100)."""
        return int(self._lib.laprdus_get_breathiness(self._handle))

    def set_roughness(self, value):
        """Set the roughness (jitter and shimmer): 0 none, 100 eight times
        the voice's own and, above 50, a rasp. Formant voices."""
        result = self._lib.laprdus_set_roughness(self._handle, int(value))
        return result == LAPRDUS_OK

    def get_roughness(self):
        """Get the roughness (0-100)."""
        return int(self._lib.laprdus_get_roughness(self._handle))

    def set_brightness(self, value):
        """Set the brightness of the tone: 0 dull, 100 sharp. Every voice
        (the formant voices through the source, the recorded voices through
        a tilt around 1.5 kHz)."""
        result = self._lib.laprdus_set_brightness(self._handle, int(value))
        return result == LAPRDUS_OK

    def get_brightness(self):
        """Get the brightness (0-100)."""
        return int(self._lib.laprdus_get_brightness(self._handle))

    def set_bass(self, value):
        """Set the bass: a shelf below 200 Hz, -12 dB at 0, +12 dB at 100;
        50 leaves the sound as it is. Every voice."""
        return self._lib.laprdus_set_bass(self._handle, int(value)) == LAPRDUS_OK

    def get_bass(self):
        """Get the bass (0-100)."""
        return int(self._lib.laprdus_get_bass(self._handle))

    def set_mid(self, value):
        """Set the midrange: a peak at 1 kHz (half of it at 500 Hz and
        2 kHz), -12 dB at 0, +12 dB at 100; 50 leaves the sound as it is.
        Every voice."""
        return self._lib.laprdus_set_mid(self._handle, int(value)) == LAPRDUS_OK

    def get_mid(self):
        """Get the midrange (0-100)."""
        return int(self._lib.laprdus_get_mid(self._handle))

    def set_treble(self, value):
        """Set the treble: a shelf above 4 kHz, -12 dB at 0, +12 dB at
        100; 50 leaves the sound as it is. Every voice."""
        return self._lib.laprdus_set_treble(self._handle, int(value)) == LAPRDUS_OK

    def get_treble(self):
        """Get the treble (0-100)."""
        return int(self._lib.laprdus_get_treble(self._handle))

    def get_nominal_wpm(self, voice_id=None):
        """Words per minute of a voice at speed 1.0 and acceleration 1.0."""
        arg = voice_id.encode('utf-8') if voice_id else None
        return float(self._lib.laprdus_get_nominal_wpm(arg))

    def synthesize(self, text):
        """
        Synthesize text to audio samples.

        Args:
            text: Text to synthesize (str or unicode)

        Returns:
            tuple: (samples as bytes, sample_rate, bits_per_sample, channels)
                   or None on failure
        """
        if not self._initialized:
            return None

        # Encode text for C API
        if isinstance(text, bytes):
            text_bytes = text
        else:
            text_bytes = text.encode("utf-8", "ignore")

        # Prepare output parameters
        samples_ptr = ctypes.POINTER(ctypes.c_int16)()
        audio_format = LaprdusAudioFormat()

        # Call synthesis
        num_samples = self._lib.laprdus_synthesize(
            self._handle,
            text_bytes,
            ctypes.byref(samples_ptr),
            ctypes.byref(audio_format)
        )

        if num_samples <= 0:
            return None

        try:
            # Copy samples to Python bytes
            # Each sample is 2 bytes (int16)
            samples_bytes = ctypes.string_at(
                samples_ptr,
                num_samples * 2
            )

            return (
                samples_bytes,
                audio_format.sample_rate,
                audio_format.bits_per_sample,
                audio_format.channels
            )
        finally:
            # Free the C-allocated buffer
            self._lib.laprdus_free_buffer(samples_ptr)

    def synthesize_streaming(self, text, on_audio, continues=False):
        """
        Synthesize text and hand the audio over clause by clause, as soon as
        each clause is rendered: the first sound of a long text does not wait
        for the rest, and a stop does not wait for it either.

        The text is plain text whatever it looks like: NVDA gives its
        instructions as commands, and a text that is an SSML document is one
        the user is reading, as in an editor.

        Args:
            text: Text to synthesize (str or bytes)
            on_audio: called with the samples of each clause as bytes
                (16-bit mono at the default sample rate); a true result
                stops the synthesis
            continues: whether the text goes on the utterance of the text
                before it, so that its voice tags still hold

        Returns:
            True when the whole text was handed over, False when on_audio or
            cancel() stopped it, None on failure
        """
        if not self._initialized:
            return None
        # Half an emoji, which is left of one where a program cuts a name short, is
        # no character and goes. Until 2026-12-29 it was an error here, and nothing of
        # the text was spoken (ISSUES.md I-284). A question mark in its place would
        # make a question of the text.
        text_bytes = text if isinstance(text, bytes) else text.encode("utf-8", "ignore")
        failure = []

        def callback(samples, count, _user_data):
            try:
                return 1 if on_audio(ctypes.string_at(samples, count * 2)) else 0
            except Exception as e:  # an exception must not cross the library
                failure.append(e)
                return 1

        # Kept in a local for the length of the call: the library must not
        # call a collected callback
        c_callback = LaprdusAudioCallback(callback)
        if hasattr(self._lib, "laprdus_synthesize_streaming_ex"):
            flags = LAPRDUS_TEXT_PLAIN | (LAPRDUS_TEXT_CONTINUES if continues else 0)
            result = self._lib.laprdus_synthesize_streaming_ex(
                self._handle, text_bytes, flags, 0, c_callback, None)
        else:
            result = self._lib.laprdus_synthesize_streaming(self._handle, text_bytes, 0, c_callback, None)
        if failure:
            raise failure[0]
        if result == LAPRDUS_ERROR_CANCELLED:
            return False
        return True if result >= 0 else None

    def cancel(self):
        """Stop the synthesis under way. The one call that may come from
        another thread than the one that synthesizes."""
        self._lib.laprdus_cancel(self._handle)

    def set_voice(self, voice_id, data_directory=None):
        """
        Set the active voice.

        Args:
            voice_id: Voice ID string (e.g., "josip")
            data_directory: Directory containing voice .bin files (defaults to voices dir)

        Returns:
            True on success, False on failure
        """
        if data_directory is None:
            data_directory = _voices_dir

        if isinstance(voice_id, bytes):
            voice_id_bytes = voice_id
        else:
            voice_id_bytes = voice_id.encode("utf-8")

        if isinstance(data_directory, bytes):
            dir_bytes = data_directory
        else:
            dir_bytes = data_directory.encode("utf-8")

        result = self._lib.laprdus_set_voice(
            self._handle,
            voice_id_bytes,
            dir_bytes
        )

        if result == LAPRDUS_OK:
            self._initialized = True
            return True
        return False

    def get_current_voice(self):
        """
        Get the currently active voice ID.

        Returns:
            Voice ID string, or None if no voice is set
        """
        result = self._lib.laprdus_get_current_voice(self._handle)
        if result:
            if isinstance(result, bytes):
                return result.decode("utf-8", errors="replace")
            return result
        return None

    def set_language(self, language):
        """
        Set the language the current voice, and every voice set after it,
        speaks: letter-to-sound rules, accent lexicon, letter names when
        spelling and number words. A voice that does not speak it is spoken for by Zvonko.

        Args:
            language: A tag or name in any case ("hr", "hr-HR", "hr_HR",
                "sr", "sr-Latn", "bs", "sl", "Croatian", ...). None or "" returns
                to the voice's native language, now and after later voice
                changes.

        Returns:
            True on success, False for an unknown tag
        """
        if language is None:
            language_bytes = None
        elif isinstance(language, bytes):
            language_bytes = language
        else:
            language_bytes = language.encode("utf-8")

        result = self._lib.laprdus_set_language(self._handle, language_bytes)
        return result == LAPRDUS_OK

    def get_language(self):
        """
        Language spoken at the moment.

        Returns:
            "hr-HR", "sr-RS", "bs-BA" or "sl-SI", or None for an invalid handle
        """
        return _decode_str(self._lib.laprdus_get_language(self._handle))

    def load_dictionary(self, dictionary_path=None):
        """
        Load a pronunciation dictionary from a JSON file.

        Args:
            dictionary_path: Path to dictionary file (defaults to dictionaries/internal.json)

        Returns:
            True on success, False on failure
        """
        if dictionary_path is None:
            dictionary_path = os.path.join(_dicts_dir, "internal.json")

        if not os.path.exists(dictionary_path):
            return False

        if isinstance(dictionary_path, bytes):
            path_bytes = dictionary_path
        else:
            path_bytes = dictionary_path.encode("utf-8")

        result = self._lib.laprdus_load_dictionary(self._handle, path_bytes)
        return result == LAPRDUS_OK

    def clear_dictionary(self):
        """Clear all entries from the pronunciation dictionary."""
        self._lib.laprdus_clear_dictionary(self._handle)

    def load_spelling_dictionary(self, dictionary_path=None):
        """
        Load a spelling dictionary from a JSON file.

        Args:
            dictionary_path: Path to spelling dictionary file (defaults to dictionaries/spelling.json)

        Returns:
            True on success, False on failure
        """
        if dictionary_path is None:
            dictionary_path = os.path.join(_dicts_dir, "spelling.json")

        if not os.path.exists(dictionary_path):
            return False

        if isinstance(dictionary_path, bytes):
            path_bytes = dictionary_path
        else:
            path_bytes = dictionary_path.encode("utf-8")

        result = self._lib.laprdus_load_spelling_dictionary(self._handle, path_bytes)
        return result == LAPRDUS_OK

    def clear_spelling_dictionary(self):
        """Clear all entries from the spelling dictionary."""
        self._lib.laprdus_clear_spelling_dictionary(self._handle)

    def synthesize_spelled(self, text, final_pause=True):
        """
        Synthesize text in spelling mode (character by character).

        Args:
            text: Text to spell (str or unicode)
            final_pause: Whether the silence that follows every spelled
                character (the spelling pause plus the spelling speed's share
                of the character's duration) is appended after the last one
                too. The driver passes False and adds that silence itself only
                when another character or ordinary speech follows, so that a
                BreakCommand from NVDA (its delayed character descriptions)
                alone sets the gap after a character.

        Returns:
            tuple: (samples as bytes, sample_rate, bits_per_sample, channels,
                    final_pause_ms), where final_pause_ms is the length of
                    that final silence whether or not it was appended,
                    or None on failure
        """
        if not self._initialized:
            return None

        # Encode text for C API
        if isinstance(text, bytes):
            text_bytes = text
        else:
            text_bytes = text.encode("utf-8", "ignore")

        # Prepare output parameters
        samples_ptr = ctypes.POINTER(ctypes.c_int16)()
        audio_format = LaprdusAudioFormat()
        final_pause_ms = ctypes.c_uint32(0)

        # Call spelling synthesis
        num_samples = self._lib.laprdus_synthesize_spelled_ex(
            self._handle,
            text_bytes,
            1 if final_pause else 0,
            ctypes.byref(final_pause_ms),
            ctypes.byref(samples_ptr),
            ctypes.byref(audio_format)
        )

        if num_samples <= 0:
            return None

        try:
            # Copy samples to Python bytes
            samples_bytes = ctypes.string_at(
                samples_ptr,
                num_samples * 2
            )

            return (
                samples_bytes,
                audio_format.sample_rate,
                audio_format.bits_per_sample,
                audio_format.channels,
                int(final_pause_ms.value),
            )
        finally:
            # Free the C buffer
            self._lib.laprdus_free_buffer(samples_ptr)

    def _get_error_message(self):
        """Get the last error message."""
        msg = self._lib.laprdus_get_error_message(self._handle)
        if msg:
            if isinstance(msg, bytes):
                return msg.decode("utf-8", errors="replace")
            return msg
        return "Unknown error"

    # =========================================================================
    # Emoji Dictionary Methods
    # =========================================================================

    def load_emoji_dictionary(self, dictionary_path=None):
        """
        Load an emoji dictionary from a JSON file.

        Args:
            dictionary_path: Path to emoji dictionary file (defaults to dictionaries/emoji.json)

        Returns:
            True on success, False on failure
        """
        if dictionary_path is None:
            dictionary_path = os.path.join(_dicts_dir, "emoji.json")

        if not os.path.exists(dictionary_path):
            return False

        if isinstance(dictionary_path, bytes):
            path_bytes = dictionary_path
        else:
            path_bytes = dictionary_path.encode("utf-8")

        result = self._lib.laprdus_load_emoji_dictionary(self._handle, path_bytes)
        return result == LAPRDUS_OK

    def set_emoji_enabled(self, enabled):
        """Enable or disable emoji processing.

        When enabled, emojis are converted to their text descriptions.
        Disabled by default.
        """
        result = self._lib.laprdus_set_emoji_enabled(
            self._handle,
            1 if enabled else 0
        )
        return result == LAPRDUS_OK

    def is_emoji_enabled(self):
        """Check if emoji processing is enabled."""
        return bool(self._lib.laprdus_is_emoji_enabled(self._handle))

    def clear_emoji_dictionary(self):
        """Clear all entries from the emoji dictionary."""
        self._lib.laprdus_clear_emoji_dictionary(self._handle)

    # =========================================================================
    # Append Dictionary Methods (for user dictionaries)
    # =========================================================================

    def append_dictionary(self, dictionary_path):
        """Append pronunciation dictionary entries from a JSON file.
        Keeps existing (internal) entries and adds new ones.

        Args:
            dictionary_path: Path to the user dictionary JSON file.

        Returns:
            True on success, False on failure
        """
        if not os.path.exists(dictionary_path):
            return False

        if isinstance(dictionary_path, bytes):
            path_bytes = dictionary_path
        else:
            path_bytes = dictionary_path.encode("utf-8")

        result = self._lib.laprdus_append_dictionary(self._handle, path_bytes)
        return result == LAPRDUS_OK

    def append_spelling_dictionary(self, dictionary_path):
        """Append spelling dictionary entries from a JSON file.
        Keeps existing (internal) entries and adds new ones.

        Args:
            dictionary_path: Path to the user spelling dictionary JSON file.

        Returns:
            True on success, False on failure
        """
        if not os.path.exists(dictionary_path):
            return False

        if isinstance(dictionary_path, bytes):
            path_bytes = dictionary_path
        else:
            path_bytes = dictionary_path.encode("utf-8")

        result = self._lib.laprdus_append_spelling_dictionary(self._handle, path_bytes)
        return result == LAPRDUS_OK

    def append_emoji_dictionary(self, dictionary_path):
        """Append emoji dictionary entries from a JSON file.
        Keeps existing (internal) entries and adds new ones.

        Args:
            dictionary_path: Path to the user emoji dictionary JSON file.

        Returns:
            True on success, False on failure
        """
        if not os.path.exists(dictionary_path):
            return False

        if isinstance(dictionary_path, bytes):
            path_bytes = dictionary_path
        else:
            path_bytes = dictionary_path.encode("utf-8")

        result = self._lib.laprdus_append_emoji_dictionary(self._handle, path_bytes)
        return result == LAPRDUS_OK

    # =========================================================================
    # Accent Lexicon Methods (formant voices)
    # =========================================================================

    def load_accent_lexicon(self, lexicon_path):
        """Load the user's accent lexicon (accents.json), replacing the
        current one. Only the formant voices use it; it is kept across voice
        changes.

        Args:
            lexicon_path: Path to the accent lexicon JSON file.

        Returns:
            True if at least one entry was accepted, False otherwise
        """
        if not os.path.exists(lexicon_path):
            return False

        if isinstance(lexicon_path, bytes):
            path_bytes = lexicon_path
        else:
            path_bytes = lexicon_path.encode("utf-8")

        result = self._lib.laprdus_load_accent_lexicon(self._handle, path_bytes)
        return result == LAPRDUS_OK

    def clear_accent_lexicon(self):
        """Remove the user's accent lexicon."""
        self._lib.laprdus_clear_accent_lexicon(self._handle)

    def load_bundled_dictionaries(self, directory=None):
        """
        Load every bundled dictionary of a directory (the add-on's
        dictionaries folder by default): internal.json, spelling.json and
        emoji.json, each with the files of single languages next to it
        (internal_sl.json, emoji_sl.json). Replaces the bundled entries.

        Returns:
            True when the three were loaded
        """
        if directory is None:
            directory = _dicts_dir
        if not isinstance(directory, bytes):
            directory = directory.encode("utf-8")
        return self._lib.laprdus_load_bundled_dictionaries(self._handle, directory) == LAPRDUS_OK

    def load_user_dictionaries(self, directory=None):
        """
        Load the user's dictionaries of a directory (the configuration
        directory, %APPDATA%\\Laprdus, by default): user.json,
        spelling.json, emoji.json and accents.json, each with the files of
        single languages (user_sl.json, accents_hr.json). They replace the
        user's entries loaded before.

        Returns:
            True on success
        """
        if directory is not None and not isinstance(directory, bytes):
            directory = directory.encode("utf-8")
        return self._lib.laprdus_load_user_dictionaries(self._handle, directory) == LAPRDUS_OK

    def clear_user_dictionaries(self):
        """Remove the user's dictionaries of every kind and language."""
        self._lib.laprdus_clear_user_dictionaries(self._handle)

    def get_accent_lexicon_report(self):
        """What the last accent lexicon load accepted and rejected."""
        report = self._lib.laprdus_get_accent_lexicon_report(self._handle)
        return report.decode("utf-8", errors="replace") if report else ""

    def get_user_dictionary_report(self):
        """The user's pronunciation, spelling and emoji files of the last
        load that were not JSON, with what was wrong and how many entries
        of each were read; "" when every file was read whole."""
        if not hasattr(self._lib, "laprdus_get_user_dictionary_report"):
            return ""
        report = self._lib.laprdus_get_user_dictionary_report(self._handle)
        return report.decode("utf-8", errors="replace") if report else ""

    # =========================================================================
    # Pause Settings Methods
    # =========================================================================

    def set_sentence_pause(self, pause_ms):
        """Set pause duration after sentence-ending punctuation (. ! ?).

        Args:
            pause_ms: Pause duration in milliseconds (0-2000)

        Returns:
            True on success, False on failure
        """
        result = self._lib.laprdus_set_sentence_pause(
            self._handle,
            ctypes.c_uint32(pause_ms)
        )
        return result == LAPRDUS_OK

    def get_sentence_pause(self):
        """Get the sentence pause duration in milliseconds."""
        return self._lib.laprdus_get_sentence_pause(self._handle)

    def set_comma_pause(self, pause_ms):
        """Set pause duration after commas.

        Args:
            pause_ms: Pause duration in milliseconds (0-2000)

        Returns:
            True on success, False on failure
        """
        result = self._lib.laprdus_set_comma_pause(
            self._handle,
            ctypes.c_uint32(pause_ms)
        )
        return result == LAPRDUS_OK

    def get_comma_pause(self):
        """Get the comma pause duration in milliseconds."""
        return self._lib.laprdus_get_comma_pause(self._handle)

    def set_newline_pause(self, pause_ms):
        """Set pause duration at line breaks.

        Args:
            pause_ms: Pause duration in milliseconds (0-2000)

        Returns:
            True on success, False on failure
        """
        result = self._lib.laprdus_set_newline_pause(
            self._handle,
            ctypes.c_uint32(pause_ms)
        )
        return result == LAPRDUS_OK

    def set_word_pause(self, pause_ms):
        """Set the pause between words.

        Args:
            pause_ms: Pause duration in milliseconds (0-2000, 0: none)

        Returns:
            True on success, False on failure
        """
        if not hasattr(self._lib, "laprdus_set_word_pause"):
            return False
        return self._lib.laprdus_set_word_pause(self._handle, ctypes.c_uint32(pause_ms)) == LAPRDUS_OK

    def get_word_pause(self):
        """Get the pause between words in milliseconds."""
        if not hasattr(self._lib, "laprdus_get_word_pause"):
            return 0
        return self._lib.laprdus_get_word_pause(self._handle)

    def set_voice_tags(self, enabled):
        """Follow the voice tags of a text (`vs75, `vb60), or read them out.

        Returns:
            True on success, False on failure
        """
        if not hasattr(self._lib, "laprdus_set_voice_tags"):
            return False
        return self._lib.laprdus_set_voice_tags(self._handle, 1 if enabled else 0) == LAPRDUS_OK

    def note_host_pause(self):
        """Tell the engine that a silence of the driver's own is played now,
        between the last text and one that goes on it: the pause between
        words is not added to it. (The -1: it is as long as it has to be.)
        Older DLLs do not have the function.
        """
        if not hasattr(self._lib, "laprdus_note_host_pause"):
            return False
        return self._lib.laprdus_note_host_pause(self._handle, -1) == LAPRDUS_OK

    def get_voice_tags(self):
        """Whether the voice tags of a text are followed."""
        if not hasattr(self._lib, "laprdus_get_voice_tags"):
            return False
        return bool(self._lib.laprdus_get_voice_tags(self._handle))

    def get_newline_pause(self):
        """Get the newline pause duration in milliseconds."""
        return self._lib.laprdus_get_newline_pause(self._handle)

    def set_spelling_pause(self, pause_ms):
        """Set pause duration between spelled characters.

        Args:
            pause_ms: Pause duration in milliseconds (0-2000)

        Returns:
            True on success, False on failure
        """
        result = self._lib.laprdus_set_spelling_pause(
            self._handle,
            ctypes.c_uint32(pause_ms)
        )
        return result == LAPRDUS_OK

    def get_spelling_pause(self):
        """Get the spelling pause duration in milliseconds."""
        return self._lib.laprdus_get_spelling_pause(self._handle)

    # =========================================================================
    # Number Mode Methods
    # =========================================================================

    def set_spelling_mode(self, letter_sounds):
        """Choose how spelled letters are read.

        Args:
            letter_sounds: False for letter names (be, ce, de), True for the
                letters' sounds (b, c, d)

        Returns:
            True on success, False on failure
        """
        result = self._lib.laprdus_set_spelling_mode(self._handle, 1 if letter_sounds else 0)
        return result == LAPRDUS_OK

    def get_spelling_mode(self):
        """True when letters are spelled by their sounds, False by their
        names."""
        return bool(self._lib.laprdus_get_spelling_mode(self._handle))

    def get_spelling_speed(self):
        """Get the spelling speed (0-100)."""
        return int(self._lib.laprdus_get_spelling_speed(self._handle))

    def set_spelling_speed(self, percent):
        """Set the speed of spelled characters.

        Args:
            percent: 0-100, default 50; lower adds longer pauses after each
                character, 100 adds no extra pause. Speech rate is unchanged.

        Returns:
            True on success, False on failure
        """
        result = self._lib.laprdus_set_spelling_speed(self._handle, int(percent))
        return result == LAPRDUS_OK

    def set_number_mode(self, mode):
        """Set number processing mode.

        Args:
            mode: 0 for whole numbers (default), 1 for digit-by-digit

        Returns:
            True on success, False on failure
        """
        result = self._lib.laprdus_set_number_mode(self._handle, ctypes.c_int(mode))
        return result == LAPRDUS_OK

    def get_number_mode(self):
        """Get the current number processing mode.

        Returns:
            0 for whole numbers, 1 for digit-by-digit
        """
        return self._lib.laprdus_get_number_mode(self._handle)

    def destroy(self):
        """Destroy the engine and free resources."""
        if self._handle:
            self._lib.laprdus_destroy(self._handle)
            self._handle = None
            self._initialized = False

    def __del__(self):
        """Destructor to ensure cleanup."""
        self.destroy()

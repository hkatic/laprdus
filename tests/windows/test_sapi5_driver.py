"""Drives the SAPI5 driver (laprd64.dll / laprd32.dll) through COM, unregistered.

The class factory is taken straight from the library (DllGetClassObject), so
nothing is registered and the installed driver, if any, is not involved. The
engine gets a voice token made for the test under HKEY_CURRENT_USER (removed
afterwards) and a site implemented here that collects the audio: nothing is
played. APPDATA points at an empty folder, so the user's settings.json is
neither read nor written (the engine writes a default one into that folder).

    cargo xtask windows
    python tests/windows/test_sapi5_driver.py [path to the DLL]
    python tests/windows/test_sapi5_driver.py --hashes [path to the DLL]

--hashes prints a hash of the audio of every case without per-fragment
prosody instead of checking anything: run it with an older and a newer DLL
to see that a change left that audio as it was.

Needs comtypes (pip install comtypes) and a Python of the DLL's bitness.
"""

import ctypes
import hashlib
import json
import os
import pathlib
import struct
import sys
import tempfile
import time
from ctypes import POINTER, Structure, byref, c_int, c_int16, c_long, c_ulong, c_ulonglong, c_ushort, c_void_p, c_wchar_p

ROOT = pathlib.Path(__file__).resolve().parents[2]
BITS = struct.calcsize("P") * 8
ARGUMENTS = [argument for argument in sys.argv[1:] if not argument.startswith("--")]
HASHES = "--hashes" in sys.argv[1:]
DLL = pathlib.Path(ARGUMENTS[0]) if ARGUMENTS else ROOT / "dist" / ("windows-x64" if BITS == 64 else "windows-x86") / f"laprd{BITS}.dll"

SCRATCH = tempfile.mkdtemp(prefix="laprdus_sapi_test_")
os.environ["APPDATA"] = SCRATCH

import comtypes  # noqa: E402
from comtypes import COMMETHOD, GUID, HRESULT, STDMETHOD, COMObject, IUnknown  # noqa: E402

TOKEN_ID = "HKEY_CURRENT_USER\\Software\\LaprdusDriverTest\\Token"
CLSID_LAPRDUS = GUID("{D4B5A4E1-8B5C-4C5D-9E6F-1A2B3C4D5E6F}")
CLSID_SP_OBJECT_TOKEN = GUID("{EF411752-3736-4CB4-9C8C-8EF4CCB58EFE}")
SPDFID_WAVE_FORMAT_EX = GUID("{C31ADBAE-527F-4FF5-A230-F62BB61FF70C}")
SPVA_SPEAK, SPVA_SILENCE, SPVA_SPELL_OUT, SPVA_BOOKMARK, SPVA_PARSE_UNKNOWN_TAG = 0, 1, 4, 3, 6
SPEI_TTS_BOOKMARK, SPET_LPARAM_IS_STRING = 4, 4
SPVES_ABORT = 1


class WAVEFORMATEX(Structure):
    _pack_ = 1
    _fields_ = [("wFormatTag", c_ushort), ("nChannels", c_ushort), ("nSamplesPerSec", c_ulong),
                ("nAvgBytesPerSec", c_ulong), ("nBlockAlign", c_ushort), ("wBitsPerSample", c_ushort),
                ("cbSize", c_ushort)]


class SPVPITCH(Structure):
    _fields_ = [("MiddleAdj", c_long), ("RangeAdj", c_long)]


class SPVCONTEXT(Structure):
    _fields_ = [("pCategory", c_wchar_p), ("pBefore", c_wchar_p), ("pAfter", c_wchar_p)]


class SPVSTATE(Structure):
    _fields_ = [("eAction", c_int), ("LangID", c_ushort), ("wReserved", c_ushort), ("EmphAdj", c_long),
                ("RateAdj", c_long), ("Volume", c_ulong), ("PitchAdj", SPVPITCH), ("SilenceMSecs", c_ulong),
                ("pPhoneIds", c_void_p), ("ePartOfSpeech", c_int), ("Context", SPVCONTEXT)]


class SPVTEXTFRAG(Structure):
    pass


class SPEVENT(Structure):
    _fields_ = [("eEventId", c_ushort), ("elParamType", c_ushort), ("ulStreamNum", c_ulong),
                ("ullAudioStreamOffset", c_ulonglong), ("wParam", ctypes.c_size_t), ("lParam", c_void_p)]


SPVTEXTFRAG._fields_ = [("pNext", POINTER(SPVTEXTFRAG)), ("State", SPVSTATE), ("pTextStart", c_wchar_p),
                        ("ulTextLen", c_ulong), ("ulTextSrcOffset", c_ulong)]


class IClassFactory(IUnknown):
    _iid_ = GUID("{00000001-0000-0000-C000-000000000046}")
    _methods_ = [
        STDMETHOD(HRESULT, "CreateInstance", [c_void_p, POINTER(GUID), POINTER(c_void_p)]),
        STDMETHOD(HRESULT, "LockServer", [c_int]),
    ]


class ISpDataKey(IUnknown):
    _iid_ = GUID("{14056581-E16C-11D2-BB90-00C04F8EE6C0}")
    _methods_ = [
        STDMETHOD(HRESULT, "SetData", [c_wchar_p, c_ulong, c_void_p]),
        STDMETHOD(HRESULT, "GetData", [c_wchar_p, POINTER(c_ulong), c_void_p]),
        STDMETHOD(HRESULT, "SetStringValue", [c_wchar_p, c_wchar_p]),
        STDMETHOD(HRESULT, "GetStringValue", [c_wchar_p, POINTER(c_void_p)]),
        STDMETHOD(HRESULT, "SetDWORD", [c_wchar_p, c_ulong]),
        STDMETHOD(HRESULT, "GetDWORD", [c_wchar_p, POINTER(c_ulong)]),
        STDMETHOD(HRESULT, "OpenKey", [c_wchar_p, POINTER(c_void_p)]),
        STDMETHOD(HRESULT, "CreateKey", [c_wchar_p, POINTER(c_void_p)]),
        STDMETHOD(HRESULT, "DeleteKey", [c_wchar_p]),
        STDMETHOD(HRESULT, "DeleteValue", [c_wchar_p]),
        STDMETHOD(HRESULT, "EnumKeys", [c_ulong, POINTER(c_void_p)]),
        STDMETHOD(HRESULT, "EnumValues", [c_ulong, POINTER(c_void_p)]),
    ]


class ISpObjectToken(ISpDataKey):
    _iid_ = GUID("{14056589-E16C-11D2-BB90-00C04F8EE6C0}")
    _methods_ = [
        STDMETHOD(HRESULT, "SetId", [c_wchar_p, c_wchar_p, c_int]),
        STDMETHOD(HRESULT, "GetId", [POINTER(c_void_p)]),
        STDMETHOD(HRESULT, "GetCategory", [POINTER(c_void_p)]),
        STDMETHOD(HRESULT, "CreateInstance", [c_void_p, c_ulong, POINTER(GUID), POINTER(c_void_p)]),
        STDMETHOD(HRESULT, "GetStorageFileName", [POINTER(GUID), c_wchar_p, c_wchar_p, c_ulong, POINTER(c_void_p)]),
        STDMETHOD(HRESULT, "RemoveStorageFileName", [POINTER(GUID), c_wchar_p, c_int]),
        STDMETHOD(HRESULT, "Remove", [POINTER(GUID)]),
    ]


class ISpObjectWithToken(IUnknown):
    _iid_ = GUID("{5B559F40-E952-11D2-BB91-00C04F8EE6C0}")
    _methods_ = [
        STDMETHOD(HRESULT, "SetObjectToken", [POINTER(ISpObjectToken)]),
        STDMETHOD(HRESULT, "GetObjectToken", [POINTER(POINTER(ISpObjectToken))]),
    ]


class ISpEventSink(IUnknown):
    _iid_ = GUID("{BE7A9CC9-5F9E-11D2-960F-00C04F8EE628}")
    _methods_ = [
        STDMETHOD(HRESULT, "AddEvents", [c_void_p, c_ulong]),
        STDMETHOD(HRESULT, "GetEventInterest", [POINTER(c_ulonglong)]),
    ]


class ISpTTSEngineSite(ISpEventSink):
    _iid_ = GUID("{9880499B-CCE9-11D2-B503-00C04F797396}")
    _methods_ = [
        STDMETHOD(c_ulong, "GetActions", []),
        STDMETHOD(HRESULT, "Write", [c_void_p, c_ulong, POINTER(c_ulong)]),
        STDMETHOD(HRESULT, "GetRate", [POINTER(c_long)]),
        STDMETHOD(HRESULT, "GetVolume", [POINTER(c_ushort)]),
        STDMETHOD(HRESULT, "GetSkipInfo", [POINTER(c_int), POINTER(c_long)]),
        STDMETHOD(HRESULT, "CompleteSkip", [c_long]),
    ]


class ISpTTSEngine(IUnknown):
    _iid_ = GUID("{A74D7C8E-4CC5-4F2F-A6EB-804DEE18500E}")
    _methods_ = [
        STDMETHOD(HRESULT, "Speak", [c_ulong, POINTER(GUID), POINTER(WAVEFORMATEX), POINTER(SPVTEXTFRAG), POINTER(ISpTTSEngineSite)]),
        STDMETHOD(HRESULT, "GetOutputFormat", [POINTER(GUID), POINTER(WAVEFORMATEX), POINTER(GUID), POINTER(POINTER(WAVEFORMATEX))]),
    ]


class Site(COMObject):
    """Collects what the driver writes; can ask it to stop after some bytes."""

    _com_interfaces_ = [ISpTTSEngineSite]

    def __init__(self, rate=0, volume=100, abort_after=None):
        super().__init__()
        self.rate, self.volume, self.abort_after = rate, volume, abort_after
        self.audio = bytearray()
        self.writes = []
        self.events = []

    def AddEvents(self, this, events, count):
        for event in ctypes.cast(events, POINTER(SPEVENT))[:count]:
            text = ctypes.wstring_at(event.lParam) if event.elParamType == SPET_LPARAM_IS_STRING else None
            self.events.append((event.eEventId, event.ullAudioStreamOffset, event.wParam, text))
        return 0

    def GetEventInterest(self, this, interest):
        interest[0] = 0
        return 0

    def GetActions(self, this):
        return SPVES_ABORT if self.abort_after is not None and len(self.audio) >= self.abort_after else 0

    def Write(self, this, buffer, size, written):
        self.audio += ctypes.string_at(buffer, size)
        self.writes.append(size)
        if written:
            written[0] = size
        return 0

    def GetRate(self, this, rate):
        rate[0] = self.rate
        return 0

    def GetVolume(self, this, volume):
        volume[0] = self.volume
        return 0

    def GetSkipInfo(self, this, kind, count):
        kind[0], count[0] = 0, 0
        return 0

    def CompleteSkip(self, this, skipped):
        return 0


def fragments(*parts):
    """A fragment list from (action, text or milliseconds, pitch[, rate[,
    volume]]) tuples: the XML's pitch, rate and volume adjustments, which
    are 0, 0 and 100 (per cent) when SAPI's XML sets none. A dictionary at
    the end of one has other fields of its state: EmphAdj, LangID, category."""
    frags = [SPVTEXTFRAG() for _ in parts]
    for index, (frag, part) in enumerate(zip(frags, parts)):
        state = part[-1] if isinstance(part[-1], dict) else {}
        part = part[:-1] if state else part
        action, value, pitch = part[:3]
        frag.State.EmphAdj = state.get("EmphAdj", 0)
        frag.State.LangID = state.get("LangID", 0)
        frag.State.Context.pCategory = state.get("category")
        rate, volume = (tuple(part[3:]) + (0, 100)[len(part) - 3:])[:2]
        frag.State.eAction = action
        frag.State.PitchAdj.MiddleAdj = pitch
        frag.State.RateAdj = rate
        frag.State.Volume = volume
        if action == SPVA_SILENCE:
            frag.State.SilenceMSecs = value
        else:
            frag.pTextStart, frag.ulTextLen = value, len(value)
        if index + 1 < len(frags):
            frag.pNext = ctypes.pointer(frags[index + 1])
    return frags


class Reference:
    """The same library's C API, for the audio the driver should produce."""

    def __init__(self, lib):
        self.lib = lib
        lib.laprdus_create.restype = c_void_p
        lib.laprdus_set_voice.argtypes = [c_void_p, ctypes.c_char_p, ctypes.c_char_p]
        lib.laprdus_set_language.argtypes = [c_void_p, ctypes.c_char_p]
        for name in ("synthesize", "synthesize_spelled"):
            getattr(lib, "laprdus_" + name).argtypes = [c_void_p, ctypes.c_char_p, POINTER(POINTER(c_int16)), c_void_p]
        for name in ("speed", "user_pitch", "volume"):
            getattr(lib, "laprdus_set_" + name).argtypes = [c_void_p, ctypes.c_float]
        for name in ("sentence", "comma", "newline"):
            getattr(lib, f"laprdus_set_{name}_pause").argtypes = [c_void_p, ctypes.c_uint32]
        lib.laprdus_free_buffer.argtypes = [POINTER(c_int16)]
        lib.laprdus_destroy.argtypes = [c_void_p]

    def render(self, language, text, spelled=False, speed=1.0, pitch=1.0, volume=1.0, pauses=None, voice="zvonko"):
        """`pauses`: {"sentence": ms, "comma": ms, "newline": ms}, any of them;
        `voice`: a formant voice (the test has no recordings)."""
        lib, handle = self.lib, self.lib.laprdus_create()
        assert lib.laprdus_set_voice(handle, voice.encode(), b"") == 0
        assert lib.laprdus_set_language(handle, language.encode()) == 0
        lib.laprdus_set_speed(handle, speed)
        lib.laprdus_set_user_pitch(handle, pitch)
        lib.laprdus_set_volume(handle, volume)
        for name, ms in (pauses or {}).items():
            getattr(lib, f"laprdus_set_{name}_pause")(handle, ms)
        samples, fmt = POINTER(c_int16)(), (ctypes.c_uint32 * 2)()
        call = lib.laprdus_synthesize_spelled if spelled else lib.laprdus_synthesize
        count = call(handle, text.encode("utf-8"), byref(samples), fmt)
        assert count > 0, (text, count)
        audio = ctypes.string_at(samples, count * 2)
        lib.laprdus_free_buffer(samples)
        lib.laprdus_destroy(handle)
        return audio


failed = 0


def check(name, condition, detail=""):
    global failed
    print(("ok   " if condition else "FAIL ") + name + (f": {detail}" if detail and not condition else ""))
    failed += not condition


def main():
    comtypes.CoInitialize()
    lib = ctypes.WinDLL(str(DLL))
    reference = Reference(lib)

    lib.DllGetClassObject.argtypes = [POINTER(GUID), POINTER(GUID), POINTER(c_void_p)]
    lib.DllGetClassObject.restype = ctypes.c_long
    raw = c_void_p()
    hr = lib.DllGetClassObject(byref(CLSID_LAPRDUS), byref(IClassFactory._iid_), byref(raw))
    check("the library hands out its class factory", hr == 0 and raw.value, hex(hr & 0xFFFFFFFF))
    factory = ctypes.cast(raw, POINTER(IClassFactory))
    other = c_void_p()
    hr = lib.DllGetClassObject(byref(GUID("{00000000-0000-0000-0000-000000000001}")), byref(IClassFactory._iid_), byref(other))
    check("another class id is refused", hr & 0xFFFFFFFF == 0x80040111, hex(hr & 0xFFFFFFFF))

    def engine_for(language, voice=None):
        token = comtypes.CoCreateInstance(CLSID_SP_OBJECT_TOKEN, ISpObjectToken, comtypes.CLSCTX_INPROC_SERVER)
        token.SetId(None, TOKEN_ID, 1)
        token.SetStringValue("Language", language)
        # The token's key outlives the token: an empty VoiceId is "none"
        token.SetStringValue("VoiceId", voice or "")
        raw = c_void_p()
        factory.CreateInstance(None, byref(ISpTTSEngine._iid_), byref(raw))
        engine = ctypes.cast(raw, POINTER(ISpTTSEngine))
        engine.QueryInterface(ISpObjectWithToken).SetObjectToken(token)
        return engine, token

    def speak(engine, site, *parts):
        frags = fragments(*parts)
        pointer = site.QueryInterface(ISpTTSEngineSite)
        engine.Speak(0, byref(SPDFID_WAVE_FORMAT_EX), None, byref(frags[0]), pointer)
        return bytes(site.audio)

    token = None
    try:
        engine, token = engine_for("hr")
        if HASHES:
            # Every case whose fragments have one prosody: a change of the
            # driver must leave their audio as it was
            text = "Dobar dan, kako ste? Imam 25 kuna."
            cases = [
                ("text", Site(), [(SPVA_SPEAK, text, 0)]),
                ("fragments", Site(), [(SPVA_SPEAK, "Dobar dan, ", 0), (SPVA_SPEAK, "kako ste? Imam 25 kuna.  \r\n", 0)]),
                ("rate 10", Site(rate=10), [(SPVA_SPEAK, text, 0)]),
                ("rate -4", Site(rate=-4), [(SPVA_SPEAK, text, 0)]),
                ("volume 50", Site(volume=50), [(SPVA_SPEAK, text, 0)]),
                ("volume 37", Site(volume=37), [(SPVA_SPEAK, text, 0)]),
                ("pitch 12", Site(), [(SPVA_SPEAK, text, 12)]),
                ("pitch -7", Site(), [(SPVA_SPEAK, text, -7)]),
                ("spelled", Site(), [(SPVA_SPELL_OUT, "abc", 0)]),
                ("one character", Site(), [(SPVA_SPEAK, "b", 0)]),
                ("spelled and text", Site(), [(SPVA_SPELL_OUT, "ab", 0), (SPVA_SPEAK, "Dobar dan.", 0)]),
                ("silence", Site(), [(SPVA_SPEAK, "Dobar dan.", 0), (SPVA_SILENCE, 500, 0), (SPVA_SPEAK, "Laku noć.", 0)]),
                ("bookmarks", Site(), [(SPVA_SPEAK, "Radna površina", 0), (SPVA_BOOKMARK, "1", 0),
                                       (SPVA_SPEAK, "Ovo računalo", 0), (SPVA_BOOKMARK, "2", 0)]),
                ("date", Site(), [(SPVA_SPEAK, "Rođen je 18.11.2026. u Zagrebu.", 0)]),
            ]
            for name, site, parts in cases:
                print(f"{name}: {hashlib.sha256(speak(engine, site, *parts)).hexdigest()[:16]} {site.events}")
            for language, sample in (("sr", "Имам 2000 динара."), ("bs", "Imam 2000 maraka."),
                                     ("sl", "Rojen je 18.11.2026 v Ljubljani.")):
                engine, token = engine_for(language)
                print(f"{language}: {hashlib.sha256(speak(engine, Site(), (SPVA_SPEAK, sample, 0))).hexdigest()[:16]}")
            return 0
        format_id, wave = GUID(), POINTER(WAVEFORMATEX)()
        engine.GetOutputFormat(None, None, byref(format_id), byref(wave))
        check("the output format is 22050 Hz, 16 bit, mono",
              format_id == SPDFID_WAVE_FORMAT_EX and (wave[0].wFormatTag, wave[0].nChannels, wave[0].nSamplesPerSec,
                                                     wave[0].wBitsPerSample, wave[0].nBlockAlign) == (1, 1, 22050, 16, 2))
        ctypes.windll.ole32.CoTaskMemFree(wave)

        text = "Dobar dan, kako ste? Imam 25 kuna."
        site = Site()
        audio = speak(engine, site, (SPVA_SPEAK, text, 0))
        check("Speak gives the engine's audio for the text", audio == reference.render("hr", text), f"{len(audio)} bytes")
        check("the audio is written in pieces of at most 4096 samples", max(site.writes) <= 8192 and len(site.writes) > 1)

        check("fragments of one sentence are spoken as one sentence",
              speak(engine, Site(), (SPVA_SPEAK, "Dobar dan, ", 0), (SPVA_SPEAK, "kako ste? Imam 25 kuna.  \r\n", 0)) == audio)

        fast = speak(engine, Site(rate=10), (SPVA_SPEAK, text, 0))
        check("SAPI rate 10 is twice the rate", fast == reference.render("hr", text, speed=2.0), f"{len(fast)} bytes")
        quiet = speak(engine, Site(volume=50), (SPVA_SPEAK, text, 0))
        check("SAPI volume 50 is half the volume", quiet == reference.render("hr", text, volume=0.5))
        high = speak(engine, Site(), (SPVA_SPEAK, text, 12))
        check("a pitch adjustment of 12 is half an octave up", high == reference.render("hr", text, pitch=2 ** 0.5))

        spelled = speak(engine, Site(), (SPVA_SPELL_OUT, "abc", 0))
        check("a spell-out fragment is spelled", spelled == reference.render("hr", "abc", spelled=True))
        one = speak(engine, Site(), (SPVA_SPEAK, "b", 0))
        check("a single character is spelled", one == reference.render("hr", "b", spelled=True))

        # Prosody per fragment. NVDA's SAPI5 driver raises a capital letter
        # by <pitch absmiddle="15"> (capital pitch change 30 at pitch 50)
        # around that letter alone: only the capital is raised
        raised = 2 ** (15 / 24)
        capital = reference.render("hr", "A", spelled=True, pitch=raised)
        small = reference.render("hr", "b", spelled=True)
        spelled_word = speak(engine, Site(), (SPVA_SPELL_OUT, "A", 15), (SPVA_SPELL_OUT, "b", 0))
        check("a capital's raised pitch is the capital's alone", spelled_word == capital + small,
              f"{len(spelled_word)} / {len(capital + small)}")
        check("... not the whole word's", spelled_word != reference.render("hr", "Ab", spelled=True, pitch=raised))
        later = speak(engine, Site(), (SPVA_SPELL_OUT, "a", 0), (SPVA_SPELL_OUT, "B", 15))
        check("a capital after a small letter is raised alone",
              later == reference.render("hr", "a", spelled=True) + reference.render("hr", "B", spelled=True, pitch=raised))
        rated = speak(engine, Site(rate=5), (SPVA_SPEAK, "Dobar dan.", 0, 5), (SPVA_SPEAK, "Laku noć.", 0))
        check("a fragment's rate adds to the voice's",
              rated == reference.render("hr", "Dobar dan.", speed=2.0) + reference.render("hr", "Laku noć.", speed=2 ** 0.5))
        softer = speak(engine, Site(volume=80), (SPVA_SPEAK, "Dobar dan.", 0, 0, 50), (SPVA_SPEAK, "Laku noć.", 0))
        check("a fragment's volume is a share of the voice's",
              softer == reference.render("hr", "Dobar dan.", volume=0.4) + reference.render("hr", "Laku noć.", volume=0.8))
        check("a fragment of blanks with another prosody leaves the sentence whole",
              speak(engine, Site(), (SPVA_SPEAK, "Dobar dan,", 0), (SPVA_SPEAK, " ", 12),
                    (SPVA_SPEAK, "kako ste? Imam 25 kuna.", 0)) == audio)
        # NVDA writes a bookmark before its first <pitch>: the bookmark's
        # fragment has none, and the text's pitch must still be used
        marked = Site()
        after_mark = speak(engine, marked, (SPVA_BOOKMARK, "1", 0), (SPVA_SPEAK, text, 12))
        check("the pitch of a text after a leading bookmark is the text's",
              after_mark == high and marked.events == [(SPEI_TTS_BOOKMARK, 0, 1, "1")], f"{marked.events}")

        pause = speak(engine, Site(), (SPVA_SPEAK, "Dobar dan.", 0), (SPVA_SILENCE, 500, 0), (SPVA_SPEAK, "Laku noć.", 0))
        expected = reference.render("hr", "Dobar dan.") + bytes(2 * 11025) + reference.render("hr", "Laku noć.")
        check("a silence fragment is silence of its length between the texts", pause == expected, f"{len(pause)} / {len(expected)}")
        # Its samples were counted in 32 bits, which ran over at 194.8 s: 200 s
        # lasted 5. SAPI cuts a silence at 65.535 s itself; the field takes up
        # to seven weeks from a host that calls the engine without SAPI
        long_pause = speak(engine, Site(), (SPVA_SILENCE, 200000, 0), (SPVA_SPEAK, "Laku noć.", 0))
        check("a silence of 200 seconds lasts 200 seconds",
              long_pause == bytes(2 * 200 * 22050) + reference.render("hr", "Laku noć."), f"{len(long_pause) / 44100} s")
        stopped = Site(abort_after=8192)
        started = time.monotonic()
        speak(engine, stopped, (SPVA_SILENCE, 0xFFFFFFFF, 0), (SPVA_SPEAK, "Laku noć.", 0))
        check("an abort ends the longest silence at once",
              len(stopped.audio) == 8192 and time.monotonic() - started < 2, f"{len(stopped.audio)} bytes")

        # What else SAPI's markup asks for. SAPI reads the SSML itself, so a
        # document in the text is what the user is reading
        read_out = speak(engine, Site(), (SPVA_SPEAK, "<speak>Dobar dan.</speak>", 0))
        check("a text that looks like SSML is read out", len(read_out) > 2 * len(reference.render("hr", "Dobar dan.")))
        emphasized = speak(engine, Site(), (SPVA_SPEAK, "Ovo je ", 0), (SPVA_SPEAK, "jako", 0, {"EmphAdj": 1}),
                           (SPVA_SPEAK, " važno.", 0))
        check("an emphasized word is one, in its sentence",
              emphasized == reference.render("hr", "<speak>Ovo je <emphasis>jako</emphasis> važno.</speak>")
              and emphasized != reference.render("hr", "Ovo je jako važno."))
        check("the text of a tag SAPI does not know is not spoken",
              speak(engine, Site(), (SPVA_SPEAK, "Dobar dan, ", 0), (SPVA_PARSE_UNKNOWN_TAG, "<vtml_x/>", 0), (7, "<y>", 0),
                    (SPVA_SPEAK, "kako ste? Imam 25 kuna.", 0)) == audio)
        digits = speak(engine, Site(), (SPVA_SPEAK, "125", 0, {"category": "number_digit"}))
        check("<say-as> of digits is digits",
              digits == reference.render("hr", '<speak><say-as interpret-as="digits">125</say-as></speak>'))
        check("<say-as> of a date is the date",
              speak(engine, Site(), (SPVA_SPEAK, "2026-12-21", 0, {"category": "date_ymd"}))
              == reference.render("hr", "21.12.2026"))
        check("<say-as> of a date before a capital letter ends no sentence",
              speak(engine, Site(), (SPVA_SPEAK, "Dana ", 0), (SPVA_SPEAK, "2026-12-21", 0, {"category": "date_ymd"}),
                    (SPVA_SPEAK, " Ivan dolazi.", 0))
              == reference.render("hr", "Dana 21.12.2026 Ivan dolazi."))
        # .NET names the system's language for every text
        for language in (0x41A, 0x81A, 0x409):
            check(f"a language of the whole text ({language:#x}) leaves the voice its own",
                  speak(engine, Site(), (SPVA_SPEAK, text, 0, {"LangID": language})) == audio)
        check("another language inside the text is spoken",
              speak(engine, Site(), (SPVA_SPEAK, "Imam ", 0, {"LangID": 0x41A}), (SPVA_SPEAK, "2000", 0, {"LangID": 0x81A}))
              == reference.render("hr", '<speak>Imam <lang xml:lang="sr">2000</lang></speak>'))
        # A rate tag around every word, as JAWS is said to send them
        words = [(SPVA_SPEAK, word, 0, 3) for word in ("Dobar ", "dan, ", "kako ", "ste? ", "Imam ", "25 ", "kuna.")]
        check("words of one rate are one sentence",
              speak(engine, Site(), *words) == reference.render("hr", text, speed=2 ** 0.3))

        stopped = Site(abort_after=8192)
        speak(engine, stopped, (SPVA_SPEAK, text, 0))
        check("an abort stops the writing", 0 < len(stopped.audio) < len(audio), f"{len(stopped.audio)} of {len(audio)}")

        # A long text is written clause by clause, and an abort ends the
        # synthesis there: Speak used to render the whole text before the
        # first write, so the next utterance waited for the rest of the old one
        long_text = "Ovo je jedna rečenica dugog teksta. " * 300
        whole = Site()
        started = time.perf_counter()
        speak(engine, whole, (SPVA_SPEAK, long_text, 0))
        whole_seconds = time.perf_counter() - started
        check("a long text is the same audio as before",
              bytes(whole.audio) == reference.render("hr", long_text.strip()))
        stopped = Site(abort_after=8192)
        started = time.perf_counter()
        speak(engine, stopped, (SPVA_SPEAK, long_text, 0))
        stopped_seconds = time.perf_counter() - started
        check("an abort ends the synthesis of a long text",
              0 < len(stopped.audio) < len(whole.audio) // 100 and stopped_seconds < whole_seconds / 10,
              f"{len(stopped.audio)} of {len(whole.audio)} bytes, {stopped_seconds:.3f} of {whole_seconds:.3f} s")
        check("empty text is no audio and no error", speak(engine, Site(), (SPVA_SPEAK, "  \r\n", 0)) == b"")

        # A screen reader marks the end of each phrase with a bookmark and
        # waits for its event before it sends the next utterance: NVDA
        # 2023.3 on Windows 7 spoke only the first of several without it
        marked = Site()
        speak(engine, marked, (SPVA_SPEAK, "Radna površina", 0), (SPVA_BOOKMARK, "1", 0),
              (SPVA_SPEAK, "Ovo računalo", 0), (SPVA_BOOKMARK, "2", 0))
        first, total = len(reference.render("hr", "Radna površina")), len(marked.audio)
        check("a bookmark is reported where it stands in the audio",
              marked.events == [(SPEI_TTS_BOOKMARK, first, 1, "1"), (SPEI_TTS_BOOKMARK, total, 2, "2")]
              and 0 < first < total, f"{marked.events}, {first} of {total}")
        check("the texts around a bookmark are both spoken",
              bytes(marked.audio) == reference.render("hr", "Radna površina") + reference.render("hr", "Ovo računalo"))
        typed = Site()
        check("a single character before a bookmark is still spelled",
              speak(engine, typed, (SPVA_SPEAK, "b", 0), (SPVA_BOOKMARK, "7", 0)) == one
              and typed.events == [(SPEI_TTS_BOOKMARK, len(one), 7, "7")], f"{typed.events}")
        alone = Site()
        check("a bookmark alone is reported without audio",
              speak(engine, alone, (SPVA_BOOKMARK, "12", 0)) == b"" and alone.events == [(SPEI_TTS_BOOKMARK, 0, 12, "12")],
              f"{alone.events}")
        stopped = Site(abort_after=8192)
        speak(engine, stopped, (SPVA_SPEAK, text, 0), (SPVA_BOOKMARK, "3", 0))
        check("a bookmark after a stop is not reported", stopped.events == [], f"{stopped.events}")

        for language, sample in (("sr", "Имам 2000 динара."), ("bs", "Imam 2000 maraka."), ("sl", "Imam 2 uri časa."),
                                 ("pl", "Mam 2000 złotych."), ("es", "Son las 12:05.")):
            engine, token = engine_for(language)
            check(f"a token of language {language} speaks {language}",
                  speak(engine, Site(), (SPVA_SPEAK, sample, 0)) == reference.render(language, sample))
        check("the languages differ", reference.render("hr", "2000") != reference.render("sr", "2000"))

        # English: each accent is a language of its own, and what SAPI's XML
        # emphasizes (<emph>, the fragment's EmphAdj) carries the main accent
        # of its sentence: the engine writes its focus mark (U+FDD3) before
        # those words. In the other languages the word itself is stressed.
        mark = "\ufdd3"
        for language in ("en_us", "en_gb", "en_au"):
            engine, token = engine_for(language)
            plain = speak(engine, Site(), (SPVA_SPEAK, "I asked for the red one.", 0))
            check(f"a token of language {language} speaks it", plain == reference.render(language, "I asked for the red one."))
            emphasized = speak(engine, Site(), (SPVA_SPEAK, "I asked for the ", 0), (SPVA_SPEAK, "red", 0, {"EmphAdj": 1}),
                               (SPVA_SPEAK, " one.", 0))
            check(f"{language}: an emphasized word carries the main accent",
                  emphasized == reference.render(language, f"I asked for the {mark}red one.") and emphasized != plain)
        check("the three accents differ",
              len({reference.render(language, "I can't dance in the bath.") for language in ("en_us", "en_gb", "en_au")}) == 3)

        # One token per voice and language since 2026-12-01: the token's
        # VoiceId is the voice (Stojan in Croatian is Krešimir), and
        # voice.default of settings.json no longer chooses a SAPI5 voice
        for voice, language, sample in (("stojan", "hr", "Imam 2000 kuna."), ("mirsad", "sl", "Imam 2 uri časa."),
                                        ("stojan", "pl", "Mam 2000 złotych."), ("stojan", "es", "Son las 12:05.")):
            engine, token = engine_for(language, voice)
            check(f"a token of {voice} in {language} speaks with {voice}",
                  speak(engine, Site(), (SPVA_SPEAK, sample, 0)) == reference.render(language, sample, voice=voice))
        settings = pathlib.Path(SCRATCH) / "Laprdus" / "settings.json"
        saved = settings.read_bytes() if settings.is_file() else None
        settings.parent.mkdir(parents=True, exist_ok=True)
        settings.write_text(json.dumps({"voice": {"default": "stojan"}}), encoding="utf-8")
        engine, token = engine_for("hr")
        check("a token without a voice speaks with Zvonko, whatever settings.json says",
              speak(engine, Site(), (SPVA_SPEAK, "Dobar dan.", 0)) == reference.render("hr", "Dobar dan."))
        if saved is None:
            settings.unlink()
        else:
            settings.write_bytes(saved)

        # As the C++ driver did, the engine writes a settings.json of defaults
        # where there is none; that is all it may write.
        written = sorted(str(path.relative_to(SCRATCH)) for path in pathlib.Path(SCRATCH).rglob("*") if path.is_file())
        check("only a default settings.json is written to the settings folder",
              written == [os.path.join("Laprdus", "settings.json")], str(written))

        # The user's settings and dictionaries as every platform applies
        # them (Engine::apply_user_config): the pauses of settings.json,
        # which SAPI5 ignored until 2026-11-23, the user's dictionaries on
        # top of the bundled ones, and a change to any of the five files
        # picked up at the next Speak
        folder = pathlib.Path(SCRATCH) / "Laprdus"
        stamp = [time.time()]

        def write(name, content):
            path = folder / name
            path.write_text(json.dumps(content), encoding="utf-8")
            # A change the driver sees whatever the clock's resolution
            stamp[0] += 5
            os.utime(path, (stamp[0], stamp[0]))

        def say(text, site=None):
            return speak(engine, site or Site(), (SPVA_SPEAK, text, 0))

        engine, token = engine_for("hr")
        sentence = "Dobar dan. Laku noć, prijatelju. 18.11.2026."
        before = say(sentence)
        check("a sentence with the default pauses", before == reference.render("hr", sentence))
        pauses = {"sentence": 600, "comma": 300}
        write("settings.json", {"pauses": pauses})
        paused = say(sentence)
        check("the pauses of settings.json are the voice's", paused == reference.render("hr", sentence, pauses=pauses),
              f"{len(paused)} bytes, {len(before)} with the default pauses")

        write("user.json", {"entries": [{"grapheme": "Laprdus", "phoneme": "Lapardus"}]})
        check("user.json is applied at the next Speak", say("Laprdus") == reference.render("hr", "Lapardus", pauses=pauses))
        write("user.json", {"entries": [{"grapheme": "Laprdus", "phoneme": "Lopordus"}]})
        check("a changed user.json is applied at the next Speak",
              say("Laprdus") == reference.render("hr", "Lopordus", pauses=pauses))
        plain = say("Biokovo")
        write("accents.json", {"entries": [{"word": "bi'o:kovo"}]})
        stressed = say("Biokovo")
        check("an accents.json that appears is applied at the next Speak", stressed != plain)
        os.remove(folder / "accents.json")
        check("... and one that goes is gone at the next Speak", say("Biokovo") == plain)

        # The user's voice tags: read out until they are switched on, and
        # then followed to the end of one Speak, over all its fragments
        tagged = [(SPVA_SPEAK, "`vs70 Dobar dan.", 0), (SPVA_BOOKMARK, "1", 0), (SPVA_SPEAK, "Laku noć.", 0)]
        off = speak(engine, Site(), *tagged)
        write("settings.json", {"speech": {"voice_tags": True}})
        on = speak(engine, Site(), *tagged)
        normal = len(say("Dobar dan.")) + len(say("Laku noć."))
        check("voice tags are read out until they are switched on", len(off) > normal > len(on),
              f"{len(off)}, {normal}, {len(on)}")
        check("a voice tag holds in the texts after it", len(on) - len(say("`vs70 Dobar dan.")) < len(say("Laku noć.")))
        check("... and not in the next Speak", say("Laku noć.") == reference.render("hr", "Laku noć."))

        write("settings.json", {"force": {"speed": True, "pitch": True, "volume": True}})
        forced = speak(engine, Site(rate=10, volume=50), (SPVA_SPEAK, "Dobar dan.", 12, 5, 50))
        check("the force switches ignore SAPI's rate, volume and pitch, the XML's too",
              forced == reference.render("hr", "Dobar dan."))
        write("settings.json", {"dictionaries": {"user_enabled": False}})
        check("with the user's dictionaries off, user.json is not applied",
              say("Laprdus") == reference.render("hr", "Laprdus"))
    finally:
        if token is not None:
            try:
                token.Remove(None)
            except comtypes.COMError:
                pass
        import winreg

        for key in ("Software\\LaprdusDriverTest\\Token", "Software\\LaprdusDriverTest"):
            try:
                winreg.DeleteKey(winreg.HKEY_CURRENT_USER, key)
            except OSError:
                pass

    print(f"{failed} failed")
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())

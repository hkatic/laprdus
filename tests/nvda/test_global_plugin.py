"""Tests of the NVDA add-on's speech filter, without NVDA and without a build.

The global plugin (src/platform/windows/nvda/addon/globalPlugins/laprdus)
stands in front of NVDA's symbol processing (characterProcessing.
processSpeechSymbols(), which processText() of NVDA's speech module calls behind
the user's speech dictionaries). While Laprdus speaks, through its own driver or
through NVDA's SAPI5 driver with a Laprdus voice, it writes a date whose
separators NVDA would drop as "18. 11. 2026" (_dates.py) and a period between two
digits that NVDA's table would drop (the Slovenian one) as a one dot leader
(U+2024), which the engine reads as the period (_speechFilter.py), and so the
other signs a number is read by (_signs.py). Before the dictionaries it takes the
soft hyphens out of words, with speech.extensions.filter_speechSequence. It runs
here against the stubbed NVDA modules of nvda_stubs.py.

    python tests/nvda/test_global_plugin.py

What is covered:
- the filter is registered once and unregistered with the plugin, and an
  NVDA without the filter, or whose symbols are processed otherwise, still
  loads the plugin;
- the user's speech dictionaries see the text as written, and so does what NVDA
  copies and shows of it;
- it leaves every other synthesizer's speech alone, and a SAPI5 voice that
  is not Laprdus's; it works for the Laprdus driver and for NVDA's sapi5 and
  sapi5_32 drivers with a Laprdus voice, found by its id or its name;
- Slovenian, at every punctuation level: the periods between digits of
  dates, times, decimals, thousands and addresses are carried, no other;
- Croatian: nothing is carried;
- English: no date is spaced; at the level "none" the slashes of a date go
  on as hyphens and the plus of a telephone number as the word, and what
  NVDA's English table makes of the text is what tests/nvda/english_text.tsv
  says reaches the engine;
- automatic language switching: a Slovenian stretch inside Croatian text is
  carried; a stretch SAPI gives another vendor's voice is left alone;
- applying the filter twice is applying it once;
- the voice tags, off by default: with them on (the driver's setting, for a
  SAPI5 voice that of settings.json) the backquote of every valid tag is
  carried, and no other;
- the dates of _dates.py, and the Slovenian symbols of the add-on;
- the other signs a number is read by (_signs.py), and soft hyphens;
- NVDA's built-in dictionary, which splits no word while Laprdus speaks
  (_wordSplits.py), in NVDA up to 2025 and in 2026;
- an NVDA before 2024.2 (2023.3.4 is the last for Windows 7 and 8), which
  has no such filter: the plugin stands in front of processText() of NVDA's
  speech module too (speech.speech, or the speech package before 2021.1), the
  text reaches the symbol processing as with the filter, and terminate() takes
  the hooks away;
- an NVDA before 2024.4, which ignores the manifest's symbol dictionaries:
  the plugin loads the add-on's Slovenian one into NVDA's symbol data;
- NVDA's secure mode (the sign-in screen and the other secure screens): the
  plugin adds no Laprdus menu and its two items start nothing, while the
  speech filter works as everywhere;
- the pauses in NVDA's voice settings, on a real slider of Windows: every
  step has a text of its own, in milliseconds, and no other slider is touched.
"""
import ctypes
import os
import shutil
import sys
import tempfile
import time
import types
import unicodedata
import webbrowser

# The names of the checks hold Slovenian letters (č, š, ž), which a console
# in cp1252, as on GitHub's Windows machines, cannot print
sys.stdout.reconfigure(encoding="utf-8")

HERE =os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(HERE))
ADDON = os.path.join(ROOT, "src", "platform", "windows", "nvda", "addon")

sys.path.insert(0, HERE)
import nvda_stubs as S  # noqa: E402  (installs the stub modules)

# The add-on's globalPlugins folder as the package NVDA makes of it
_package = types.ModuleType("globalPlugins")
_package.__path__ = [os.path.join(ADDON, "globalPlugins")]
sys.modules["globalPlugins"] = _package
import globalPlugins.laprdus as plugin  # noqa: E402
from globalPlugins.laprdus import _dates, _english, _speechFilter, _symbols, _voiceTags  # noqa: E402
from speech.commands import IndexCommand, LangChangeCommand  # noqa: E402

CARRIER = "\u2024"
FILTER = S.extensions.filter_speechSequence
failures = []


def check(name, ok):
    print("%s %s" % ("ok  " if ok else "FAIL", name))
    if not ok:
        failures.append(name)


class Synth:
    def __init__(self, name, voice=None, voices=()):
        self.name, self.voice = name, voice
        self.availableVoices = dict((v.id, v) for v in voices)


# The voices of the SAPI5 installer since 2026-12-01: one per voice and language
LAPRDUS_SL = S.VoiceInfo(r"HKEY_LOCAL_MACHINE\SOFTWARE\Microsoft\Speech\Voices\Tokens\Laprdus_400_sl_zvonko",
                         "Laprdus Boštjan - Slovenian", "sl_SI")
LAPRDUS_HR = S.VoiceInfo(r"HKEY_LOCAL_MACHINE\SOFTWARE\Microsoft\Speech\Voices\Tokens\Laprdus_100_hr_zvonko",
                         "Laprdus Zvonko - Croatian", "hr_HR")
# Another vendor's voices
OTHER_EN = S.VoiceInfo(r"HKEY_LOCAL_MACHINE\SOFTWARE\Microsoft\Speech\Voices\Tokens\OtherEnglish",
                       "Another English voice", "en_US")
OTHER_HR = S.VoiceInfo(r"HKEY_LOCAL_MACHINE\SOFTWARE\Microsoft\Speech\Voices\Tokens\OtherCroatian",
                       "Another Croatian voice", "hr_HR")
OTHER_PL = S.VoiceInfo(r"HKEY_LOCAL_MACHINE\SOFTWARE\Microsoft\Speech\Voices\Tokens\OtherPolish",
                       "Another Polish voice", "pl_PL")
# Laprdus's English voices (2026-12-08): three accents, three languages
LAPRDUS_EN_GB = S.VoiceInfo(r"HKEY_LOCAL_MACHINE\SOFTWARE\Microsoft\Speech\Voices\Tokens\Laprdus_800_en_gb_zvonko",
                            "Laprdus Michael - English (United Kingdom)", "en_GB")


def settings(level=0, language="sl_SI", auto_language=True, auto_dialect=False):
    S.config.conf["speech"].update(symbolLevel=level, autoLanguageSwitching=auto_language,
                                   autoDialectSwitching=auto_dialect)
    S.CURRENT_LANGUAGE[0] = language


def filtered(synth, sequence):
    """`sequence` with what NVDA's tables are handed for each of its texts, the
    sequence itself where that is what is in it: speak() puts it through the
    filter, and each text, with the language of its stretch, through
    processText() of its module (old_speech_module())."""
    S.CURRENT_SYNTH[0] = synth
    module = old_speech_module()
    process = module.processText

    def handed(locale, text, symbolLevel):
        process(locale, text, symbolLevel)
        return S.HANDED[-1]

    module.processText = handed
    texts = iter([item for item in module.speak(FILTER.apply(sequence)) if isinstance(item, str)])
    out = [next(texts) if isinstance(item, str) and item else item for item in sequence]
    return sequence if out == sequence else out


def test_registration():
    del FILTER.handlers[:]
    symbols = S.characterProcessing.processSpeechSymbols
    first = plugin.GlobalPlugin()
    check("the plugin registers its filter", len(FILTER.handlers) == 1)
    check("... and stands before NVDA's symbols", S.characterProcessing.processSpeechSymbols is not symbols)
    first.terminate()
    check("terminate() unregisters it", FILTER.handlers == [])
    check("... and gives NVDA its symbols back", S.characterProcessing.processSpeechSymbols is symbols)
    second = plugin.GlobalPlugin()
    check("a plugin made again registers it again", len(FILTER.handlers) == 1
          and S.characterProcessing.processSpeechSymbols is not symbols)
    second.terminate()
    real = plugin.filter_speechSequence
    plugin.filter_speechSequence = None
    try:
        old = plugin.GlobalPlugin()
        old.terminate()
        check("an NVDA without the filter (before 2024.2) still loads the plugin", FILTER.handlers == [])
    finally:
        plugin.filter_speechSequence = real


def test_synthesizers():
    settings()
    live = plugin.GlobalPlugin()
    text = ["Rojen je 18.11.2026 v Ljubljani.", IndexCommand(1)]
    carried = "Rojen je 18%s11%s2026 v Ljubljani." % (CARRIER, CARRIER)
    for name, synth in (
        ("no synthesizer", None),
        ("eSpeak", Synth("espeak", "sl")),
        ("oneCore", Synth("oneCore", "sl-SI")),
        ("sapi5 with another vendor's voice", Synth("sapi5", OTHER_EN.id, [OTHER_EN, LAPRDUS_SL])),
    ):
        check("%s: the sequence is left alone" % name, filtered(synth, text) is text)
    for name, synth in (
        ("the Laprdus driver", Synth("laprdus", "zvonko")),
        ("sapi5 with Laprdus Slovenian", Synth("sapi5", LAPRDUS_SL.id, [LAPRDUS_SL, OTHER_EN])),
        ("sapi5_32 with Laprdus Slovenian", Synth("sapi5_32", LAPRDUS_SL.id, [LAPRDUS_SL])),
        ("sapi5, a Laprdus voice known by its name only",
         Synth("sapi5", "Token7", [S.VoiceInfo("Token7", "Laprdus Slovenian", "sl_SI")])),
    ):
        out = filtered(synth, text)
        check("%s: the periods of the date are carried" % name, out[0] == carried and out[1] is text[1])

    class Broken(Synth):
        @property
        def voice(self):
            raise RuntimeError("the voice cannot be read")

        @voice.setter
        def voice(self, value):
            pass

    check("a synthesizer that cannot tell its voice is left alone", filtered(Broken("sapi5"), text) is text)
    live.terminate()


def test_slovenian():
    live = plugin.GlobalPlugin()
    synth = Synth("sapi5", LAPRDUS_SL.id, [LAPRDUS_SL])
    c = CARRIER
    for level in (0, 100, 200, 300):
        settings(level)
        for text, expected in (
            ("Rojen je 18.11.2026 v Ljubljani.", "Rojen je 18%s11%s2026 v Ljubljani." % (c, c)),
            ("Ura je 8.30.", "Ura je 8%s30." % c),
            ("od 8.30 do 16.00", "od 8%s30 do 16%s00" % (c, c)),
            ("3.14", "3%s14" % c),
            ("132.457", "132%s457" % c),
            ("192.168.1.1", "192%s168%s1%s1" % (c, c, c)),
            ("2026.11.18", "2026%s11%s18" % (c, c)),
            ("18.11.", "18%s11." % c),
        ):
            out = filtered(synth, [text])[0]
            check("level %d: %r is carried" % (level, text), out == expected)
        for text in ("a.5", "3. 4", ".5", "konec.", "www.rtvslo.si", "Dobar dan."):
            out = filtered(synth, [text])
            check("level %d: %r is left alone" % (level, text), out[0] == text)
    live.terminate()


def test_croatian():
    live = plugin.GlobalPlugin()
    settings(0, "hr_HR")
    sequence = ["Rođen je 18.11.2026. u Zagrebu, 3.14 i 192.168.1.1."]
    for synth in (Synth("laprdus", "zvonko"), Synth("sapi5", LAPRDUS_HR.id, [LAPRDUS_HR])):
        check("%s in Croatian: nothing is carried" % synth.name, filtered(synth, sequence) is sequence)
    check("Croatian: a slashed date is still spaced",
          filtered(Synth("laprdus", "zvonko"), ["18/11/2026"]) == ["18. 11. 2026"])
    live.terminate()


def test_spanish():
    """Spanish reads a slashed date spaced by the filter (18. 11. 2026) as the
    date it is (src/common/languages/es/reading.rs); NVDA's Spanish table drops
    the slashes as every other does."""
    live = plugin.GlobalPlugin()
    settings(0, "es")
    check("Spanish: a slashed date is spaced", filtered(Synth("laprdus", "zvonko"), ["18/11/2026"]) == ["18. 11. 2026"])
    live.terminate()


def test_language_switching():
    live = plugin.GlobalPlugin()
    settings(0, "hr_HR")
    laprdus = Synth("laprdus", "zvonko")
    sequence = ["Datum 18.11.2026", LangChangeCommand("sl"), "Rojen 18.11.2026", LangChangeCommand(None), "3.14"]
    out = filtered(laprdus, sequence)
    check("a Slovenian stretch inside Croatian text is carried, the rest is not",
          [out[0], out[2], out[4]] == ["Datum 18.11.2026", "Rojen 18%s11%s2026" % (CARRIER, CARRIER), "3.14"])
    settings(0, "hr_HR", auto_language=False)
    check("without automatic language switching the stretch has the default language",
          filtered(laprdus, sequence) is sequence)

    settings(0, "sl_SI")
    english = [LangChangeCommand("en"), "18/11/2026 3.14", LangChangeCommand("sl_SI"), "3.14"]
    sapi = Synth("sapi5", LAPRDUS_SL.id, [LAPRDUS_SL, OTHER_EN])
    out = filtered(sapi, english)
    check("an English stretch SAPI gives another vendor's voice is left alone, the Slovenian one is not",
          out[1] == "18/11/2026 3.14" and out[3] == "3%s14" % CARRIER)
    alone = Synth("sapi5", LAPRDUS_SL.id, [LAPRDUS_SL])
    out = filtered(alone, english)
    check("without an English voice Laprdus speaks the English stretch: its date is spaced",
          out[1] == "18. 11. 2026 3.14")
    out = filtered(laprdus, english)
    check("the Laprdus driver speaks the English stretch in English: its date is not spaced",
          out[1] == "18-11-2026 3.14")
    installed = Synth("sapi5", LAPRDUS_SL.id, [LAPRDUS_SL, LAPRDUS_EN_GB, OTHER_EN])
    out = filtered(installed, english)
    check("with a Laprdus voice of English installed the English stretch is Laprdus's, in English",
          out[1] == "18-11-2026 3.14" and out[3] == "3%s14" % CARRIER)
    croatian = Synth("sapi5", LAPRDUS_SL.id, [LAPRDUS_SL, OTHER_HR])
    out = filtered(croatian, [LangChangeCommand("hr"), "18/11/2026"])
    check("a Croatian stretch goes to the Laprdus Croatian voice", out[1] == "18. 11. 2026")
    polish = Synth("sapi5", LAPRDUS_SL.id, [LAPRDUS_SL, OTHER_PL])
    for tag in ("pl", "pl_PL", "pol"):
        out = filtered(polish, [LangChangeCommand(tag), "18/11/2026"])
        check("a Polish stretch (%s) goes to the Laprdus Polish voice" % tag, out[1] == "18. 11. 2026")
    live.terminate()


class EnglishDriver(Synth):
    """The add-on's driver as the filter sees it: its Language setting, and
    which language it speaks a stretch in (languageSpoken() of the driver)."""

    def __init__(self, language):
        Synth.__init__(self, "laprdus", "zvonko")
        self.language = language

    def languageSpoken(self, tag=None):
        primary = str(tag or "").lower().replace("-", "_").split("_")[0]
        if primary == "en":
            region = str(tag).lower().replace("-", "_").split("_")[1:]
            return "en_" + region[0] if region else (self.language if self.language.startswith("en") else "en_us")
        return primary if primary in ("hr", "sr", "bs", "sl") else self.language


# What NVDA's English table (source/locale/en/symbols.dic of NVDA, read
# 2026-12-08) does to the symbols of a date, a time, an amount and a telephone
# number: (replacement, level, preserve), as characterProcessing applies them
_NVDA_ENGLISH = {
    "/": ("slash", 100, "never"),
    "+": ("plus", 100, "never"),
    "%": ("percent", 100, "never"),
    "#": ("number", 100, "never"),
    "-": ("dash", 200, "always"),
    "(": ("left paren", 200, "always"),
    ")": ("right paren", 200, "always"),
    ":": ("colon", 200, "norep"),
    "$": ("dollar", 300, "norep"),
    "\u00a3": ("pound", 300, "norep"),
    ",": ("comma", 300, "always"),
}


def nvda_english(text, level):
    """`text` after NVDA's symbol processing with its English table at
    `level`, for the symbols above; a period before a digit is the table's
    decimal point, which is always kept. _regexpRepl() of NVDA's
    characterProcessing.py: the replacement from the symbol's level up, the
    symbol itself where it is preserved, else a space."""
    out = []
    for i, c in enumerate(text):
        row = _NVDA_ENGLISH.get(c)
        if c == "-" and i + 1 < len(text) and text[i + 1].isdigit() and (i == 0 or not text[i - 1].isalnum()):
            # The table's "negative number"
            out.append(" minus ")
        elif row is None:
            out.append(c)
        else:
            replacement, symbol_level, preserve = row
            kept = preserve == "always" or (preserve == "norep" and level < symbol_level)
            suffix = c if kept else " "
            out.append(" %s%s" % (replacement, suffix) if level >= symbol_level else suffix)
    return "".join(out)


def english_vectors():
    """The rows of english_text.tsv: level, the text as written, what reaches
    the engine."""
    rows = []
    with open(os.path.join(HERE, "english_text.tsv"), encoding="utf-8") as f:
        for line in f:
            line = line.rstrip("\n")
            if line and not line.startswith("#"):
                level, written, reaches = line.split("\t")[:3]
                rows.append((int(level), written, reaches))
    return rows


def test_english():
    """English text keeps what its dates and telephone numbers need
    (_english.py), and is never given the spaced dates of the other
    languages."""
    live = plugin.GlobalPlugin()
    kept = _english.kept
    for text, expected in (
        ("03/04/2027", "03-04-2027"),
        ("3/4/2027", "3-4-2027"),
        ("on 03/04/2027 at 5pm", "on 03-04-2027 at 5pm"),
        ("13/04/2027", "13-04-2027"),
        ("+44 20 7946 0958", "plus 44 20 7946 0958"),
        ("+1 (212) 555-0123", "plus 1 (212) 555-0123"),
        ("+441632960123", "plus 441632960123"),
        ("call +61 2 5550 1234 now", "call plus 61 2 5550 1234 now"),
    ):
        check("English, level none: %a goes on as %a, got %a" % (text, expected, kept(text)), kept(text) == expected)
        check("English, level some: %a is NVDA's" % text, kept(text, 100) == text)
        check("English: %a twice is once" % text, kept(kept(text)) == kept(text))
    for text in (
        # A year of two figures, and what is no date and no telephone number
        "3/4/27", "1/2", "24/7", "50/50", "km/h", "1/2/2027/3", "A03/04/2027", "03/04/2027.5", "03/04/0027",
        "+5", "+1234567", "2+2", "a+44 20 7946 0958", "++44 20 7946 0958",
        # What NVDA's table keeps by itself
        "2027-03-04", "03.04.2027", "10:30", "$5.99", "(212) 555-0123", "Hello.",
    ):
        check("English: %a is left alone, got %a" % (text, kept(text)), kept(text) == text)

    # Through the filter: the driver with an English Language setting, and
    # one that speaks Croatian and gets an English stretch
    for level in (0, 100, 200, 300):
        settings(level, "en_GB")
        british = EnglishDriver("en_gb")
        out = filtered(british, ["03/04/2027 and 18.11.2026"])
        expected = "03-04-2027 and 18.11.2026" if level == 0 else "03/04/2027 and 18.11.2026"
        check("level %d: the English driver's date is English's, and no period is carried" % level, out[0] == expected)
    settings(0, "hr_HR")
    croatian = EnglishDriver("hr")
    out = filtered(croatian, ["18/11/2026", LangChangeCommand("en_US"), "11/18/2026", LangChangeCommand("hr"), "18/11/2026"])
    check("an English stretch in Croatian text is English's, the Croatian text is spaced",
          [out[0], out[2], out[4]] == ["18. 11. 2026", "11-18-2026", "18. 11. 2026"])
    settings(0, "hr_HR", auto_language=False)
    out = filtered(croatian, ["18/11/2026", LangChangeCommand("en_US"), "11/18/2026"])
    check("without automatic language switching the driver speaks its own language", out[2] == "18. 11. 2026")
    # NVDA's language is another one than the driver's (the voice's language is not trusted)
    settings(0, "sl_SI", auto_language=False)
    out = filtered(EnglishDriver("en_au"), ["03/04/2027 3.14"])
    check("the driver speaks English while NVDA processes Slovenian: English's date, the period carried",
          out[0] == "03-04-2027 3%s14" % CARRIER)
    # SAPI5 with a Laprdus English voice
    settings(0, "en_GB")
    sapi = Synth("sapi5", LAPRDUS_EN_GB.id, [LAPRDUS_EN_GB, LAPRDUS_HR, OTHER_EN])
    check("sapi5 with a Laprdus English voice: English's date", filtered(sapi, ["03/04/2027"]) == ["03-04-2027"])
    out = filtered(sapi, [LangChangeCommand("hr"), "18/11/2026"])
    check("sapi5, a Croatian stretch under a Laprdus English voice is spaced", out[1] == "18. 11. 2026")
    other = Synth("sapi5", OTHER_EN.id, [LAPRDUS_EN_GB, OTHER_EN])
    text = ["03/04/2027"]
    check("sapi5 with another vendor's English voice is left alone", filtered(other, text) is text)

    # What reaches the engine: the filter, then NVDA's English table
    british = EnglishDriver("en_gb")
    rows = english_vectors()
    check("english_text.tsv has its rows", len(rows) >= 40)
    for level, written, reaches in rows:
        settings(level, "en_GB")
        out = nvda_english(filtered(british, [written])[0], level)
        out = " ".join(out.split())
        check("level %d: %a reaches the engine as %a, got %a" % (level, written, reaches, out), out == reaches)
    live.terminate()


def test_idempotent():
    settings(0, "sl_SI")
    synth = Synth("laprdus", "zvonko")
    context = plugin._speechContext(_speechFilter.laprdus_speaker(synth))
    sequence = ["Rojen je 18.11.2026, ob 8.30, 18/11/2026, 18.XI.2026 in 2026-11-18T10:30."]
    once = _speechFilter.filter_sequence(sequence, context)
    twice = _speechFilter.filter_sequence(once, context)
    check("the filter changed the text", once != sequence)
    check("applying it twice is applying it once", twice == once)


GRAVE, TAG = "`", "\u2035"


def test_voice_tags():
    """With the voice tags on, the backquote of every valid one is carried
    past NVDA, which names it or drops it; any other backquote is NVDA's.
    The examples are those of the engine's own tests (src/common/markup)."""
    live = plugin.GlobalPlugin()
    laprdus = Synth("laprdus", "zvonko")
    settings(0, "hr_HR")
    text = "`vs75 Brzo."
    sequence = [text, IndexCommand(1)]
    check("the tags are off until they are switched on", filtered(laprdus, sequence) is sequence)
    laprdus.voiceTags = True
    for level in (0, 100, 200, 300):
        settings(level, "hr_HR")
        out = filtered(laprdus, sequence)
        check("level %d: a tag is carried" % level, out == [TAG + "vs75 Brzo.", sequence[1]])
    for valid in (
        "`vs75", "`vs75.", "`vs75, dalje", "a `vb60 b", "`v3`vs80 b", "(`p500)", "\"`vf0 b", "„`vv20 b", "\n`vh1 b",
        "`vr100 `vy0 b", "`ts0 `ts3 b", "`lhr `lsr `lbs `lsl b", "`00 `0 `4 b", "`v0 `v8 b", "`vg1 `ty0 `da1 `pp0 b",
        "`vs999 b", "`vs75-", "`vs75!",
    ):
        out = filtered(laprdus, [valid])[0]
        check("%a is carried" % valid, out == valid.replace(GRAVE, TAG))
    for text in (
        "`", "``", "`p1`", "a`vs75", "`VS75", "`vs", "`vs7a", "`v9", "`v10", "`ts4", "`5", "`01", "`lde", "`vs75_1", "`0.5",
        "`vs50,5", "`vs75č", "`let x = 1`", "`p", "```", "`vg2", "`ls -l`",
    ):
        out = filtered(laprdus, [text])
        check("%a is left alone" % text, out[0] == text)
    check("a tag next to a piece of code", filtered(laprdus, ["`vs75 `p1` b"])[0] == TAG + "vs75 `p1` b")
    row = GRAVE + "vs1" + ("`vs2" * 5000)
    check("a row of tags", filtered(laprdus, [row])[0] == row.replace(GRAVE, TAG))
    context = plugin._speechContext(_speechFilter.laprdus_speaker(laprdus), voiceTags=True)
    once = _speechFilter.filter_text("`vs75`vb20 u 18/11/2026, `p1`", "hr_HR", context)
    check("a tag and a date in one text", once == TAG + "vs75" + TAG + "vb20 u 18/11/2026, `p1`"
          or once == TAG + "vs75" + TAG + "vb20 u 18. 11. 2026, `p1`")
    check("applying it twice is applying it once", _speechFilter.filter_text(once, "hr_HR", context) == once)
    check("another synthesizer's text is left alone", filtered(Synth("espeak", "hr"), sequence) is sequence)

    # A SAPI5 voice follows settings.json
    folder = tempfile.mkdtemp()
    path = os.path.join(folder, "settings.json")
    live._settingsFile = _voiceTags.SettingsFile(path)
    sapi = Synth("sapi5", LAPRDUS_HR.id, [LAPRDUS_HR])
    settings(0, "hr_HR")

    def carried(content, time):
        if content is not None:
            with open(path, "wb") as f:
                f.write(content)
            os.utime(path, (time, time))
        return filtered(sapi, sequence)[0] == TAG + "vs75 Brzo."

    try:
        check("SAPI5 without a settings.json: no tags", not carried(None, 0))
        check("SAPI5: on in settings.json", carried(b'{"speech": {"voice_tags": true}}', 1000))
        check("SAPI5: switched off in the file", not carried(b'{"speech": {"voice_tags": false}}', 2000))
        check("SAPI5: a byte order mark and trailing commas are read",
              carried(b'\xef\xbb\xbf{"a": "x,}", "speech": {"voice_tags": true,},}', 3000))
        for number, content in enumerate((b"", b"[]", b"{", b'{"speech": 1}', b'{"speech": {"voice_tags": "true"}}')):
            check("SAPI5: %a leaves the tags off" % content, not carried(content, 4000 + number))
        check("SAPI5: another vendor's voice is left alone",
              filtered(Synth("sapi5", OTHER_EN.id, [OTHER_EN]), sequence) is sequence)
    finally:
        shutil.rmtree(folder, ignore_errors=True)
    live.terminate()


def test_voice_tags_in_an_old_nvda():
    """NVDA before 2024.2: the same tags through the hook before processText()."""
    real = plugin.filter_speechSequence
    plugin.filter_speechSequence = None
    module = old_speech_module()
    sys.modules["speech.speech"] = S.speech.speech = module
    live = None
    try:
        live = plugin.GlobalPlugin()
        synth = S.CURRENT_SYNTH[0] = Synth("laprdus", "zvonko")
        settings(0, "hr_HR")
        text = "`lsl Dober dan."
        check("old NVDA: the tags are off until they are switched on", text in module.speak([text]))
        synth.voiceTags = True
        check("old NVDA: a tag without a digit is carried", TAG + "lsl Dober dan." in module.speak([text]))
    finally:
        if live is not None:
            live.terminate()
        plugin.filter_speechSequence = real
        sys.modules.pop("speech.speech", None)
        if hasattr(S.speech, "speech"):
            del S.speech.speech


def test_dates():
    """A date in a written form NVDA would break goes to NVDA's symbol
    processing as "18. 11. 2026", which it leaves alone; a period between
    digits is the carrier's; what is no date is untouched, and a separator
    NVDA speaks at the user's level is left to NVDA."""
    spaced = _dates.spaced_dates
    for text in (
        "18/11/2026", "18-11-2026", "18‑11‑2026", "2026-11-18", "2026/11/18", "11/18/2026",
        "18.XI.2026", "18. XI. 2026", "18/XI/2026", "18-XI-2026", "18. XI. 2026",
    ):
        check("%a is the spaced date, got %a" % (text, spaced(text)), spaced(text) == "18. 11. 2026")
        check("%a inside a sentence" % text, spaced("Danes je %s." % text) == "Danes je 18. 11. 2026.")
    check("a slashed date with leading zeros", spaced("05/03/1985") == "5. 3. 1985")
    check("a two-digit year after slashes", spaced("18/11/26") == "18. 11. 26")
    check("the time of ISO 8601", spaced("2026-11-18T10:30") == "18. 11. 2026 10:30")
    # The offset of a time zone is no second time of a range (ISSUES.md I-178)
    check("the offset of ISO 8601", spaced("2026-11-18T10:30-05:00") == "18. 11. 2026 10:30 -05:00")
    check("the offset behind seconds", spaced("2026-11-18T10:30:15-05:00.") == "18. 11. 2026 10:30:15 -05:00.")
    check("the offset with a plus", spaced("2026-11-18T10:30+01:00") == "18. 11. 2026 10:30+01:00")
    for text in (
        # The periods between digits are carried, not rewritten
        "18.11.2026", "2026.11.18", "18.11.", "05.03.1985", "18. 11. 2026", "18. 11. 2026",
        # No dates
        "1/2", "24/7", "50/50", "PS/2", "10-15", "716-844", "10-12-14", "1/2/2026/3", "2026-11-18-4",
        "32/11/2026", "18/13/2026", "2026-13-18", "3.14", "192.168.1.1", "10.10.10.10", "1.000.000",
        "A18/11/2026", "18/11/2026a", "18/11/2026.5", "tel. 05-03-1985", "1. I. Kant", "12:30", "www.rtvslo.si",
        "Dobar dan.",
    ):
        check("%a is left alone, got %a" % (text, spaced(text)), spaced(text) == text)
    # At "some" NVDA names the period and the slash, at "most" the hyphen too
    check("slashes are NVDA's at the level some", spaced("18/11/2026", 100) == "18/11/2026")
    check("periods before a Roman month are NVDA's at the level some", spaced("18.XI.2026", 100) == "18.XI.2026")
    check("hyphens are silent at the level some", spaced("2026-11-18", 100) == "18. 11. 2026")
    check("hyphens are NVDA's at the level most", spaced("2026-11-18", 200) == "2026-11-18")
    # For every date all of the line before it was looked through: 100 kB held NVDA for
    # half a minute (ISSUES.md I-282)
    began = time.perf_counter()
    spaced('{"datum":"2026-11-18","iznos":12.5},' * 3000 + "18/11/2026 " * 9000)
    check("a long line of dates is no work", time.perf_counter() - began < 5)


PERIOD, SLASH, PERCENT, COMMA, DEGREE, HYPHEN = "\u2024\uff0f\uff05\u066b\u2e30\u2011"
PERIOD_BEFORE_LETTER = "\u2e33"


def test_signs():
    """The signs a number is read by reach the engine (_signs.py), at the levels
    where NVDA would drop them or say minus; the rest is NVDA's (I-195, I-196).
    What the engine makes of them is tested there:
    the_carried_signs_of_a_number_are_themselves_again."""
    live = plugin.GlobalPlugin()
    laprdus = Synth("laprdus", "zvonko")
    p, s, r, c, d, h, l = PERIOD, SLASH, PERCENT, COMMA, DEGREE, HYPHEN, PERIOD_BEFORE_LETTER

    def out(text, level=0, language="hr_HR"):
        settings(level, language)
        result = filtered(laprdus, [text])[0]
        check("twice is once: %a" % text, filtered(laprdus, [result])[0] == result)
        return result

    # text, what NVDA is handed, and the level from which NVDA has it as written
    for text, carried, until in (
        ("1., 2. i 3. razred", "1%s, 2. i 3. razred" % p, 300),
        ("u članku 5.; ako", "u članku 5%s; ako" % p, 300),
        ("10.-15. svibnja", "10%s%s15. svibnja" % (p, h), 200),
        ("5.–7. 10. 2026.", "5%s–7. 10. 2026." % p, 200),
        ("5.10.-15.10.", "5.10%s%s15.10." % (p, h), 200),
        ("8.- €", "8%s- €" % p, 200),
        ("10%-20%", "10%s%s20%s" % (r, h, r), 200),
        ("1,5 %–2 %", "1,5 %s–2 %s" % (r, r), 200),
        ("od 10 % - 20 %", "od 10 %s - 20 %s" % (r, r), 200),
        ("od 10 %  - 20 %", "od 10 %s  - 20 %s" % (r, r), 200),
        # A share before a price is no range (I-262)
        ("Popust od 20% - 49,99 €", "Popust od 20%s - 49,99 €" % r, 200),
        ("Popust od 20 % – €50", "Popust od 20 %s – €50" % r, 200),
        ("70%-tni alkohol", "70%s-tni alkohol" % r, 200),
        # A fraction behind a number, which every level names by itself (I-275)
        ("Dodaj 1½ šalicu", "Dodaj 1\u2e311%s2 šalicu" % s, 1000),
        ("2 ¾ litre, ½ kg", "2\u2e313%s4 litre, ½ kg" % s, 1000),
        ("5 %-na raztopina", "5 %s-na raztopina" % r, 200),
        ("70%-en alkohol", "70%s-en alkohol" % r, 200),
        ("20$-30$", "20$%s30$" % h, 200),
        ("€-30", "€%s30" % h, 200),
        ("2023./2024.", "2023%s%s2024." % (p, s), 100),
        ("u sezoni 2020/21. je", "u sezoni 2020%s21. je" % s, 100),
        ("24./25. prosinca", "24%s%s25. prosinca" % (p, s), 100),
        ("5.a/5.b razred", "5%sa%s5%sb razred" % (l, s, l), 100),
        ("1/2 žličice", "1%s2 žličice" % s, 100),
        ("+385/91/234-5678", "+385%s91%s234-5678" % (s, s), 100),
        ("7.listopada", "7%slistopada" % l, 100),
        ("I., II. i III. razred", "I%s, II. i III. razred" % p, 300),
        ("XIX./XX. stoljeće", "XIX%s%sXX. stoljeće" % (p, s), 100),
        ("I/II razred", "I%sII razred" % s, 100),
        ("Račun 125.pdf", "Račun 125%spdf" % l, 100),
        # A sign between two numbers leaves one blank, as between thousands (I-281)
        ("160×200 cm", "160 × 200 cm", 100),
        ("160×200×20 cm", "160 × 200 × 20 cm", 100),
        ("150+250=400", "150 + 250 = 400", 100),
        ("125;300;450", "125 ; 300 ; 450", 200),
        ("|125|300|", "|125 | 300|", 200),
        ("10 000×200", "10 000 × 200", 100),
        ("2×50=100 €", "2×50 = 100 €", 100),
        ("RRI(1;100;200)", "RRI(1 ; 100 ; 200)", 200),
        # The bracket of an amount with a sign is no minus
        ("Razlika: (+20 €)", "Razlika: +20 €)", 100),
        ("(+ €1.234,50)", "+ €1.234,50)", 100),
        ("Cijena: (~20 €)", "Cijena: ~20 €)", 200),
        ("(„20 €“)", "„20 €“)", 200),
        ("(’20 €‘)", "’20 €‘)", 200),
        ("XVI.-XVII. stoljeće", "XVI%s-XVII. stoljeće" % p, 200),
        ("I.–IV. razred", "I%s–IV. razred" % p, 200),
        ("u 18. st., kada", "u 18. st%s, kada" % p, 300),
        ("u XIX. stolj.; ako", "u XIX. stolj%s; ako" % p, 300),
        ("у 18. ст., када", "у 18. ст%s, када" % p, 300),
        ("u XIX st., kada", "u XIX st%s, kada" % p, 300),
        # The end of a quotation, which the engine is told: Imam ih pet, not peti
        ("„Vidimo se 18.2.“", "„Vidimo se 18.2%s“" % l, 300),
        ("„Imam ih 5.“ rekao je", "„Imam ih 5%s“ rekao je" % l, 300),
        ("prema »članku 5.« i [čl. 6.]", "prema »članku 5%s« i [čl. 6%s]" % (l, l), 300),
        ("»Ivan Pavao II.«", "»Ivan Pavao II%s«" % l, 300),
        ("Bilo je to 1990.?", "Bilo je to 1990%s?" % p, 300),
        ("70%-тни алкохол", "70%s-тни алкохол" % r, 200),
        ("5 %-NA OTOPINA", "5 %s-NA OTOPINA" % r, 200),
        ("OD 10 % - 20 %", "OD 10 %s - 20 %s" % (r, r), 200),
        ("од 10 % - 20 %", "од 10 %s - 20 %s" % (r, r), 200),
        ("5.а/5.б разред", "5%sа%s5%sб разред" % (l, s, l), 100),
        ("5.A/5.B razred", "5%sA%s5%sB razred" % (l, s, l), 100),
        # The end of a sentence before an emoji or a closing quotation mark (I-325)
        ("Hvala!👍", "Hvala! 👍", 300),
        ("Hvala!❤️ Vidimo se", "Hvala! ❤️ Vidimo se", 300),
        ("Stiglo je.😀 Da", "Stiglo je. 😀 Da", 100),
        ("„Hvala!“ rekla je", "„Hvala! “ rekla je", 300),
        ("„Idemo.“ rekla je", "„Idemo. “ rekla je", 100),
        ("»Pridi!« je rekla", "»Pridi! « je rekla", 300),
        ("„Дођи.“ рекла је", "„Дођи. “ рекла је", 100),
        ("Super!!! Idemo", "Super! Idemo", 300),
        ("Super!!!😀", "Super! 😀", 300),
        ("Bravo!!", "Bravo!", 300),
        ("20 °C", "20 %sC" % d, None),
        ("17°–19°C", "17%s–19%sC" % (d, d), None),
        ("5°–10°", "5%s–10%s" % (d, d), None),
        ("22 °C→24 °C", "22 %sC→24 %sC" % (d, d), None),
    ):
        for level in (0, 100, 200, 300):
            expected = carried if until is None or level < until else text
            got = out(text, level)
            check("level %d: %a is %a, got %a" % (level, text, expected, got), got == expected)
    # NVDA's Unicode normalization, by default on since 2025.1, runs after the
    # symbols: it makes the sign itself of a carrier, or leaves it alone (I-198)
    for carrier, normalized in ((p, "."), (s, "/"), (r, "%"), (h, "\u2010"), (c, c), (d, d), (l, l)):
        got = unicodedata.normalize("NFKC", "5%s5" % carrier)
        check("normalization makes %a of %a" % (normalized, carrier), got == "5%s5" % normalized)
    check("a range of degrees with a hyphen", out("5°-10° i 3°") == "5%s%s10%s i 3°" % (d, h, d))
    # A sign no number is read by is NVDA's
    for text in (
        "20 %", "5 + 3", "5 °", "10 % - 20 %", "20 % - novo", "od 20 % - novo", "od 20 % do 49 €", "20 %-popust", "10-15", "-5", "datoteka.txt", "konec.", "A/B", "PS/2", "1. mjesto",
        "2.5", "2,5", "https://a.hr/b", "10–15", "3 - 2", "°C", "360° pogled", "20 °Č",
        "II. razred", "HI./XX", "I/O", "Vitamin C., B", "HI.-XX", "itd., a", "10. kost., a",
        # No thousands: 1_000 is one number, and these are none
        "1_000_000", "16×20", "160 × 200", "| 125 | 300 |", "3×1000", "160x200", "091·234·567", "12;30;450",
        # NVDA leaves these marks alone, or they end no sentence
        "„Idemo?“ rekla je", "Idemo! Da", "(Idemo!) Da", "a != b", "x!=y", "!important", "Hej!ti", "!!", "...“",
        # No amounts, and a minus
        "(+20 kg)", "(+385 91 234 5678)", "(+20)", "(−20 €)", "(20 €)", "(Pizza 20 €)",
    ):
        check("%a is left alone" % text, out(text) == text)
    # Slovenian writes the century out too since 2026-12-29 (I-330)
    for level in (0, 100):
        check("the period of a Slovenian st.", out("v 18. st., ko", level, "sl_SI") == "v 18. st%s, ko" % p)
        check("... and of stol.", out("v 18. stol., ko", level, "sl_SI") == "v 18. stol%s, ko" % p)
    # The Slovenian table makes a word of the decimal comma
    check("the Slovenian decimal comma is carried", out("2,5 kg", 0, "sl_SI") == "2%s5 kg" % c)
    check("at every level", out("1.234,5", 300, "sl_SI") == "1%s234%s5" % (p, c))
    check("not a comma between words", out("5, 6 in 7,", 0, "sl_SI") == "5, 6 in 7,")
    # Soft hyphens
    word = "raz\u00ad\u00adu\u00admije\u00advanje"
    check("a soft hyphen is taken out of its word", out(word) == "razumijevanje")
    check("and is NVDA's from the level at which it is named", out(word, 200) == word)
    check("another synthesizer gets everything as it was",
          filtered(Synth("espeak", "hr"), ["10%-20% " + word]) == ["10%-20% " + word])
    live.terminate()

    # NVDA before 2024.2
    settings(0, "hr_HR")
    with OldNVDA() as nvda:
        live = plugin.GlobalPlugin()
        check("old NVDA: the signs are carried", spoken(nvda, laprdus, ["1., 2. i 3."]) == ["1%s, 2. i 3." % p])
        check("old NVDA: a soft hyphen in a text without a digit", spoken(nvda, laprdus, [word]) == ["razumijevanje"])
        live.terminate()


def test_user_dictionaries():
    """The entries of the user's own speech dictionaries in NVDA find what is
    written. Until 2026-12-29 the signs were carried before them, so 24/7 or °C
    was not found, and NVDA copied and showed the other signs (I-283)."""
    laprdus = Synth("laprdus", "zvonko")
    word = "raz\u00adumi\u00adjevanje"

    def check_all(name, nvda):
        live = plugin.GlobalPlugin()
        try:
            for level in (0, 100, 200, 300):
                for language, pattern, replacement in (
                    ("hr_HR", "24/7", "dan i noć"), ("hr_HR", "°C", "stupnjeva"), ("hr_HR", "5.a", "peti a"),
                    ("hr_HR", "11/9/2001", "onaj dan"), ("hr_HR", "10%-20%", "malo"), ("hr_HR", "160×200", "krevet"),
                    ("sl_SI", "192.168.1.1", "usmerjevalnik"), ("sl_SI", "3,14", "pi"),
                ):
                    settings(level, language)
                    USER_DICTIONARY[:] = [(pattern, replacement)]
                    text = ["Danas 20 %s, 1." % pattern]
                    shown = FILTER.apply(list(text))
                    check("%s, level %d: an entry for %a is applied" % (name, level, pattern),
                          spoken(nvda, laprdus, shown) == ["Danas 20 %s, 1." % replacement])
                    check("%s, level %d: NVDA copies and shows %a as written" % (name, level, pattern), shown == text)
            settings(0, "hr_HR")
            USER_DICTIONARY[:] = [("razumijevanje", "shvaćanje")]
            check("%s: an entry finds a word with soft hyphens" % name,
                  spoken(nvda, laprdus, FILTER.apply(["Za " + word])) == ["Za shvaćanje"])
        finally:
            del USER_DICTIONARY[:]
            live.terminate()

    with OldNVDA() as nvda:
        check_all("NVDA before 2024.2", nvda)
        plugin.filter_speechSequence = FILTER
        check_all("NVDA 2024.2 and later", nvda)
        # One that reads its symbols otherwise: all of it before the dictionaries
        settings(0, "hr_HR")
        real = S.characterProcessing.processSpeechSymbols
        del S.characterProcessing.processSpeechSymbols
        try:
            live = plugin.GlobalPlugin()
            S.CURRENT_SYNTH[0] = laprdus
            carried = FILTER.apply([word + " 1., 2. i 18/11/2026"])
            check("without NVDA's processSpeechSymbols the filter carries the signs", live._symbolsHook is None
                  and carried == ["razumijevanje 1%s, 2. i 18. 11. 2026" % PERIOD])
            live.terminate()
        finally:
            S.characterProcessing.processSpeechSymbols = real


def test_builtin_dictionary():
    """NVDA's built-in dictionary puts blanks into iPhone and MP3; while
    Laprdus speaks it does not (_wordSplits.py, I-197)."""
    handler, dictionary = S.speechDictHandler, S.BUILTIN_DICTIONARY
    laprdus, other = Synth("laprdus", "zvonko"), Synth("espeak", "hr")
    sapi = Synth("sapi5", LAPRDUS_HR.id, [LAPRDUS_HR])

    class Definition:
        name = "builtin"

    Definition.dictionary = dictionary
    first = type("Temporary", (), {"name": "temp", "dictionary": S.SpeechDict()})

    def check_all(nvda):
        for text, split in (
            ("iPhone", "i Phone"), ("macOS", "mac OS"), ("YouTube", "You Tube"), ("MP3 128 kbps", "MP 3 128 kbps"),
            ("A17", "A 17"), ("0x80070005", "0x 80070005"), ("IPhone", "I Phone"), ("eRačun", "e Račun"),
        ):
            for synth in (laprdus, sapi):
                S.CURRENT_SYNTH[0] = synth
                check("%s, %s: %s stays as written" % (nvda, synth.name, text), dictionary.sub(text) == text)
            S.CURRENT_SYNTH[0] = other
            check("%s: another synthesizer gets %s" % (nvda, split), dictionary.sub(text) == split)
        S.CURRENT_SYNTH[0] = laprdus
        check("%s: capitals before a word are set off" % nvda, dictionary.sub("NVDAObject") == "NVDA Object")

    live = plugin.GlobalPlugin()
    check_all("NVDA up to 2025")
    live.terminate()
    check("terminate() gives NVDA its dictionary back", dictionary.sub("iPhone") == "i Phone"
          and "sub" not in dictionary.__dict__)
    kept = handler.__dict__.pop("dictionaries")
    handler.listAvailableSpeechDictDefinitions = lambda: [first, Definition]
    try:
        live = plugin.GlobalPlugin()
        check_all("NVDA 2026")
        ours = dictionary.sub
        dictionary.sub = lambda text: ours(text)
        live.terminate()
        check("a later add-on's wrapper stays, and gets NVDA's rules", dictionary.sub("iPhone") == "i Phone")
        del dictionary.sub
        # An NVDA that keeps its dictionaries otherwise
        handler.listAvailableSpeechDictDefinitions = lambda: 1 // 0
        del S.WARNINGS[:]
        live = plugin.GlobalPlugin()
        check("an NVDA without it still loads the plugin", live._builtinDictionaryHook is None and len(S.WARNINGS) == 1)
        live.terminate()
    finally:
        del handler.listAvailableSpeechDictDefinitions
        handler.dictionaries = kept


def test_symbols():
    path = os.path.join(ADDON, "locale", "sl", "symbols-laprdus.dic")
    with open(path, encoding="utf-8") as f:
        rows = [line.rstrip("\n").split("\t") for line in f if "\t" in line and not line.startswith("#")]
    symbols = dict((row[0], row[1:]) for row in rows)
    for symbol, name in (("«", "dvojni začetni narekovaj"), ("»", "dvojni zaključni narekovaj"),
                         ("-", "kratka črtica"), ("—", "črtica")):
        check("the Slovenian %s is %s at the level most and preserved" % (ascii(symbol), name),
              symbols.get(symbol) == [name, "most", "always"])


# --- An NVDA before 2024.2 (2023.3.4 is the last for Windows 7 and 8): no
# filter_speechSequence; speak() hands each text, with the language of its
# stretch, to processText() of its own module, which processes the symbols.
# speak() below is the two loops of speak() in source/speech/speech.py of
# NVDA 2023.3.4 (the same in 2019.3 to 2024.1), returning what it would hand
# the synthesizer (without the chunk separators).
# The entries of the user's speech dictionaries: (pattern, replacement)
USER_DICTIONARY = []


def old_speech_module(module=None):
    """`module` (a new speech.speech by default) with the processText() and
    speak() of NVDA before 2024.2."""
    if module is None:
        module = types.ModuleType("speech.speech")

    def processText(locale, text, symbolLevel):
        # NVDA applies the user's speech dictionaries first, then the symbols, with
        # the function characterProcessing has at that moment
        for pattern, replacement in USER_DICTIONARY:
            text = text.replace(pattern, replacement)
        return S.characterProcessing.processSpeechSymbols(locale, text, symbolLevel).strip()

    def speak(speechSequence, symbolLevel=None):
        conf = S.config.conf["speech"]
        auto, dialect = conf["autoLanguageSwitching"], conf["autoDialectSwitching"]
        curLanguage = defaultLanguage = S.speech.getCurrentLanguage()
        prevLanguage = None
        root = defaultLanguage.split("_")[0]
        sequence = []
        for item in speechSequence:
            if isinstance(item, LangChangeCommand):
                if not auto:
                    continue
                curLanguage = item.lang
                if not curLanguage or (not dialect and curLanguage.split("_")[0] == root):
                    curLanguage = defaultLanguage
            elif isinstance(item, str):
                if not item:
                    continue
                if auto and curLanguage != prevLanguage:
                    sequence.append(LangChangeCommand(curLanguage))
                    prevLanguage = curLanguage
                sequence.append(item)
            else:
                sequence.append(item)
        if symbolLevel is None:
            symbolLevel = conf["symbolLevel"]
        curLanguage = defaultLanguage
        for index, item in enumerate(sequence):
            if auto and isinstance(item, LangChangeCommand):
                curLanguage = item.lang
            if isinstance(item, str):
                # A global of the module, looked up at every call, as in NVDA
                sequence[index] = module.processText(curLanguage, item, symbolLevel)
        return sequence

    module.processText, module.speak = processText, speak
    return module


class OldNVDA:
    """NVDA before 2024.2 for the length of a with block: `layout` is
    "speech.speech" (2021.1 to 2024.1) or "speech" (2019.3 to 2020.4, where
    speak() is in the package itself). The module whose speak() to call is
    `self.module`."""

    def __init__(self, layout="speech.speech"):
        self.layout = layout

    def __enter__(self):
        self.saved = plugin.filter_speechSequence
        plugin.filter_speechSequence = None
        if self.layout == "speech":
            # No speech.speech: the package itself has speak() and processText()
            self.module = old_speech_module(S.speech)
        else:
            self.module = old_speech_module()
            S.speech.speech = self.module
            sys.modules["speech.speech"] = self.module
        return self

    def __exit__(self, *exc):
        plugin.filter_speechSequence = self.saved
        for name in ("speech", "processText", "speak"):
            if hasattr(S.speech, name):
                delattr(S.speech, name)
        sys.modules.pop("speech.speech", None)
        return False


def spoken(nvda, synth, sequence, symbolLevel=None):
    """What `nvda` hands `synth` for `sequence`: the texts only."""
    S.CURRENT_SYNTH[0] = synth
    return [item for item in nvda.module.speak(list(sequence), symbolLevel) if isinstance(item, str)]


def test_old_nvda():
    c = CARRIER
    laprdus = Synth("laprdus", "zvonko")
    sapi = Synth("sapi5", LAPRDUS_SL.id, [LAPRDUS_SL, OTHER_EN])
    other = Synth("espeak", "sl")
    text = ["Rojen je 16.4.1986.", IndexCommand(1)]
    for layout in ("speech.speech", "speech"):
        with OldNVDA(layout) as nvda:
            original = nvda.module.processText
            del S.WARNINGS[:]
            live = plugin.GlobalPlugin()
            check("%s: an NVDA without the filter gets the hook in front of processText()" % layout,
                  live._processTextHook is not None and nvda.module.processText is not original)
            check("%s: and no filter is registered" % layout, FILTER.handlers == [])
            check("%s: and nothing is logged" % layout, S.WARNINGS == [])
            settings(0, "sl_SI")
            check("%s, the Laprdus driver: the periods of the date are carried" % layout,
                  spoken(nvda, laprdus, text) == ["Rojen je 16%s4%s1986." % (c, c)])
            check("%s, sapi5 with Laprdus Slovenian: the periods are carried" % layout,
                  spoken(nvda, sapi, text) == ["Rojen je 16%s4%s1986." % (c, c)])
            check("%s, another synthesizer: NVDA's Slovenian table drops them, as before" % layout,
                  spoken(nvda, other, text) == ["Rojen je 16 4 1986."])
            live.terminate()
            check("%s: terminate() puts NVDA's processText() back" % layout, nvda.module.processText is original)
            check("%s: and the periods are NVDA's again" % layout,
                  spoken(nvda, laprdus, text) == ["Rojen je 16 4 1986."])

    with OldNVDA() as nvda:
        live = plugin.GlobalPlugin()
        for level in (0, 100, 200, 300):
            settings(level, "sl_SI")
            check("level %d: ob 8.30, 3.14 and 132.457 are carried" % level,
                  spoken(nvda, sapi, ["ob 8.30, 3.14 in 132.457"]) == ["ob 8%s30, 3%s14 in 132%s457" % (c, c, c)])
        settings(0, "hr_HR")
        check("Croatian: nothing is carried",
              spoken(nvda, laprdus, ["Rođen je 16.4.1986. u Zagrebu."]) == ["Rođen je 16.4.1986. u Zagrebu."])
        check("Croatian: a slashed date is spaced", spoken(nvda, laprdus, ["18/11/2026"]) == ["18. 11. 2026"])
        check("the level speak() is given is the level of the dates: slashes are NVDA's at some",
              spoken(nvda, laprdus, ["18/11/2026"], symbolLevel=100) == ["18/11/2026"])
        check("a Slovenian stretch inside Croatian text is carried, the rest is not",
              spoken(nvda, laprdus, ["Datum 18.11.2026", LangChangeCommand("sl"), "Rojen 18.11.2026"])
              == ["Datum 18.11.2026", "Rojen 18%s11%s2026" % (c, c)])
        settings(0, "sl_SI")
        english = [LangChangeCommand("en"), "18/11/2026 3.14", LangChangeCommand("sl_SI"), "3.14"]
        check("an English stretch SAPI gives another vendor's voice is left alone",
              spoken(nvda, sapi, english) == ["18/11/2026 3.14", "3%s14" % c])

        class Broken(Synth):
            @property
            def name(self):
                raise RuntimeError("the synthesizer cannot be read")

            @name.setter
            def name(self, value):
                pass

        del S.WARNINGS[:]
        check("an error in the filter hands NVDA the text as it was, and is in its log",
              spoken(nvda, Broken("x"), text) == ["Rojen je 16 4 1986."] and S.WARNINGS)

        # An add-on that wraps processText() and the symbols after the plugin did
        ours, symbols = nvda.module.processText, S.characterProcessing.processSpeechSymbols
        nvda.module.processText = lambda *a, **k: ours(*a, **k)
        S.characterProcessing.processSpeechSymbols = lambda *a, **k: symbols(*a, **k)
        wrappers = nvda.module.processText, S.characterProcessing.processSpeechSymbols
        live.terminate()
        check("terminate() leaves a later add-on's wrappers in place",
              (nvda.module.processText, S.characterProcessing.processSpeechSymbols) == wrappers)
        check("and the hooks under them no longer filter", spoken(nvda, laprdus, text) == ["Rojen je 16 4 1986."])
        S.characterProcessing.processSpeechSymbols = S.processSpeechSymbols

    def failing(locale, text, level):
        raise RuntimeError("the filter failed")

    module = old_speech_module()
    hook = _speechFilter.ProcessTextHook(module, failing)
    check("ProcessTextHook: a filter that raises hands on the text as it was",
          module.processText("sl", "16.4.1986", 0) == "16 4 1986")
    hook.remove()

    # With the filter, nothing is put before processText()
    with OldNVDA() as nvda:
        plugin.filter_speechSequence = FILTER
        original = nvda.module.processText
        live = plugin.GlobalPlugin()
        check("an NVDA with the filter (2024.2+) gets no hook there", live._processTextHook is None
              and nvda.module.processText is original and len(FILTER.handlers) == 1)
        live.terminate()


def test_old_and_new_nvda_hand_laprdus_the_same_text():
    """Through the hook (NVDA before 2024.2) Laprdus gets what it gets
    through the filter (2024.2 and later), at every level and language."""
    sequences = [
        ["Rojen je 18.11.2026 v Ljubljani.", IndexCommand(1)],
        ["Ura je 8.30.", "od 8.30 do 16.00", "3.14", "132.457", "192.168.1.1", "2026.11.18", "18.11."],
        ["a.5", "3. 4", ".5", "konec.", "www.rtvslo.si", "Dobar dan."],
        ["Rojen je 18.11.2026, ob 8.30, 18/11/2026, 18.XI.2026 in 2026-11-18T10:30."],
        ["Datum 18.11.2026", LangChangeCommand("sl"), "Rojen 18.11.2026", LangChangeCommand(None), "3.14"],
        [LangChangeCommand("en"), "18/11/2026 3.14", LangChangeCommand("sl_SI"), "3.14"],
        [LangChangeCommand("hr"), "18/11/2026"],
    ]
    synths = (
        Synth("laprdus", "zvonko"),
        Synth("sapi5", LAPRDUS_SL.id, [LAPRDUS_SL, OTHER_EN]),
        Synth("sapi5", LAPRDUS_SL.id, [LAPRDUS_SL]),
        Synth("sapi5", LAPRDUS_SL.id, [LAPRDUS_SL, OTHER_HR]),
        Synth("sapi5", OTHER_EN.id, [OTHER_EN, LAPRDUS_SL]),
        Synth("espeak", "sl"),
    )
    differ = []
    with OldNVDA() as nvda:
        for level in (0, 100, 200, 300):
            for language in ("sl_SI", "hr_HR"):
                for auto in (True, False):
                    settings(level, language, auto_language=auto)
                    for synth in synths:
                        for sequence in sequences:
                            plugin.filter_speechSequence = FILTER
                            new = plugin.GlobalPlugin()
                            S.CURRENT_SYNTH[0] = synth
                            through_filter = spoken(nvda, synth, FILTER.apply(list(sequence)))
                            new.terminate()
                            plugin.filter_speechSequence = None
                            old = plugin.GlobalPlugin()
                            through_hook = spoken(nvda, synth, sequence)
                            old.terminate()
                            if through_filter != through_hook:
                                differ.append((level, language, auto, synth.name, through_filter, through_hook))
    for case in differ[:5]:
        print("     differs: %r" % (case,))
    check("the hook and the filter hand Laprdus the same text in %d cases" % (4 * 2 * 2 * 6 * 7), differ == [])


# --- An NVDA before 2024.4 ignores the manifest's symbolDictionaries; the
# plugin loads the add-on's dictionary into NVDA's own symbol data. The fake
# below has the parts of characterProcessing that NVDA 2019.3 to 2024.3 share:
# SpeechSymbolProcessor.localeSymbols, a LocaleDataMap whose factory returns
# (builtin, user); SpeechSymbols.load(), which adds to the symbols; and
# clearSpeechSymbols(), which empties the caches.
class FakeSymbols:
    def __init__(self):
        self.symbols = {}
        self.files = []

    def load(self, fileName, allowComplexSymbols=True):
        self.files.append(os.path.basename(fileName))
        with open(fileName, encoding="utf-8-sig") as f:
            section = None
            for line in f:
                line = line.rstrip("\r\n")
                if not line or line.startswith("#"):
                    continue
                if line.endswith(":") and "\t" not in line:
                    section = line
                elif section == "symbols:":
                    row = line.split("\t")
                    self.symbols[row[0]] = row[1:]


class FakeLocaleDataMap:
    def __init__(self, factory):
        self._localeDataFactory = factory
        self._dataMap = {}

    def fetchLocaleData(self, locale):
        if locale not in self._dataMap:
            self._dataMap[locale] = self._localeDataFactory(locale)
        return self._dataMap[locale]


NVDA_SL = {"«": ["double dvojni začetni narekovaj", "none"], "»": ["double dvojni zaključni narekovaj", "none"],
           ".": ["pika", "some"]}


def fake_character_processing():
    module = types.ModuleType("characterProcessing")
    module.cleared = 0

    def factory(locale):
        if locale not in ("sl", "hr", "en"):
            raise LookupError(locale)
        builtin, user = FakeSymbols(), FakeSymbols()
        if locale == "sl":
            builtin.symbols.update((k, list(v)) for k, v in NVDA_SL.items())
        return builtin, user

    class SpeechSymbolProcessor:
        localeSymbols = FakeLocaleDataMap(factory)

    def clearSpeechSymbols():
        module.cleared += 1
        SpeechSymbolProcessor.localeSymbols._dataMap.clear()

    module.SpeechSymbolProcessor = SpeechSymbolProcessor
    module.clearSpeechSymbols = clearSpeechSymbols
    module.processSpeechSymbols = S.processSpeechSymbols
    return module


def test_old_nvda_symbol_dictionaries():
    found = _symbols.addon_dictionaries(ADDON)
    check("the add-on has a symbol dictionary for sl, and only for sl", sorted(found) == ["sl"])

    new = plugin.GlobalPlugin()
    check("NVDA 2024.4 and later load the dictionary themselves: no hook", new._symbolDictionaryHook is None)
    new.terminate()

    fake = fake_character_processing()
    symbols = fake.SpeechSymbolProcessor.localeSymbols
    original = symbols._localeDataFactory
    sys.modules["characterProcessing"] = fake
    try:
        symbols.fetchLocaleData("sl")
        del S.WARNINGS[:]
        live = plugin.GlobalPlugin()
        check("an NVDA before 2024.4 gets the hook", live._symbolDictionaryHook is not None
              and symbols._localeDataFactory is not original and S.WARNINGS == [])
        check("and NVDA's cached symbol data is cleared", fake.cleared == 1 and symbols._dataMap == {})
        builtin, user = symbols.fetchLocaleData("sl")
        check("the Slovenian data has the add-on's dictionary after NVDA's table",
              builtin.files == ["symbols-laprdus.dic"])
        check("» and « have the level most and are preserved",
              builtin.symbols["«"] == ["dvojni začetni narekovaj", "most", "always"]
              and builtin.symbols["»"] == ["dvojni zaključni narekovaj", "most", "always"])
        check("NVDA's other Slovenian symbols stay", builtin.symbols["."] == ["pika", "some"])
        check("the user's own symbols are not touched", user.files == [] and user.symbols == {})
        check("the Croatian data is NVDA's own", symbols.fetchLocaleData("hr")[0].files == [])
        try:
            symbols.fetchLocaleData("sl_SI")
            unknown = False
        except LookupError:
            unknown = True
        check("a locale NVDA has no data for is still unknown", unknown)
        live.terminate()
        check("terminate() gives NVDA its factory back and clears the caches again",
              symbols._localeDataFactory is original and fake.cleared == 2)
        check("and the Slovenian data is NVDA's own again",
              symbols.fetchLocaleData("sl")[0].symbols["«"] == ["double dvojni začetni narekovaj", "none"])

        # A dictionary that cannot be read leaves NVDA's data as it was
        hook = _symbols.SymbolDictionaryHook(fake, {"sl": os.path.join(HERE, "no such file.dic")}, S.logHandler.log)
        del S.WARNINGS[:]
        check("a missing dictionary leaves NVDA's table and is logged",
              symbols.fetchLocaleData("sl")[0].symbols["«"] == ["double dvojni začetni narekovaj", "none"]
              and len(S.WARNINGS) == 1)
        hook.remove()

        # An NVDA whose symbol data is kept otherwise gets no hook, and still loads the plugin
        del fake.SpeechSymbolProcessor
        del S.WARNINGS[:]
        other = plugin.GlobalPlugin()
        check("an NVDA without that factory gets no hook, and says so in its log",
              other._symbolDictionaryHook is None and len(S.WARNINGS) == 1)
        other.terminate()
    finally:
        sys.modules["characterProcessing"] = S.characterProcessing


def test_secure_mode():
    """In NVDA's secure mode (the sign-in screen and the other secure
    screens, where NVDA runs under the system's own account) the plugin adds
    no menu, and the menu's two items start no program. Until 2026-12-16
    the menu was there too, and its items started the Configurator and a web
    browser on that screen (I-75)."""
    started = []
    real_popen, real_open, real_dir = plugin.subprocess.Popen, webbrowser.open, plugin._ADDON_DIR
    had_arguments = hasattr(S.globalVars, "appArgs")
    real_arguments = getattr(S.globalVars, "appArgs", None)
    # An add-on folder with a Configurator in it, by each of its names
    folder = tempfile.mkdtemp(prefix="laprdus-addon-")
    driver = os.path.join(folder, "synthDrivers", "laprdus")
    os.makedirs(driver)
    for name in ("laprdgui64.exe", "laprdgui32.exe", "laprdgui32_legacy.exe"):
        open(os.path.join(driver, name), "w").close()
    plugin.subprocess.Popen = lambda command, **options: started.append(os.path.basename(command[0]))
    webbrowser.open = lambda url, *a, **k: started.append(url)
    plugin._ADDON_DIR = folder

    def loaded(arguments):
        """A plugin made under these arguments of NVDA: how many menus it
        asked for, how many speech filters it registered, and what its two
        menu items started."""
        if arguments is None:
            if hasattr(S.globalVars, "appArgs"):
                del S.globalVars.appArgs
        else:
            S.globalVars.appArgs = arguments
        del S.GUI_CALLS[:], started[:], FILTER.handlers[:]
        instance = plugin.GlobalPlugin()
        menus = len([call for call in S.GUI_CALLS if call[0] == instance._createMenu])
        filters = len(FILTER.handlers)
        instance._onConfigurator(None)
        instance._onWeb(None)
        instance.terminate()
        del S.GUI_CALLS[:]
        return menus, filters, list(started)

    def starts_both(programs):
        return len(programs) == 2 and programs[0].startswith("laprdgui") and programs[1].startswith("https://")

    try:
        menus, filters, programs = loaded(types.SimpleNamespace(secure=False))
        check("outside secure mode the plugin asks for its menu", menus == 1)
        check("... and the menu's items start the Configurator and the browser", starts_both(programs))
        menus, filters, programs = loaded(types.SimpleNamespace(secure=True))
        check("in secure mode the plugin asks for no menu", menus == 0)
        check("... and the menu's items start nothing", programs == [])
        check("... while the speech filter is registered as everywhere", filters == 1)
        menus, filters, programs = loaded(types.SimpleNamespace())
        check("arguments without the secure switch are not secure mode", menus == 1 and starts_both(programs))
        menus, filters, programs = loaded(None)
        check("an NVDA whose arguments cannot be read still gets its menu", menus == 1 and starts_both(programs))
    finally:
        plugin.subprocess.Popen, webbrowser.open, plugin._ADDON_DIR = real_popen, real_open, real_dir
        if had_arguments:
            S.globalVars.appArgs = real_arguments
        elif hasattr(S.globalVars, "appArgs"):
            del S.globalVars.appArgs
        del S.GUI_CALLS[:], FILTER.handlers[:]
        shutil.rmtree(folder, ignore_errors=True)


class _Slider:
    """A wx.Slider around a real, hidden trackbar of Windows."""

    made = []

    def __init__(self, high=2000):
        user32 = ctypes.windll.user32
        ctypes.windll.comctl32.InitCommonControls()
        user32.CreateWindowExW.restype = ctypes.c_void_p
        self.handle = user32.CreateWindowExW(0, "msctls_trackbar32", None, 0, 0, 0, 200, 30, None, None, None, None)
        self.destroyed = False
        S.winUser.sendMessage(self.handle, 0x0408, 0, high)  # TBM_SETRANGEMAX
        self.made.append(self)

    def __bool__(self):
        return not self.destroyed

    def GetHandle(self):
        if self.destroyed:
            raise RuntimeError("wrapped C/C++ object has been deleted")
        return self.handle

    def SetValue(self, position):
        S.winUser.sendMessage(self.handle, 0x0405, 1, position)  # TBM_SETPOS


class _Panel(S.VoiceSettingsPanel):
    """NVDA's voice settings panel of a synthesizer, with a slider for each
    of its numeric settings (_makeSliderSettingControl)."""

    def __init__(self, name, **sliders):
        S.Window.__init__(self)
        self.synth = types.SimpleNamespace(name=name)
        for setting, slider in sliders.items():
            setattr(self, setting + "Slider", slider)


def test_pause_sliders():
    """NVDA speaks a slider's value when its text changes. Windows gives a
    whole percentage, which most steps of 5 and 10 ms of 2000 do not change."""
    from globalPlugins.laprdus import _pauseSliders
    from NVDAObjects.IAccessible import IAccessible

    def chosen(obj):
        """The classes NVDA makes the object of, the first of them first."""
        classes = [type(obj)]
        plugin.GlobalPlugin.chooseNVDAObjectOverlayClasses(None, obj, classes)
        return classes

    def met(obj):
        """The object as NVDA makes it."""
        obj.__class__ = chosen(obj)[0]
        return obj

    def texts(slider, obj, step, top=2000):
        read = []
        for position in range(0, top + 1, step):
            slider.SetValue(position)
            read.append(obj.value)
        return read

    check("NVDA finds the method in the plugin's own class",
          "chooseNVDAObjectOverlayClasses" in plugin.GlobalPlugin.__dict__)
    pauses = {setting: _Slider() for setting in _pauseSliders.SETTINGS}
    rate, foreign = _Slider(100), _Slider()
    panel = _Panel("laprdus", rate=rate, **pauses)
    other = _Panel("another", pauseBetweenWords=foreign)
    gone = S.Window()
    gone.destroyed = True
    dialog = S.Window(S.Window(panel), other, gone)
    S.WINDOWS[:] = [gone, dialog]
    try:
        words = pauses["pauseBetweenWords"]
        plain = texts(words, IAccessible(words.handle), 5)
        check("as Windows gives them, most steps of the slider say nothing new", len(set(plain)) == 101)
        for setting, slider in pauses.items():
            step = 5 if setting == "pauseBetweenWords" else 10
            read = texts(slider, met(IAccessible(slider.handle)), step)
            check("%s: every step is spoken, in milliseconds" % setting,
                  read == ["%d ms" % position for position in range(0, 2001, step)])
        check("the value is never taken from NVDA's cache", _pauseSliders.PauseSlider._cache_value is False)

        def untouched(name, obj):
            check(name, chosen(obj) == [type(obj)])

        untouched("a slider of 0 to 100 of the same panel stays NVDA's", IAccessible(rate.handle))
        check("... and is read as before", texts(rate, met(IAccessible(rate.handle)), 1, 100)
              == [str(position) for position in range(101)])
        untouched("another synthesizer's slider stays NVDA's", IAccessible(foreign.handle))
        untouched("another program's window stays NVDA's", IAccessible(words.handle, processID=os.getpid() + 1))
        untouched("the slider's own parts stay NVDA's", IAccessible(words.handle, role=43))
        untouched("another control stays NVDA's", IAccessible(words.handle, windowClassName="Button"))
        untouched("an object that is not read through MSAA stays NVDA's", types.SimpleNamespace())
        # A panel in the middle of its closing, and one that is gone
        words.destroyed = True
        untouched("a destroyed slider is passed over", IAccessible(words.handle))
        comma = pauses["pauseAfterComma"]
        check("... and the others of its panel are found",
              chosen(IAccessible(comma.handle)) == [_pauseSliders.PauseSlider, IAccessible])
        panel.destroyed = True
        untouched("a destroyed panel is passed over", IAccessible(comma.handle))
        S.WINDOWS[:] = []
        untouched("without the voice settings open nothing is found", IAccessible(comma.handle))
        # An error in the search leaves the slider as it was, and is logged
        panel.destroyed = False
        panel.getSettings = lambda: 1 // 0
        S.WINDOWS[:] = [panel]
        del S.WARNINGS[:]
        untouched("an error in the search costs only the milliseconds", IAccessible(comma.handle))
        check("... and is written to NVDA's log", len(S.WARNINGS) == 1)
        real, plugin._pauseSliders = plugin._pauseSliders, None
        try:
            untouched("an NVDA the module does not load in goes on without it", IAccessible(comma.handle))
        finally:
            plugin._pauseSliders = real
    finally:
        S.WINDOWS[:] = []
        while _Slider.made:
            ctypes.windll.user32.DestroyWindow(ctypes.c_void_p(_Slider.made.pop().handle))


if __name__ == "__main__":
    test_registration()
    test_synthesizers()
    test_slovenian()
    test_croatian()
    test_spanish()
    test_english()
    test_language_switching()
    test_idempotent()
    test_voice_tags()
    test_voice_tags_in_an_old_nvda()
    test_dates()
    test_signs()
    test_user_dictionaries()
    test_builtin_dictionary()
    test_symbols()
    test_old_nvda()
    test_old_and_new_nvda_hand_laprdus_the_same_text()
    test_old_nvda_symbol_dictionaries()
    test_secure_mode()
    test_pause_sliders()
    print("%d failed" % len(failures))
    sys.exit(1 if failures else 0)

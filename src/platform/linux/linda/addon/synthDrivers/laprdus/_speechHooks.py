# Laprdus for Linda: the text Laprdus gets is the text as written.
#
# Linda reads the symbols of a text by its tables before a synthesizer gets it,
# and applies a built-in speech dictionary for synthesizers that read iPhone or
# MP3 as one word. Dates, the signs of numbers and the voice tags would be lost
# on the way. The rules that carry them past Linda are those of the NVDA add-on:
# _speechFilter.py, _dates.py, _english.py, _signs.py, _voiceTags.py and
# _wordSplits.py are its files (src/platform/windows/nvda/addon/globalPlugins/laprdus), which the
# build puts next to this one. Change them there.
#
# In NVDA a global plugin installs them, for the Laprdus SAPI5 voices too. Here
# the driver does: they are needed while it speaks and at no other time, and a
# driver is there before the first word is spoken, a global plugin is not.

import characterProcessing
import config
import speechDictHandler
import synthDriverHandler
from logHandler import log
from speech import speech as speechModule

from . import _speechFilter, _wordSplits

#: Numbers with a period in every shape Linda's tables have a rule for. The
#: German one keeps the period of 0.0 and reads that of a date as a word.
_PERIODS = "0.0 18.11.2026 12.30 192.168.1.1"


class SpeechHooks:
    """The three places in Linda where the text of a driver is kept as written.
    They do nothing while another synthesizer speaks. remove() takes them out;
    the driver makes new ones each time it starts.

    speak() hands a text to processText(), which applies the user's speech
    dictionaries and then the symbols. The signs are carried between the two, so
    that an entry of the user's own for 24/7 or °C finds what is written
    (ISSUES.md I-283); only the soft hyphens, which no entry has, go before the
    dictionaries. None of it is done in filter_speechSequence: what goes through
    that filter is also what Linda shows in braille and in the speech viewer and
    copies as the last spoken text."""

    def __init__(self, driver):
        self._driver = driver
        self._dictionaryHook = None
        self._textHook = _speechFilter.ProcessTextHook(speechModule, self._filterBeforeDictionaries)
        self._symbolsHook = _speechFilter.ProcessTextHook(characterProcessing, self._filterText, "processSpeechSymbols")
        try:
            dictionary = _wordSplits.builtin_dictionary(speechDictHandler)
            if dictionary is not None:
                self._dictionaryHook = _wordSplits.BuiltinDictionaryHook(dictionary, self._speaks)
        except Exception:
            log.debugWarning("Laprdus: the built-in speech dictionary could not be replaced", exc_info=True)

    def remove(self):
        self._textHook.remove()
        self._symbolsHook.remove()
        if self._dictionaryHook is not None:
            self._dictionaryHook.remove()
            self._dictionaryHook = None
        self._driver = None

    def _speaks(self):
        return self._driver is not None and synthDriverHandler.getSynth() is self._driver

    def _filterBeforeDictionaries(self, locale, text, symbolLevel):
        return self._filterText(locale, text, symbolLevel, _speechFilter.before_dictionaries)

    def _filterText(self, locale, text, symbolLevel, rewrite=None):
        """One text on its way to Linda's symbols, which are those of `locale`."""
        # Most texts have nothing to rewrite
        if not _speechFilter.may_rewrite(text) or not self._speaks():
            return text
        try:
            return (rewrite or _speechFilter.filter_text)(text, locale, self._context(int(symbolLevel)))
        except Exception:
            log.debugWarning("Laprdus: the speech filter failed", exc_info=True)
            return text

    def _context(self, level):
        """What the filter asks about Linda, for one text."""
        conf = config.conf["speech"]

        def keeps(locale, sample):
            # Whether Linda's table for the locale leaves the signs between digits
            # alone at this level; where it cannot tell, they are carried, which does
            # no harm
            try:
                return characterProcessing.processSpeechSymbols(locale, sample, level) == sample
            except Exception:
                return False

        return _speechFilter.Context(
            level=level,
            auto_language=bool(conf["autoLanguageSwitching"]),
            # For a whole sequence: here Linda has worked out the text's language
            language=None,
            auto_dialect=False,
            keeps_period=lambda locale: keeps(locale, _PERIODS),
            keeps_comma=lambda locale: keeps(locale, "0,0"),
            speaks=_speechFilter.laprdus_speaker(self._driver),
            lang_change=None,
            english=_speechFilter.laprdus_english(self._driver),
            voice_tags=bool(self._driver.voiceTags),
        )

# -*- coding: UTF-8 -*-
# Laprdus NVDA add-on: the text NVDA hands Laprdus is the text as written.
#
# NVDA processes the symbols of a text by the table of the language being
# spoken before any synthesizer gets it, and its tables differ: the
# Croatian, Serbian, Bosnian and English ones keep a period between two
# digits (their "decimal point" pattern), the Slovenian one makes the comma
# its decimal point and turns the period into a space, or into "pika" from
# the level "some" up. Laprdus then got "18 11 2026" for 18.11.2026, and
# "ob 8 30", "3 14" and "132 457", in Slovenian only, while every other
# platform and the other languages got the digits with their period.
#
# filter_text() runs right before NVDA's symbol processing whenever Laprdus
# speaks: through its own NVDA driver or through NVDA's SAPI5 driver with a
# Laprdus voice (the report of 2026-11-23 came from there). speak() hands every
# text of a sequence, with the language of its stretch, to processText(), which
# applies the user's speech dictionaries and then calls processSpeechSymbols()
# of characterProcessing: ProcessTextHook stands in front of that one, in every
# NVDA from 2019.3 on. Until 2026-12-29 it was done before the dictionaries
# (speech.extensions.filter_speechSequence, which NVDA has from 2024.2 on, and
# processText() before that), and an entry of the user's own for 24/7, °C or
# 5.a found another sign there and was not applied (ISSUES.md I-283); what NVDA
# copies as the last spoken text and shows in braille had the other sign too.
# For each text it
#
# 1. takes the soft hyphens out of its words (_signs.py),
# 2. writes a date whose separators NVDA would drop as "18. 11. 2026"
#    (_dates.py),
# 3. writes the other signs its numbers are read by as characters no table of
#    NVDA names, where NVDA would drop them at the user's level (_signs.py),
# 4. writes a period between two digits as such a one, the one dot leader
#    (U+2024), and a comma as U+066B, wherever NVDA's table for that text would
#    not keep them (the Slovenian one: "2 celih,5"),
# 5. puts a blank behind the period or exclamation mark that ends a sentence
#    before an emoji or a closing quotation mark, where NVDA would drop it
#    (_signs.py), and
# 6. where the user has switched the voice tags on, writes the backquote of
#    every one as a character NVDA leaves alone (_voiceTags.py).
#
# The engine reads those characters as the signs again
# (restore_carried_signs() in src/common/text/numbers/mod.rs), before its
# dictionaries and numbers.
#
# before_dictionaries() is what is left in front of the user's dictionaries: the
# soft hyphens, which no entry has.
#
# Laprdus therefore gets in Slovenian exactly what it gets in Croatian. A
# stretch NVDA's automatic language switching gives another synthesizer's
# voice through SAPI5 is left as NVDA would send it.
#
# English text (2026-12-08) is not given the dates of step 1, which English
# would read as three numbers: it keeps what its own dates and telephone
# numbers need (_english.py). Step 2 is the same for it.
#
# No NVDA module is imported here: the global plugin hands everything in
# (tests/nvda/test_global_plugin.py runs it without NVDA). Python 3.7.
import re

from . import _dates, _english, _signs, _voiceTags

CARRIER = _signs.PERIOD
_PERIOD_BETWEEN_DIGITS = re.compile(r"(?<=[0-9])\.(?=[0-9])")

# The languages Laprdus speaks, and the three-letter codes of them
LAPRDUS_LANGUAGES = ("hr", "sr", "bs", "sl", "pl", "es")
_ALIASES = {"hrv": "hr", "srp": "sr", "bos": "bs", "slv": "sl", "pol": "pl", "spa": "es", "eng": "en"}
# NVDA's SAPI5 drivers: sapi5_32 is the 32-bit one of a 64-bit NVDA
_SAPI5_DRIVERS = ("sapi5", "sapi5_32")


def _primary(tag):
	"""The primary language of a tag ("sl" for "sl_SI", "sl-SI", "slv"), or None."""
	if not tag:
		return None
	primary = str(tag).strip().lower().replace("-", "_").split("_")[0]
	return _ALIASES.get(primary, primary) or None


def _is_laprdus(voice_id, voice_info):
	names = (voice_id, getattr(voice_info, "displayName", None))
	return any(name and "laprdus" in str(name).lower() for name in names)


def laprdus_speaker(synth):
	"""None when Laprdus does not speak through `synth`; otherwise a function
	that tells, for the language a LangChangeCommand chose (None: none), whether
	Laprdus still speaks that text."""
	name = getattr(synth, "name", None)
	if name == "laprdus":
		# The driver speaks every text, in one of its languages
		return lambda language: True
	if name not in _SAPI5_DRIVERS:
		return None
	try:
		voice = synth.voice
		voices = synth.availableVoices
	except Exception:
		return None
	if not _is_laprdus(voice, voices.get(voice) if hasattr(voices, "get") else None):
		return None

	def speaks(language):
		# SAPI picks the voice of a <lang> tag's language: a Laprdus voice for
		# its languages, another one for any other language when one is installed
		primary = _primary(language)
		if primary is None or primary in LAPRDUS_LANGUAGES:
			return True
		try:
			others = list(voices.items())
		except Exception:
			return True
		# English (2026-12-08): other vendors have voices of it too, and
		# Laprdus speaks the stretch where it has one of its own
		if any(
			_primary(getattr(info, "language", None)) == primary and _is_laprdus(voice_id, info)
			for voice_id, info in others
		):
			return True
		return not any(
			_primary(getattr(info, "language", None)) == primary and not _is_laprdus(voice_id, info)
			for voice_id, info in others
		)

	return speaks


def laprdus_english(synth):
	"""A function that tells, for the language a LangChangeCommand chose
	(None: none), whether Laprdus speaks that text in English; `synth` is one
	laprdus_speaker() knows.

	The add-on's driver says which language it will speak a stretch in
	(languageSpoken(): the stretch's when Laprdus speaks it, else its
	Language setting). Through SAPI5 an English stretch is English where a
	Laprdus voice of English is installed, and text without a language is
	English when the voice in use is one."""
	if getattr(synth, "name", None) == "laprdus":
		spoken = getattr(synth, "languageSpoken", None)

		def english(language):
			try:
				if callable(spoken):
					return _primary(spoken(language)) == "en"
				return _primary(language or getattr(synth, "language", None)) == "en"
			except Exception:
				return False

		return english

	def english(language):
		try:
			voices = synth.availableVoices
			if not language:
				return _primary(getattr(voices.get(synth.voice), "language", None)) == "en"
			return _primary(language) == "en" and any(
				_primary(getattr(info, "language", None)) == "en" and _is_laprdus(voice_id, info)
				for voice_id, info in list(voices.items())
			)
		except Exception:
			return False

	return english


def voice_tags_on(synth, settings_file):
	"""Whether the user has switched the voice tags on for the Laprdus voice
	that speaks through `synth`: the setting of the add-on's own driver, or for
	a SAPI5 voice that of settings.json (a _voiceTags.SettingsFile)."""
	if getattr(synth, "name", None) == "laprdus":
		return bool(getattr(synth, "voiceTags", False))
	return settings_file.voice_tags()


class Context(object):
	"""What filter_sequence() needs to know of NVDA.

	level: the punctuation level (characterProcessing.SymbolLevel);
	language: the language NVDA speaks by default (speech.getCurrentLanguage());
	auto_language, auto_dialect: NVDA's automatic language and dialect switching;
	keeps_period(locale), keeps_comma(locale): whether NVDA's table for
	`locale` keeps a period, a comma between digits at `level`;
	speaks(language): what laprdus_speaker() returned;
	lang_change: NVDA's LangChangeCommand class, or None;
	english(language): what laprdus_english() returned, or None where no
	text is English;
	voice_tags: what voice_tags_on() returned.
	"""

	def __init__(self, level, language, auto_language, auto_dialect, keeps_period, keeps_comma, speaks,
			lang_change, english=None, voice_tags=False):
		self.level = level
		self.language = language or ""
		self.auto_language = auto_language
		self.auto_dialect = auto_dialect
		self.keeps_period = keeps_period
		self.keeps_comma = keeps_comma
		self.speaks = speaks
		self.lang_change = lang_change
		self.english = english
		self.voice_tags = voice_tags


def carried_periods(text):
	"""`text` with every period between two digits written as the carrier."""
	return _PERIOD_BETWEEN_DIGITS.sub(CARRIER, text)


def may_rewrite(text):
	"""Whether filter_text() could change `text`: most texts have no digit, no
	voice tag, no soft hyphen, no list of Roman numerals and no sentence that ends
	before a closing mark."""
	return (
		any(c == "`" or c == _signs.SOFT_HYPHEN or c.isdigit() for c in text)
		or _signs.has_roman_sign(text)
		or _signs.has_sentence_end(text)
	)


def filter_text(text, language, context):
	"""One text of a speech sequence, which NVDA speaks in `language`,
	rewritten for NVDA's symbol processing when Laprdus speaks it; otherwise
	the text as it is. Applying it twice is applying it once."""
	# With automatic language switching NVDA hands the synthesizer the
	# language of every stretch, the default one too
	asked = language if context.auto_language else None
	if not text or not context.speaks(asked):
		return text
	text = _signs.without_soft_hyphens(text, context.level)
	if context.english is not None and context.english(asked):
		# English carries what its own numbers need
		text = _english.kept(text, context.level)
	else:
		text = _dates.spaced_dates(text, context.level)
		text = _signs.carried_signs(text, context.level)
	if _PERIOD_BETWEEN_DIGITS.search(text) and not context.keeps_period(language):
		text = carried_periods(text)
	if _signs.has_comma(text) and not context.keeps_comma(language):
		text = _signs.carried_commas(text)
	text = _signs.sentence_ends(text, context.level)
	if context.voice_tags:
		text = _voiceTags.carried_tags(text)
	return text


def before_dictionaries(text, language, context):
	"""One text of a speech sequence as the user's speech dictionaries see it: as
	written, without the soft hyphens inside its words."""
	if not text or not context.speaks(language if context.auto_language else None):
		return text
	return _signs.without_soft_hyphens(text, context.level)


def filter_sequence(sequence, context, rewrite=filter_text):
	"""The speech sequence with the texts Laprdus speaks put through `rewrite`
	(filter_text() or before_dictionaries()); the same list when nothing changed.
	Applying it twice is applying it once."""
	# The language of each stretch, as speech.speak() of NVDA works it out:
	# a LangChangeCommand counts only with automatic language switching, an
	# empty one, or one of the default language's other dialects without
	# dialect switching, means the default language
	default = context.language
	root = default.split("_")[0]
	language = default
	result = []
	changed = False
	for item in sequence:
		if context.lang_change is not None and isinstance(item, context.lang_change):
			if context.auto_language:
				language = getattr(item, "lang", None)
				if not language or (not context.auto_dialect and language.split("_")[0] == root):
					language = default
		elif isinstance(item, str) and item:
			text = rewrite(item, language, context)
			if text != item:
				item = text
				changed = True
		result.append(item)
	return result if changed else sequence


class ProcessTextHook(object):
	"""filter(locale, text, symbolLevel) in front of the function `name` of
	`module`, which takes the same three: processSpeechSymbols() of
	characterProcessing, or processText() of the speech module.

	In every NVDA speak() hands each text of a sequence, with the language of its
	stretch already worked out (automatic language and dialect switching), to
	processText(locale, text, symbolLevel), a global of its own module
	(speech.speech from 2021.1 on, the speech package before). That one applies
	the user's speech dictionaries and then calls
	characterProcessing.processSpeechSymbols(locale, text, symbolLevel), and is its
	only caller. filter() returns the text to hand on; an error in it hands on the
	text as it was. What filter() itself asks of the function (whether a table
	keeps a period) goes to the original.

	remove() puts the original back while the module still holds the hook's
	function; when another add-on has wrapped it since, the hook only stops
	filtering, so that add-on's wrapper keeps working.
	"""

	def __init__(self, module, filter, name="processText"):
		self._module = module
		self._name = name
		self._original = original = getattr(module, name)
		self._active = True
		self._filtering = False
		hook = self

		# (*level: NVDA's functions name the third one differently, and an add-on may
		# pass it by its name)
		def processText(locale, text, *level, **kwargs):
			if hook._active and not hook._filtering:
				hook._filtering = True
				try:
					text = filter(locale, text, level[0] if level else kwargs.get("level", kwargs.get("symbolLevel")))
				except Exception:
					pass
				finally:
					hook._filtering = False
			return original(locale, text, *level, **kwargs)

		processText.__doc__ = getattr(original, "__doc__", None)
		self._function = processText
		setattr(module, name, processText)

	@property
	def installed(self):
		"""Whether the hook still filters."""
		return self._active

	def remove(self):
		self._active = False
		if getattr(self._module, self._name, None) is self._function:
			setattr(self._module, self._name, self._original)

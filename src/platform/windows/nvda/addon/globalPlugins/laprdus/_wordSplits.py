# -*- coding: UTF-8 -*-
# Laprdus NVDA add-on: the words of a text are the words as written.
#
# NVDA applies its own built-in speech dictionary (builtin.dic) to every text,
# after the user's: it puts a space before a capital behind a small letter
# (iPhone: "i Phone"), between capitals and a word that begins with the last of
# them (NVDAObject: "NVDA Object") and between letters and a number (MP3: "MP 3",
# A17: "A 17", 0x80070005: "0x 80070005"). It is for synthesizers that read such a
# word as one. Laprdus splits them itself and knows more of them, so through NVDA
# alone iPhone, iOS, YouTube, WhatsApp, TikTok and GitHub were not the words of
# its dictionary, MP3 128 kbps was "tri tisuće sto dvadeset osam", and a
# hexadecimal number was no longer one (ISSUES.md I-197).
#
# BuiltinDictionaryHook answers for that one dictionary while Laprdus speaks. The
# second rule stays, behind two capitals or more, where the engine has none of its
# own. The user's dictionaries (temporary, voice, default) are applied before it and
# see the text as they always did, and every other synthesizer gets NVDA's rules.
# A stretch that NVDA's language switching hands another vendor's SAPI5 voice in the
# middle of a Laprdus one is not told apart here: it is not split either.
#
# No NVDA module is imported here: the global plugin hands speechDictHandler in.
# Python 3.7 (NVDA 2019.3).
import re

_CAPITALS_BEFORE_WORD = re.compile(r"(?<=[A-Z][A-Z])(?=[A-Z][a-z])")


def split_words(text):
	"""What NVDA's built-in dictionary is for Laprdus: "NVDA Object"."""
	return _CAPITALS_BEFORE_WORD.sub(" ", text)


def builtin_dictionary(speechDictHandler):
	"""NVDA's built-in speech dictionary, a list of entries with sub(text), or
	None. NVDA 2026 keeps a definition of each dictionary, and warns in its log of
	the old name `dictionaries`; the versions before have only that one."""
	listed = getattr(speechDictHandler, "listAvailableSpeechDictDefinitions", None)
	if listed is not None:
		for definition in listed():
			if definition.name == "builtin":
				return definition.dictionary
		return None
	return speechDictHandler.dictionaries.get("builtin")


class BuiltinDictionaryHook(object):
	"""split_words() in place of NVDA's built-in dictionary while speaks() says
	that Laprdus speaks. remove() gives NVDA its own back."""

	def __init__(self, dictionary, speaks):
		self._dictionary = dictionary
		self._original = original = dictionary.sub
		self._active = True
		hook = self

		def sub(text):
			if hook._active:
				try:
					if speaks():
						return split_words(text)
				except Exception:
					pass
			return original(text)

		self._function = sub
		dictionary.sub = sub

	def remove(self):
		self._active = False
		# The method of the class again, unless another add-on has wrapped ours
		if self._dictionary.__dict__.get("sub") is self._function:
			del self._dictionary.sub

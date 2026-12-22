# -*- coding: UTF-8 -*-
# Laprdus NVDA add-on: the voice tags of a text on their way past NVDA.
#
# A voice tag is a backquote and a short code in the text itself (`vs75 the
# rate, `vb60 the pitch; docs/laprdus.md has them all). NVDA knows the
# backquote as a symbol: it names it from the level "most" up and turns it
# into a space below that, in each of the tables of Laprdus's languages, so
# Laprdus got "vs75" and read it out. Where the user has switched the tags on
# (they are off by default), carried_tags() writes the backquote of every
# valid tag as U+2035, which no table of NVDA names, and the engine takes one
# there for the backquote (CARRIED_BACKQUOTE in src/common/markup/tags.rs).
# Every other backquote, as in the source of a program, stays NVDA's to read.
#
# What a valid tag is must be what the engine takes for one: code_at(),
# tag_at() and may_precede() of tags.rs. Change the two together;
# tests/nvda/test_global_plugin.py and the tests of tags.rs share their
# examples. No NVDA module is imported here. Python 3.7.
import json
import os
import re

CARRIED_BACKQUOTE = "\u2035"

# The code after the backquote: a run of ASCII letters and digits
_CODE = (
	r"(?:v[bfhrsvy][0-9]+|v[0-8]|p[0-9]+|ts[0-3]|l(?:bs|hr|sl|sr)|00|[0-4]|(?:da|pp|ty|vg)[01])"
	r"(?![A-Za-z0-9])"
)
# ... and where it ends: at the end of the text, at another tag, at a period
# or a comma that is not inside a number or a word, or at anything else that
# is neither a letter nor a digit
_TAG = re.compile(
	"[`\u2035](" + _CODE + r")(?=\Z|[`\u2035]" + _CODE + r"|[.,](?![^\W_])|[^\w`\u2035.,])"
)
_OPENING = "([{\"„“«»‚‘'"


def carried_tags(text):
	"""`text` with the backquote of every voice tag written as the carrier.
	Applying it twice is applying it once."""
	if "`" not in text:
		return text
	parts = []
	done = 0
	# Where a tag may stand whatever is before it: the start of the text and
	# the end of the tag before
	free = 0
	for quote in re.finditer("[`\u2035]", text):
		at = quote.start()
		if at != free and not (text[at - 1].isspace() or text[at - 1] in _OPENING):
			continue
		tag = _TAG.match(text, at)
		if tag:
			parts.append(text[done:at] + CARRIED_BACKQUOTE)
			done = at + 1
			free = tag.end()
	return "".join(parts) + text[done:]


# A string of a JSON text, or a comma with nothing but the end of its list or
# object after it, which the engine forgives a hand-edited file
_STRING_OR_TRAILING_COMMA = re.compile(r'("(?:[^"\\]|\\.)*")|,(?=\s*[\]}])', re.DOTALL)


class SettingsFile(object):
	"""The switch of the voice tags in the shared settings.json
	(speech.voice_tags), which the SAPI5 voices follow. The file is read again
	when it has changed; one that is missing or cannot be read leaves the tags
	off, as in the engine."""

	def __init__(self, path=None):
		self._path = path or os.path.join(os.environ.get("APPDATA", ""), "Laprdus", "settings.json")
		self._seen = None
		self._voice_tags = False

	def voice_tags(self):
		try:
			status = os.stat(self._path)
			seen = (status.st_mtime, status.st_size)
		except OSError:
			seen = None
		if seen != self._seen:
			self._seen = seen
			self._voice_tags = seen is not None and self._read()
		return self._voice_tags

	def _read(self):
		try:
			with open(self._path, "r", encoding="utf-8-sig", errors="replace") as f:
				text = f.read()
			settings = json.loads(_STRING_OR_TRAILING_COMMA.sub(lambda m: m.group(1) or "", text))
			return settings["speech"]["voice_tags"] is True
		except Exception:
			return False

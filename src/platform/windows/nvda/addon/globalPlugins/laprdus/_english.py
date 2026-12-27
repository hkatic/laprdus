# -*- coding: UTF-8 -*-
# Laprdus NVDA add-on: what an English date and telephone number keep.
#
# NVDA processes the symbols of a text before the synthesizer gets it. Its
# English table (source/locale/en/symbols.dic of NVDA, read 2026-12-08) has
# the slash and the plus at the level "some" and never preserves them: from
# that level up NVDA says them ("03 slash 04 slash 2027", "plus 44 20 ..."),
# as it does with every synthesizer, and at the level "none" it writes a
# space for each. Laprdus then got "03 04 2027" for 03/04/2027, three
# numbers and no date, and "44 20 7946 0958" for +44 20 7946 0958, a
# telephone number without its plus that the engine no longer knew for one.
#
# kept() therefore rewrites, at the level "none" only, before NVDA's symbol
# processing:
#
# 1. the slashes of a date with a year of four figures as hyphens
#    ("03-04-2027"), which NVDA's table preserves at every level. The engine
#    reads the hyphens as it reads the slashes, in the order of the English
#    being spoken (the month first in American English, the day first in
#    British and Australian; src/common/languages/en/reading/dates.rs), and
#    decides whether the figures are a date at all, so nothing here needs to
#    know the locale. A year of two figures is left to NVDA: the engine
#    takes one only between slashes.
# 2. the plus of a telephone number as the word ("plus 44 20 7946 0958"),
#    which is what NVDA itself writes from the level "some" up; the engine
#    reads the word before a telephone number as the sign
#    (src/common/languages/en/reading/phone.rs).
#
# The date rewriting of the other languages (_dates.py: "18. 11. 2026") is
# not applied to English text: English would read it as three numbers.
#
# No NVDA module is imported here. Python 3.7 (NVDA 2023.3).
import re

# NVDA's symbol level "some" (characterProcessing.SymbolLevel)
LEVEL_SOME = 100

# Not glued to a letter, a digit or a separator of another number before it,
# nor after it (the same edges as _dates.py)
_BEFORE = r"(?<![\w./,+‑-])"
_AFTER = r"(?![\w]|[/.:,‑-]\d)"

# 03/04/2027, 3/4/2027
_SLASHED = re.compile(_BEFORE + r"(\d{1,2})/(\d{1,2})/(\d{4})" + _AFTER)
# +44 20 7946 0958, +1 (212) 555-0123, +441632960123
_PLUS = re.compile(r"(?<![\w+])\+(?=(\d[\d ().‑-]*\d))")


def _slashed(match):
	first, second, year = match.group(1, 2, 3)
	# The years the engine takes for one
	if not 1000 <= int(year) <= 2999:
		return match.group(0)
	return "%s-%s-%s" % (first, second, year)


def _plus(match):
	# A telephone number has eight to fifteen figures after its plus
	figures = sum(1 for c in match.group(1) if c.isdigit())
	return "plus " if 8 <= figures <= 15 else match.group(0)


def kept(text, level=0):
	"""`text` with the dates and telephone numbers of English written so that
	NVDA's symbol processing at `level` leaves the engine what it needs."""
	if level >= LEVEL_SOME or not any(c.isdigit() for c in text):
		return text
	if "/" in text:
		text = _SLASHED.sub(_slashed, text)
	if "+" in text:
		text = _PLUS.sub(_plus, text)
	return text

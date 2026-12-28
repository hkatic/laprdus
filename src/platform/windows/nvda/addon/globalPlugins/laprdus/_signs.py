# -*- coding: UTF-8 -*-
# Laprdus NVDA add-on: the signs of a number that NVDA would take away.
#
# At the punctuation level "none" NVDA turns every sign that its table does not
# preserve into a space before the synthesizer gets the text, and the engine then
# reads other numbers than the page has (ISSUES.md I-196):
#
#   1., 2. i 3. razred   "1 , 2. i 3. razred"   jedan, drugi i treći
#   2023./2024.          "2023  2024."          no ordinal, no pause
#   7.listopada          "7 listopada"          sedam listopada
#   1/2 žličice          "1 2 žličice"          jedan dvije žličice
#   10.-15. svibnja      "10  minus 15. svibnja"
#   10%-20%              "10  minus 20"
#   70%-tni alkohol      "70 -tni alkohol"      sedamdeset tni
#   20 °C                "20  C"                the letter C
#   I., II. i III.       "I , II. i III."       (as 1., 2. i 3.; I-220)
#   XIX./XX. stoljeće    "XIX  XX. stoljeće"
#
# The word "minus" is NVDA's at every level: its pattern of a negative number
# takes a hyphen behind any sign for one.
#
# carried_signs() therefore writes such a sign as another character that no table
# of NVDA names, and the engine reads it as the sign again (restore_carried_signs()
# in src/common/text/numbers/mod.rs: change the two together). The user's
# punctuation level still decides which signs are named: from the level at which
# NVDA names a sign it is left to NVDA, and a sign alone (20 %, 5 + 3) always is.
# What is carried is what the number before it is read by.
#
# NVDA's Unicode normalization (NFKC; since 2025.1 on by default) runs after the
# symbols and makes ordinary signs of the first three below, which is what the
# engine would make of them. Where that is not enough the carrier must be one that
# normalization leaves alone (I-198): the ring above became a blank and a loose
# mark, so 20 °C was "20 C", and the period of 125.pdf, which the engine leaves
# out when it was carried, a period it reads.
#
# Beside them: a soft hyphen, which is there for the eye only, is taken out of its
# word, where NVDA would put a space (I-128).
#
# No NVDA module is imported here. Python 3.7 (NVDA 2019.3).
import re

# NVDA's symbol levels (characterProcessing.SymbolLevel)
LEVEL_SOME = 100
LEVEL_MOST = 200
LEVEL_ALL = 300

PERIOD = "\u2024"  # one dot leader
PERIOD_BEFORE_LETTER = "\u2e33"  # raised dot
SLASH = "\uff0f"  # full width slash
PERCENT = "\uff05"  # full width percent sign
COMMA = "\u066b"  # Arabic decimal separator
DEGREE = "\u2e30"  # ring point
HYPHEN = "\u2011"  # the hyphen that breaks no line

SOFT_HYPHEN = "\u00ad"
_SOFT_HYPHENS = re.compile("(?<=\\w)\u00ad+(?=\\w)")

_COMMA_BETWEEN_DIGITS = re.compile(r"(?<=[0-9]),(?=[0-9])")
# 20 °C, 17°–19°C, 5°-10°
_DEGREE = re.compile("(?<=[0-9])([ \u00a0]?)°(?=[ \u00a0]?[CF](?!\\w)|[-–][-−]?[0-9][0-9.,]*[ \u00a0]?°)")
# The second sign of 5°-10°, whose first one is carried by then
_SECOND_DEGREE = re.compile("(?<=[0-9])([ \u00a0]?\u2e30[-–][-−]?[0-9][0-9.,]*[ \u00a0]?)°")
# 10%-20%, 1,5 %–2 %: both signs, since a range is read with its unit
_PERCENT_RANGE = re.compile("(?<=[0-9])([ \u00a0]?)%([-–][0-9][0-9.,]*[ \u00a0]?)%")
# The same with blanks around the dash, behind the word that makes it a range: od 10 % - 20 %
# (ISSUES.md I-242)
_PERCENT_SPACED_RANGE = re.compile(
	"(?<!\\w)((?:[Oo]d|[Ii]zmeđu|[Mm]ed)[ \u00a0][0-9][0-9.,]*[ \u00a0]?)%([ \u00a0][-–][ \u00a0][0-9][0-9.,]*[ \u00a0]?)%"
)
# 70%-tni, 5 %-na: one word, and no sign to name (ISSUES.md I-252)
_PERCENT_ENDING = re.compile("(?<=[0-9])([ \u00a0]?)%(?=-t?n[a-z]{1,3}(?!\\w)|-t?en(?!\\w))")
# 1., 2. i 3.; u članku 5.; ako
_PERIOD_BEFORE_COMMA = re.compile(r"(?<=[0-9])\.(?=[,;:])")
# 10.-15. svibnja, 5.–7. 10., 8.- €
_PERIOD_BEFORE_DASH = re.compile(r"(?<=[0-9])\.(?=[-–])")
# 2023./2024.
_PERIOD_BEFORE_SLASH = re.compile(r"(?<=[0-9])\.(?=/[0-9])")
# 7.listopada, 5.a: whether it is an ordinal's or a file name's the engine knows
_PERIOD_BEFORE_LETTER = re.compile(r"(?<=[0-9])\.(?=[^\W\d_])")
# 24/7, 2023․/2024., 5⸳a/5⸳b
_SLASH = re.compile("(?:(?<=[0-9])|(?<=[0-9]\u2024)|(?<=[0-9]\u2e33[a-zčćđšž]))/(?=[0-9])")
# I., II. i III. razred; XIX./XX. stoljeće (ISSUES.md I-220)
_ROMAN_PERIOD = re.compile(r"(?<!\w)([IVX]{1,7})\.(?=[,;:])")
_ROMAN_SLASH = re.compile(r"(?<!\w)([IVX]{1,7})(\.?)/(?=[IVX]{1,7}(?!\w))")
_ROMAN_SIGN = re.compile(r"[IVX](?:\.[,;:]|\.?/[IVX])")
# The hyphen NVDA takes for a minus: 10․-15., 10％-20％, 20$-30$, 5⸰-10⸰
_HYPHEN = re.compile("(?<=[.%‰°€$£\u2024\uff05\u2e30])-(?=[0-9])")


def without_soft_hyphens(text, level):
	"""`text` without the soft hyphens inside its words, below the level at
	which NVDA names them."""
	return _SOFT_HYPHENS.sub("", text) if level < LEVEL_MOST and SOFT_HYPHEN in text else text


def carried_commas(text):
	"""`text` with every comma between two digits written as its carrier, for a
	language whose table makes a word of it (the Slovenian 2,5 is "2 celih,5")."""
	return _COMMA_BETWEEN_DIGITS.sub(COMMA, text)


def has_comma(text):
	return _COMMA_BETWEEN_DIGITS.search(text) is not None


def has_roman_sign(text):
	"""Whether a sign stands behind what can be a Roman numeral, in a text that
	may have no digit."""
	return _ROMAN_SIGN.search(text) is not None


def carried_signs(text, level):
	"""`text` with the signs its numbers are read by written as their carriers,
	where NVDA would drop them at `level` or make a minus of them. Applying it
	twice is applying it once."""
	text = _DEGREE.sub("\\1" + DEGREE, text)
	text = _SECOND_DEGREE.sub("\\1" + DEGREE, text)
	if level < LEVEL_ALL:
		text = _PERIOD_BEFORE_COMMA.sub(PERIOD, text)
		text = _ROMAN_PERIOD.sub("\\1" + PERIOD, text)
	if level < LEVEL_MOST:
		text = _PERCENT_RANGE.sub("\\1" + PERCENT + "\\2" + PERCENT, text)
		text = _PERCENT_SPACED_RANGE.sub("\\1" + PERCENT + "\\2" + PERCENT, text)
		text = _PERCENT_ENDING.sub("\\1" + PERCENT, text)
		text = _PERIOD_BEFORE_DASH.sub(PERIOD, text)
		text = _HYPHEN.sub(HYPHEN, text)
	if level < LEVEL_SOME:
		text = _PERIOD_BEFORE_SLASH.sub(PERIOD, text)
		text = _PERIOD_BEFORE_LETTER.sub(PERIOD_BEFORE_LETTER, text)
		text = _SLASH.sub(SLASH, text)
		text = _ROMAN_SLASH.sub(lambda m: m.group(1) + (PERIOD if m.group(2) else "") + SLASH, text)
	return text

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
#   u 18. st., kada      "u 18. st , kada"      osamnaest es te
#   „Bilo je 18.2.“      " Bilo je 18.2 "       osamnaest točka dva
#   „Uzmi 5.“ rekao je   " Uzmi 5  rekao je"    (pet; with the period alone peti rekao)
#   160×200, 125;300     "160 200", "125 300"   sto šezdeset tisuća dvjesto (I-281)
#   (+20 €)              "( 20 €)"              minus dvadeset eura
#   1½ šalice            "1 jedna polovina  šalice"   jedan jedna polovina (I-275)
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
# word, where NVDA would put a space (I-128). And two that are not carried, since the
# user's level says that they are not named: a sign between two numbers gets blanks
# of its own, and the bracket before a plus goes.
#
# And the end of a sentence (ISSUES.md I-325): NVDA leaves . and ! alone before a blank and
# before ” " ' and ), and drops them before every other mark and all but one of a row:
#
#   Hvala!👍              "Hvala  palac gore"     no exclamation, no pause
#   „Idemo.“ rekla je     " Idemo   rekla je"     one sentence
#   Super!!! Idemo.       "Super    Idemo."
#
# sentence_ends() writes the blank, and one mark for the row.
#
# No NVDA module is imported here. Python 3.7 (NVDA 2019.3).
import re

# NVDA's symbol levels (characterProcessing.SymbolLevel)
LEVEL_SOME = 100
LEVEL_MOST = 200
LEVEL_ALL = 300

PERIOD = "\u2024"  # one dot leader
PERIOD_BEFORE_LETTER = "\u2e33"  # raised dot; behind a number at the end of a quotation too
SLASH = "\uff0f"  # full width slash
PERCENT = "\uff05"  # full width percent sign
COMMA = "\u066b"  # Arabic decimal separator
DEGREE = "\u2e30"  # ring point
HYPHEN = "\u2011"  # the hyphen that breaks no line

PLUS_FRACTION = "\u2e31"  # word separator middle dot; between a number and its fraction

SOFT_HYPHEN = "\u00ad"
_SOFT_HYPHENS = re.compile("(?<=\\w)\u00ad+(?=\\w)")

_COMMA_BETWEEN_DIGITS = re.compile(r"(?<=[0-9]),(?=[0-9])")
# 1½, 1 ½: NVDA names the sign at every level, and the number before it was read by itself
_FRACTIONS = {"½": (1, 2), "¼": (1, 4), "¾": (3, 4), "⅓": (1, 3), "⅔": (2, 3)}
_FRACTION = re.compile("(?<=[0-9])[ \u00a0]?([½¼¾⅓⅔])(?![0-9])")

# 20 °C, 17°–19°C, 5°-10°
_DEGREE = re.compile("(?<=[0-9])([ \u00a0]?)°(?=[ \u00a0]?[CF](?!\\w)|[-–][-−]?[0-9][0-9.,]*[ \u00a0]?°)")
# The second sign of 5°-10°, whose first one is carried by then
_SECOND_DEGREE = re.compile("(?<=[0-9])([ \u00a0]?\u2e30[-–][-−]?[0-9][0-9.,]*[ \u00a0]?)°")
# 10%-20%, 1,5 %–2 %: both signs, since a range is read with its unit
_PERCENT_RANGE = re.compile("(?<=[0-9])([ \u00a0]?)%([-–][0-9][0-9.,]*[ \u00a0]?)%")
# The same with blanks around the dash, behind the word that makes it a range: od 10 % - 20 %,
# од 10 % - 20 % (ISSUES.md I-242)
_PERCENT_SPACED_RANGE = re.compile(
	"(?<!\\w)((?:od|između|med|од|између)[ \u00a0][0-9][0-9.,]*[ \u00a0]?)%"
	"([ \u00a0]+[-–][ \u00a0]+[0-9][0-9.,]*[ \u00a0]?)%", re.I
)
# od 20% - 49,99 €: behind the same words a share is no range with what has another unit, and
# without its sign it was one, od dvadeset do četrdeset devet eura (ISSUES.md I-262)
_PERCENT_BEFORE_OTHER = re.compile(
	"(?<!\\w)((?:od|između|med|од|између)[ \u00a0][0-9][0-9.,]*[ \u00a0]?)%"
	"(?=[ \u00a0]+[-–][ \u00a0]+(?:[€$£][ \u00a0]?)?[0-9])", re.I
)
# 70%-tni, 5 %-na, 70%-тни: one word, and no sign to name (ISSUES.md I-252)
_PERCENT_ENDING = re.compile("(?<=[0-9])([ \u00a0]?)%(?=-(?:t?n[a-z]{1,3}|t?en|т?н[а-џ]{1,3})(?!\\w))", re.I)
# What stands behind a period at the end of a clause or a quotation. NVDA leaves the period
# before a blank, ” " ' and ) alone, and names or drops it before these, “ and « among them,
# which close a quotation in all four languages
_ENDS = "[,;:!?\\]}“‘«»‹›]"
# 1., 2. i 3.; u članku 5.; ako
_PERIOD_BEFORE_COMMA = re.compile("(?<=[0-9])\\.(?=%s)" % _ENDS)
# „Imam ih 5.“ rekao je; „do 18.2.“; [5.]: behind the blank that NVDA makes of the mark the
# engine could not know that the sentence ends there, and read peti rekao. This carrier says so
_PERIOD_BEFORE_CLOSING = re.compile("((?<=[0-9])|(?<!\\w)[IVX]{1,7})\\.(?=[\\]}“‘«»‹›])")
# u 18. st., kada; u XIX. st.“: without its period the st is two letters
_PERIOD_OF_CENTURY = re.compile("((?:(?<=[0-9IVX]\\.)|(?<=[0-9IVX]\\.[ \u00a0])|(?<=[IVX][ \u00a0]))(?:st|stolj?|ст|стољ))\\.(?=%s)" % _ENDS)
# 10.-15. svibnja, 5.–7. 10., 8.- €
_PERIOD_BEFORE_DASH = re.compile(r"(?<=[0-9])\.(?=[-–])")
# 2023./2024.
_PERIOD_BEFORE_SLASH = re.compile(r"(?<=[0-9])\.(?=/[0-9])")
# 7.listopada, 5.a: whether it is an ordinal's or a file name's the engine knows
_PERIOD_BEFORE_LETTER = re.compile(r"(?<=[0-9])\.(?=[^\W\d_])")
# 24/7, 2023․/2024., 5⸳a/5⸳b
_SLASH = re.compile("(?:(?<=[0-9])|(?<=[0-9]\u2024)|(?<=[0-9]\u2e33[^\\W\\d_]))/(?=[0-9])")
# I., II. i III. razred; XIX./XX. stoljeće (ISSUES.md I-220); XVI.-XVII. stoljeće
_ROMAN_PERIOD = re.compile("(?<!\\w)([IVX]{1,7})\\.(?=%s)" % _ENDS)
_ROMAN_PERIOD_BEFORE_DASH = re.compile(r"(?<!\w)([IVX]{1,7})\.(?=[-–])")
_ROMAN_SLASH = re.compile(r"(?<!\w)([IVX]{1,7})(\.?)/(?=[IVX]{1,7}(?!\w))")
_ROMAN_SIGN = re.compile("[IVX](?:\\.(?:%s|[-–]|[ \u00a0]?(?:st|ст))|[ \u00a0](?:st|ст)|\\.?/[IVX])" % _ENDS)
# The hyphen NVDA takes for a minus: 10․-15., 10％-20％, 20$-30$, 5⸰-10⸰
_HYPHEN = re.compile("(?<=[.%‰°€$£\u2024\uff05\u2e30])-(?=[0-9])")

# The signs that NVDA names from the level "some" and from "most" on. Below it makes one
# blank of them. Not the underline: 1_000_000 is one number
_NAMED_FROM_SOME = "×*+=&#@<>±÷\u2212•→←↑↓◦▪■□⋅"
_NAMED_FROM_MOST = "·|\\\\;~^\\[\\]{}●○"


def _groups(signs):
	"""160×200×20, 125;300;450: numbers with a sign between them, of which the first two would
	be one with a blank in its place: up to three digits, or the last three of a number with
	its thousands set off (10 000×200), and three more. And the equals sign of 2×50=100
	(ISSUES.md I-281)."""
	numbers = (
		"(?<![0-9])(?<![0-9][{0}])(?:[1-9][0-9]{{0,2}}|(?<=[0-9][ \u00a0])[0-9]{{3}})"
		"[{0}][0-9]{{3}}(?![0-9])(?:[{0}][0-9]+)*"
	).format(signs)
	return re.compile(numbers + ("|(?<=[0-9])=(?=[0-9]{3}(?![0-9]))" if "=" in signs else ""))


def _bracket(signs):
	"""The bracket of (+20 €), (~20 €) and („20 €“): with a blank for the sign it is the one
	accounts write a negative amount in. The minus sign itself may go: (−20 €) is one."""
	sign = "[\"'„“”‚‘’%s][ \u00a0]?" % signs.replace("\u2212", "")
	amount = "{0}[ \u00a0]?[0-9]|[0-9][0-9.,’' \u00a0]*{0}".format("(?:[€$]|EUR|USD)")
	return re.compile("(?<!\\()\\(+(?=[ \u00a0]?(?:%s){1,3}(?:%s))" % (sign, amount))


_GROUPS = (_groups(_NAMED_FROM_SOME + _NAMED_FROM_MOST), _groups(_NAMED_FROM_MOST))
_BRACKET = (_bracket(_NAMED_FROM_SOME + _NAMED_FROM_MOST), _bracket(_NAMED_FROM_MOST))
_NOT_A_DIGIT = re.compile("([^0-9])")


# An emoji, with the arrows, stars and hearts among the older signs
_EMOJI = "\u203c\u2049\u2190-\u21ff\u2300-\u23ff\u25a0-\u27bf\u2b00-\u2bff\U0001f000-\U0001faff"
_CLOSING = "\\]}“‘«»‹›"
_ROW = re.compile("(?<=\\w)!!+(?=[\\s\"'”’)%s%s]|$)" % (_CLOSING, _EMOJI))
_EXCLAMATION = re.compile("(?<=\\w)!(?=[%s%s])" % (_CLOSING, _EMOJI))
# (behind a digit it may be an ordinal's: carried_signs())
_FULL_STOP = re.compile("(?<=[^\\W\\d_])\\.(?=[%s%s])" % (_CLOSING, _EMOJI))


def sentence_ends(text, level):
	"""`text` with a blank behind the mark that ends a sentence, where NVDA would drop the
	mark at `level`: Hvala!👍, „Idemo.“ rekla je. Applying it twice is applying it once."""
	if level < LEVEL_ALL and "!" in text:
		text = _ROW.sub("!", text)
		text = _EXCLAMATION.sub("! ", text)
	if level < LEVEL_SOME and "." in text:
		text = _FULL_STOP.sub(". ", text)
	return text


def has_sentence_end(text):
	return ("!" in text or "." in text) and any(
		pattern.search(text) for pattern in (_EXCLAMATION, _FULL_STOP, _ROW)
	)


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
	text = _FRACTION.sub(lambda m: "{0}{2}{1}{3}".format(PLUS_FRACTION, SLASH, *_FRACTIONS[m.group(1)]), text)
	text = _DEGREE.sub("\\1" + DEGREE, text)
	text = _SECOND_DEGREE.sub("\\1" + DEGREE, text)
	if level < LEVEL_ALL:
		text = _PERIOD_OF_CENTURY.sub("\\1" + PERIOD, text)
		text = _PERIOD_BEFORE_CLOSING.sub("\\1" + PERIOD_BEFORE_LETTER, text)
		text = _PERIOD_BEFORE_COMMA.sub(PERIOD, text)
		text = _ROMAN_PERIOD.sub("\\1" + PERIOD, text)
	if level < LEVEL_MOST:
		some = int(level >= LEVEL_SOME)
		text = _GROUPS[some].sub(lambda m: _NOT_A_DIGIT.sub(" \\1 ", m.group(0)), text)
		text = _BRACKET[some].sub("", text)
		text = _PERCENT_RANGE.sub("\\1" + PERCENT + "\\2" + PERCENT, text)
		text = _PERCENT_SPACED_RANGE.sub("\\1" + PERCENT + "\\2" + PERCENT, text)
		text = _PERCENT_BEFORE_OTHER.sub("\\1" + PERCENT, text)
		text = _PERCENT_ENDING.sub("\\1" + PERCENT, text)
		text = _PERIOD_BEFORE_DASH.sub(PERIOD, text)
		text = _ROMAN_PERIOD_BEFORE_DASH.sub("\\1" + PERIOD, text)
		text = _HYPHEN.sub(HYPHEN, text)
	if level < LEVEL_SOME:
		text = _PERIOD_BEFORE_SLASH.sub(PERIOD, text)
		text = _PERIOD_BEFORE_LETTER.sub(PERIOD_BEFORE_LETTER, text)
		text = _SLASH.sub(SLASH, text)
		text = _ROMAN_SLASH.sub(lambda m: m.group(1) + (PERIOD if m.group(2) else "") + SLASH, text)
	return text

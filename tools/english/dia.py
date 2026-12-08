"""The diaphonemic notation of the English lexicon, and the readers of its sources.

One pronunciation serves General American, Standard Southern British and General
Australian: vowels are written as Wells's lexical sets (J. C. Wells, Accents of
English, 1982, vol. 1, ch. 2) and r is written wherever a rhotic accent has it. The
engine's `languages/en/mapping.rs` turns a form into the phones of an accent; this
file is the Python side of the same notation (`languages/en/dia.rs`): change the
two together.

    I KIT      E DRESS    a TRAP     Q LOT      V STRUT    U FOOT     @ commA
    i FLEECE   u GOOSE    A PALM     O THOUGHT  3 NURSE    y happY
    e FACE     o GOAT     Y PRICE    W MOUTH    X CHOICE
    B BATH     C CLOTH    7 NEAR     8 SQUARE   9 CURE
    p b t d k g   c (tS)  J (dZ)   f v T (th) D (dh) s z S (sh) Z (zh) h
    m n N (ng) l r j (yod) w
    '  primary stress, before its vowel       %  secondary stress

START is `Ar`, NORTH and FORCE are `Or`, lettER is `@r`, NURSE is `3r`; NEAR,
SQUARE and CURE are followed by `r` where the spelling has one (near `n'7r`,
idea `Yd'7`).
"""

VOWELS = "IEaQVU@iuAO3yeoYWXBC789"
CONSONANTS = "pbtdkgcJfvTDszSZhmnNlrjw"
PRIMARY, SECONDARY = "'", "%"

# ---------------------------------------------------------------- CMUdict (ARPABET)

ARPA_CONSONANTS = {
    "B": "b", "CH": "c", "D": "d", "DH": "D", "F": "f", "G": "g", "HH": "h", "JH": "J", "K": "k",
    "L": "l", "M": "m", "N": "n", "NG": "N", "P": "p", "R": "r", "S": "s", "SH": "S", "T": "t",
    "TH": "T", "V": "v", "W": "w", "Y": "j", "Z": "z", "ZH": "Z",
}
ARPA_VOWELS = {"AA", "AE", "AH", "AO", "AW", "AY", "EH", "ER", "EY", "IH", "IY", "OW", "OY", "UH", "UW"}


def parse_arpabet(text):
    """`K AE1 T` as [(symbol, stress)], stress None for a consonant."""
    phones = []
    for token in text.split():
        if token[-1].isdigit():
            phones.append((token[:-1], int(token[-1])))
        else:
            phones.append((token, None))
    return phones


# ARPAbet in the IPA: a change of notation (AH without stress is the weak vowel, ER the r-coloured one)
ARPABET_IPA = {
    "AA": "ɑ", "AE": "æ", "AO": "ɔ", "AW": "aʊ", "AY": "aɪ", "EH": "ɛ", "EY": "eɪ", "IH": "ɪ", "IY": "i", "OW": "oʊ",
    "OY": "ɔɪ", "UH": "ʊ", "UW": "u", "B": "b", "CH": "tʃ", "D": "d", "DH": "ð", "F": "f", "G": "ɡ", "HH": "h",
    "JH": "dʒ", "K": "k", "L": "l", "M": "m", "N": "n", "NG": "ŋ", "P": "p", "R": "ɹ", "S": "s", "SH": "ʃ", "T": "t",
    "TH": "θ", "V": "v", "W": "w", "Y": "j", "Z": "z", "ZH": "ʒ",
}  # fmt: skip


def arpabet_ipa(phones):
    """A pronunciation of CMUdict ([(symbol, stress)]) in the IPA, `ˈ` and `ˌ` before the stressed vowel."""
    out = []
    for symbol, stress in phones:
        if symbol == "AH":
            sound = "ʌ" if stress else "ə"
        elif symbol == "ER":
            sound = "ɝ" if stress else "ɚ"
        else:
            sound = ARPABET_IPA[symbol]
        out.append(("ˈ" if stress == 1 else "ˌ" if stress == 2 else "") + sound)
    return "".join(out)


def unstressed_happy(word, phones):
    """A pronunciation without CMUdict's secondary stress on the vowel of happY at the end of a word
    spelled -y or -ie after the main stress (company, probably, ability, thirty: K AH1 M P AH0 N IY2).

    The dictionary writes IY2 there in 552 words and IY0 in thousands like them. Of the 552, Wiktionary
    has a British or American row for 74 spelled -y or -ie (read 2026-12-09): 68 put no stress on the
    last syllable, 4 put a secondary stress on an earlier one (actuary) and one, latchkey, on the last,
    a word of its own; words in -ee (oversee, manatee) are left as they are, and so is -key."""
    if (
        phones
        and phones[-1] == ("IY", 2)
        and (word.endswith("y") or word.endswith("ie"))
        and not word.endswith("key")
        and any(stress == 1 for _, stress in phones[:-1])
    ):
        return phones[:-1] + [("IY", 0)]
    return phones


def read_cmudict(path):
    """word -> list of pronunciations, in the file's order; and word -> its comment. The vowel of happY
    at the end of a word loses CMUdict's secondary stress (`unstressed_happy`)."""
    entries, comments = {}, {}
    with open(path, encoding="utf-8") as f:
        for line in f:
            line = line.rstrip("\n")
            if not line or line.startswith(";;;"):
                continue
            comment = ""
            if " #" in line:
                line, comment = line.split(" #", 1)
            word, _, pron = line.strip().partition(" ")
            if "(" in word:
                word = word[: word.index("(")]
            entries.setdefault(word, []).append(unstressed_happy(word, parse_arpabet(pron)))
            if comment:
                comments[word] = comment.strip()
    return entries, comments


# ---------------------------------------------------------------- Britfone (IPA, SSB)

GB_CONSONANTS = {
    "b": "b", "d": "d", "dʒ": "J", "f": "f", "g": "g", "h": "h", "j": "j", "k": "k", "l": "l",
    "m": "m", "n": "n", "p": "p", "s": "s", "t": "t", "tʃ": "c", "v": "v", "w": "w", "z": "z",
    "ð": "D", "ŋ": "N", "ɹ": "r", "ʃ": "S", "ʒ": "Z", "θ": "T",
}
GB_VOWELS = {
    "aɪ", "aʊ", "eɪ", "i", "iː", "uː", "æ", "ɐ", "ɑː", "ɒ", "ɔɪ", "ɔː", "ə", "əʊ", "ɛ", "ɛə", "ɜː",
    "ɪ", "ɪə", "ʊ", "ʊə",
}
# A British form without an American one beside it: the set each vowel is most often.
GB_DIRECT = {
    "aɪ": "Y", "aʊ": "W", "eɪ": "e", "i": "y", "iː": "i", "uː": "u", "æ": "a", "ɐ": "V", "ɑː": "A",
    "ɒ": "Q", "ɔɪ": "X", "ɔː": "O", "ə": "@", "əʊ": "o", "ɛ": "E", "ɛə": "8", "ɜː": "3", "ɪ": "I",
    "ɪə": "7", "ʊ": "U", "ʊə": "9",
}


def parse_britfone(text):
    """`b ˈɑː θ` as [(symbol, stress)], stress None for a consonant."""
    phones = []
    for token in text.split():
        stress = 0
        if token[0] == "ˈ":
            stress, token = 1, token[1:]
        elif token[0] == "ˌ":
            stress, token = 2, token[1:]
        if token in GB_VOWELS:
            phones.append((token, stress))
        elif token in GB_CONSONANTS:
            phones.append((token, None))
        else:
            raise ValueError(f"unknown Britfone symbol {token!r} in {text!r}")
    return phones


def read_britfone(path):
    """word (lower case) -> list of pronunciations."""
    entries = {}
    with open(path, encoding="utf-8") as f:
        for line in f:
            line = line.strip()
            if not line:
                continue
            word, _, pron = line.partition(",")
            word = word.strip()
            if "(" in word:
                word = word[: word.index("(")]
            if "_" in word:
                continue  # two words: the engine reads them one by one
            entries.setdefault(word.lower(), []).append(parse_britfone(pron))
    return entries


# ---------------------------------------------------------------- forms


def dia_string(segments):
    """[(dia symbol, stress)] as text."""
    out = []
    for symbol, stress in segments:
        if stress == 1:
            out.append(PRIMARY)
        elif stress == 2:
            out.append(SECONDARY)
        out.append(symbol)
    return "".join(out)


def parse_dia(text):
    """The text of a form as [(dia symbol, stress)]."""
    segments, stress = [], 0
    for c in text:
        if c == PRIMARY:
            stress = 1
        elif c == SECONDARY:
            stress = 2
        elif c in VOWELS:
            segments.append((c, stress))
            stress = 0
        elif c in CONSONANTS:
            segments.append((c, None))
        else:
            raise ValueError(f"not a diaphoneme: {c!r} in {text!r}")
    return segments

"""An American and a British pronunciation of one word, laid side by side, and
what each tells about the other.

A vowel's lexical set is told by the pair: American AE with British ɑː is BATH,
with æ it is TRAP; AA with ɒ is LOT, with ɑː PALM; AO with ɒ is CLOTH, with ɔː
THOUGHT. The r comes from the American form, the yod of tune and new from the
British one. Where the two are not one word said in two accents (tomato,
schedule, ballet, military) the pair tells nothing at that sound, and the word
gets a form for each accent.

The correspondences are those of J. C. Wells, Accents of English (1982), vol. 1,
ch. 2 (the standard lexical sets) and vol. 3, ch. 6 (General American).
`lexicon.py` counts every pair of the two dictionaries that is not in the
tables, so the tables are checked against the dictionaries, not only asserted.
"""

from dia import ARPA_CONSONANTS, GB_CONSONANTS

# American vowel -> British vowel -> lexical set.
PLAIN = {
    "AA": {"ɒ": "Q", "ɑː": "A"},
    "AE": {"æ": "a", "ɑː": "B"},
    "AH": {"ɐ": "V"},
    "AO": {"ɔː": "O", "ɒ": "C"},
    "AW": {"aʊ": "W"},
    "AY": {"aɪ": "Y"},
    "EH": {"ɛ": "E"},
    "EY": {"eɪ": "e"},
    "IH": {"ɪ": "I"},
    "IY": {"iː": "i", "i": "y"},
    "OW": {"əʊ": "o"},
    "OY": {"ɔɪ": "X"},
    "UH": {"ʊ": "U"},
    "UW": {"uː": "u"},
    "ER": {"ɜː": "3"},
}
# ... of unstressed vowels, where the dictionaries differ only in how they
# write a weak vowel.
WEAK = {
    "AH": {"ə": "@", "ɪ": "I", "ɐ": "V"},
    "IH": {"ɪ": "I", "ə": "@", "i": "y"},
    "IY": {"i": "y", "iː": "y", "ɪ": "I"},
    "OW": {"əʊ": "o"},
    "UW": {"uː": "u", "ʊ": "u"},
    "UH": {"ʊ": "U"},
    "ER": {"ə": "@", "ɜː": "3"},
    "EH": {"ɛ": "E"},
    "AE": {"æ": "a"},
    "AA": {"ɒ": "Q", "ɑː": "A"},
    "AO": {"ɔː": "O", "ɒ": "C"},
}
# ... before an r of the American form.
BEFORE_R = {
    "AA": {"ɑː": "A", "ɒ": "Q"},
    "AO": {"ɔː": "O", "ɒ": "C", "ʊə": "9"},
    "EH": {"ɛə": "8", "ɛ": "E", "æ": "a"},
    "IH": {"ɪə": "7", "ɪ": "I"},
    "IY": {"ɪə": "7"},
    "UH": {"ʊə": "9", "ɔː": "9"},
    "ER": {"ɜː": "3", "ɐ": "V", "ʊə": "9"},
    "UW": {"ʊə": "9"},
}

YOD_AFTER = {"T", "D", "N", "S", "Z", "L", "TH"}


def expand(us):
    """The American phones with the r of ER as a phone of its own (`R*`)."""
    out = []
    for symbol, stress in us:
        out.append((symbol, stress))
        if symbol == "ER":
            out.append(("R*", None))
    return out


def canonical(us, i, gb_symbol):
    """The lexical set of the vowel at `i` of the expanded American form
    beside a British vowel; None where the two are not one vowel in two
    accents."""
    symbol, stress = us[i]
    before_r = i + 1 < len(us) and us[i + 1][0] in ("R", "R*")
    tables = []
    if symbol == "ER":
        tables = [WEAK] if not stress else [BEFORE_R]
    else:
        if before_r:
            tables.append(BEFORE_R)
        if not stress:
            tables.append(WEAK)
        tables.append(PLAIN)
    for table in tables:
        found = table.get(symbol, {}).get(gb_symbol)
        if found:
            return found
    return None


def _cost(us, i, gb, j):
    if i is None:
        symbol, _ = gb[j]
        if symbol == "ɹ":
            return 0.6
        if symbol == "j":
            return 0.3
        return 1.5
    symbol, stress = us[i]
    if j is None:
        if symbol == "R*":
            return 0.0
        if symbol == "R":
            before_vowel = i + 1 < len(us) and us[i + 1][1] is not None
            return 0.9 if before_vowel else 0.1
        if symbol == "AH" and not stress:
            return 0.8
        return 1.5
    other, other_stress = gb[j]
    if symbol in ("R", "R*"):
        return 0.0 if other == "ɹ" else 3.0
    if stress is None:
        if other_stress is not None:
            return 3.0
        return 0.0 if ARPA_CONSONANTS[symbol] == GB_CONSONANTS[other] else 2.0
    if other_stress is None:
        return 3.0
    penalty = 0.0 if (stress == 1) == (other_stress == 1) else 0.4
    return penalty if canonical(us, i, other) else 1.0 + penalty


def align(us, gb):
    """The cheapest side-by-side of an expanded American and a British
    pronunciation: (cost, pairs of indices, None for a gap)."""
    n, m = len(us), len(gb)
    best = [[0.0] * (m + 1) for _ in range(n + 1)]
    back = [[None] * (m + 1) for _ in range(n + 1)]
    for i in range(1, n + 1):
        best[i][0] = best[i - 1][0] + _cost(us, i - 1, gb, None)
        back[i][0] = (i - 1, 0)
    for j in range(1, m + 1):
        best[0][j] = best[0][j - 1] + _cost(us, None, gb, j - 1)
        back[0][j] = (0, j - 1)
    for i in range(1, n + 1):
        for j in range(1, m + 1):
            options = (
                (best[i - 1][j - 1] + _cost(us, i - 1, gb, j - 1), (i - 1, j - 1)),
                (best[i - 1][j] + _cost(us, i - 1, gb, None), (i - 1, j)),
                (best[i][j - 1] + _cost(us, None, gb, j - 1), (i, j - 1)),
            )
            best[i][j], back[i][j] = min(options, key=lambda option: option[0])
    pairs, i, j = [], n, m
    while (i, j) != (0, 0):
        pi, pj = back[i][j]
        pairs.append((i - 1 if pi < i else None, j - 1 if pj < j else None))
        i, j = pi, pj
    pairs.reverse()
    return best[n][m], pairs


class Pair:
    """What an American and a British pronunciation tell about one another.

    Indices of the American side are those of the pronunciation as CMUdict
    has it (ER one phone).
    """

    def __init__(self, us_raw, gb):
        us = expand(us_raw)
        # index of the expanded form -> index of the raw one
        raw, k = [], -1
        for symbol, _ in us:
            if symbol != "R*":
                k += 1
            raw.append(k)
        self.cost, pairs = align(us, gb)
        self.us_sets = {}  # American vowel -> its set
        self.us_yod = set()  # American phone a yod stands before
        self.us_merged = set()  # American schwa that is one vowel with the vowel before it
        self.gb_sets = {}  # British vowel -> its set
        self.gb_r = set()  # British phone an r stands after
        self.gb_split = set()  # British unstressed ɪə that is two weak vowels
        self.odd = []  # what is not one sound in two accents
        for k, (i, j) in enumerate(pairs):
            if i is not None and j is not None:
                symbol, stress = us[i]
                other, other_stress = gb[j]
                if stress is None:
                    if symbol in ("R", "R*"):
                        if other != "ɹ":
                            self.odd.append(f"{symbol}:{other}")
                    elif other_stress is not None or ARPA_CONSONANTS[symbol] != GB_CONSONANTS[other]:
                        self.odd.append(f"{symbol}:{other}")
                    continue
                if other_stress is None:
                    self.odd.append(f"{symbol}:{other}")
                    continue
                dia = canonical(us, i, other)
                if dia:
                    self.us_sets[raw[i]] = dia
                    self.gb_sets[j] = dia
                    if (stress == 1) != (other_stress == 1):
                        self.odd.append("stress")
                else:
                    self.odd.append(f"{symbol}:{other}")
            elif i is not None:
                symbol, stress = us[i]
                if symbol in ("R", "R*"):
                    # The r a non-rhotic form does not show, after its vowel
                    before = next((p[1] for p in reversed(pairs[:k]) if p[1] is not None), None)
                    if before is not None:
                        self.gb_r.add(before)
                    continue
                # idea, theatre: American i-ə is British ɪə
                previous = pairs[k - 1] if k else (None, None)
                if (
                    symbol == "AH"
                    and not stress
                    and previous[0] is not None
                    and previous[1] is not None
                    and us[previous[0]][0] in ("IY", "IH")
                    and gb[previous[1]][0] == "ɪə"
                ):
                    if gb[previous[1]][1]:
                        # Under the stress the two are one vowel, NEAR
                        self.us_sets[raw[previous[0]]] = "7"
                        self.gb_sets[previous[1]] = "7"
                        self.us_merged.add(raw[i])
                    else:
                        # Without it the British ɪə is the two weak vowels the American form
                        # writes (media, serious, India): "i ... before vowels", Roach 2004 p. 242
                        self.us_sets[raw[previous[0]]] = "y"
                        self.us_sets[raw[i]] = "@"
                        self.gb_split.add(previous[1])
                    self.odd = [note for note in self.odd if note not in ("IY:ɪə", "IH:ɪə")]
                    continue
                self.odd.append(f"{symbol}:-")
            else:
                other, _ = gb[j]
                if other == "j":
                    # The yod American English lost after t, d, n, s, z, l, th
                    before = next((p[0] for p in reversed(pairs[:k]) if p[0] is not None), None)
                    after = next((p[0] for p in pairs[k + 1 :] if p[0] is not None), None)
                    if before is not None and after is not None and us[before][0] in YOD_AFTER:
                        self.us_yod.add(raw[after])
                        continue
                self.odd.append(f"-:{other}")

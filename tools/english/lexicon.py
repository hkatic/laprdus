#!/usr/bin/env python3
"""Builds the English pronunciation table of the engine,
`src/common/languages/en/tables/lexicon.txt`, from open dictionaries.

    python3 tools/english/lexicon.py SOURCES [--report DIR] [--check]

SOURCES is a folder with the files named in `SOURCE_FILES` (docs/english.md says
where each comes from, its version, hash and licence):

- CMUdict (General American; BSD 2-clause): the American form of a word.
- Britfone 3.0.1 (Standard Southern British; MIT): the British form.
- VarCon of SCOWL (spelling variants; a permissive licence of its own): the
  British and Australian spelling of an American word.
- Wiktionary through Wiktextract (CC BY-SA 4.0), read by `wiktionary.py` into
  `wiktionary.tsv`: a second source for each accent and the only one with
  General Australian labels. It decides nothing by itself: it confirms a form
  or sends the word to the review queue.

One diaphonemic form serves the three accents (`dia.py`); a word whose American
and British forms are not one word in two accents has a form for each. Every
entry carries the standing of its form in each accent:

    V  two sources of that accent agree (the dictionary and Wiktionary)
    C  one source of that accent, and the other accent's dictionary agrees
       through the lexical sets
    S  one source of that accent
    D  derived from another accent's form: no source of this accent

The forms the engine's own rules give for a word that is in no source are a
fifth standing, known only at run time.
"""

import argparse
import hashlib
import json
import re
import sys
from collections import Counter, defaultdict
from pathlib import Path

sys.dont_write_bytecode = True

import wiktionary  # noqa: E402
from correspond import Pair  # noqa: E402
from dia import (  # noqa: E402
    ARPA_CONSONANTS,
    GB_CONSONANTS,
    GB_DIRECT,
    arpabet_ipa,
    dia_string,
    parse_dia,
    read_britfone,
    read_cmudict,
)
from guess import Spelling, guess_set, guess_yod  # noqa: E402
from letters import Aligner, letter_of_each_sound  # noqa: E402

ROOT = Path(__file__).resolve().parents[2]
TABLE = ROOT / "src/common/languages/en/tables/lexicon.txt"
HERE = Path(__file__).resolve().parent
FUNCTION_WORDS = HERE.parents[1] / "src/common/languages/en/function.rs"

SOURCE_FILES = {
    "cmudict": "cmudict/cmudict.dict",
    "britfone": "britfone/britfone.main.3.0.1.csv",
    "varcon": "varcon/varcon.txt",
    "wiktionary": "wiktextract/wiktionary.tsv",
}
# The hashes of the files the checked-in table was built from.
SOURCE_HASHES = {
    "cmudict": "81917843c7f44ce2b094ac63873c2c7a4cf802040792c455ba3ca406891c3d22",
    "britfone": "59f197e98520856d1cc88e380beb54e4314d8712efc4d588b6778819c502d920",
    # `wiktionary.py extract` of the Wiktextract dump of kaikki.org of 30 October 2026
    # (kaikki-English.jsonl.gz, sha256 4d03b6cba283744756c57ff661c2c6cbfe34fcf8ff513a966576cf7d97e91a99)
    "wiktionary": "79a4d01b97c3e21f0bc4152d6c8f224d1b882c5c1cc4dde800de0bd93a56e12d",
}

WORD = re.compile(r"[a-z']+\Z")
FIRST_STRESS = r"^[pbtdkgcJfvTDszSZhmnNlrjw]*'"
LATER_STRESS = r"^[^']*[IEaQVU@iuAO3yeoYWXBC789][^']*'"
BLOCK = 16
INFLECTIONS = ("", "s", "es", "ed", "d", "ing", "er", "ers", "est", "ly", "'s", "y", "ier", "iest", "ness", "less")


def american(word, us, pair, spelling, known_r_final, bath):
    """The form of an American pronunciation; the sets a British form told,
    the rest guessed from the spelling. Returns the form and how many of its
    sets were guessed."""
    out, guessed = [], 0
    for i, (symbol, stress) in enumerate(us):
        if pair and i in pair.us_merged:
            continue
        if stress is None:
            out.append((ARPA_CONSONANTS[symbol], None))
            continue
        dia = pair.us_sets.get(i) if pair else None
        if dia and dia in WEAK_VOWELS and not stress:
            # A weak vowel is each dictionary's own: possible has the vowel of
            # comma in CMUdict and of kit in Britfone, anything that of happy
            # and of kit
            dia = AMERICAN_WEAK.get(symbol, dia)
        yod = bool(pair) and i in pair.us_yod
        if dia is None:
            dia = guess_set(us, i, spelling, known_r_final)
            if dia == "a" and symbol == "AE" and bath(word, spelling.letter_at[i] if spelling.letter_at else -1):
                dia = "B"
            guessed += dia in "QACOB78aEIV3" and symbol in ("AA", "AE", "AO", "EH", "IH", "IY", "ER")
        if not pair:
            yod = guess_yod(us, i, spelling)
        if yod:
            out.append(("j", None))
        out.append((dia, stress))
        if symbol == "ER":
            out.append(("r", None))
    return out, guessed


def british(word, gb, pair):
    """The form of a British pronunciation; the sets and the r an American
    form told, the rest the set each British vowel most often is."""
    out = []
    r_at_end = not pair and word.endswith(("r", "re")) and gb and gb[-1][0] in ("ɑː", "ɔː", "ɜː", "ɪə", "ɛə", "ʊə", "ə")
    for j, (symbol, stress) in enumerate(gb):
        r_after = (pair and j in pair.gb_r) or (r_at_end and j == len(gb) - 1) or (j + 1 < len(gb) and gb[j + 1][0] == "ɹ")
        if stress is None:
            # Britfone writes a syllabic n, l or m as the consonant alone (didn't d ɪ d n t,
            # national n æ ʃ n ə l): between two consonants, or after one at the end, it has
            # the weak vowel every other form of the lexicon writes before it
            before = gb[j - 1][1] is None if j else False
            after = j + 1 == len(gb) or gb[j + 1][1] is None
            if symbol in ("n", "l", "m") and before and after and gb[j - 1][0] not in ("ɹ", "l", "n", "m", "ŋ"):
                out.append(("@", 0))
            out.append((GB_CONSONANTS[symbol], None))
        elif symbol in ("ɪə", "ʊə") and not stress and not r_after:
            # Without stress and with no r after them, ɪə and ʊə are two weak vowels and not
            # the diphthongs of near and cure: media, serious, actual, usually ("i" and "u ...
            # before vowels", Roach 2004 p. 242; Wiktionary writes /ˈmiː.di.ə/, /ˈæk.tʃu.əl/)
            out.append(("y" if symbol == "ɪə" else "u", 0))
            out.append(("@", 0))
        else:
            dia = pair.gb_sets.get(j) if pair else None
            if dia and dia in WEAK_VOWELS and not stress and GB_DIRECT[symbol] in WEAK_VOWELS:
                dia = GB_DIRECT[symbol]
            if dia == "9" and symbol == "ɔː":
                # sure, poor, moor: the dictionary's own vowel, that of north, where tour and
                # cure keep the diphthong
                dia = "O"
            out.append((dia or GB_DIRECT[symbol], stress))
        if pair and j in pair.gb_r:
            out.append(("r", None))
    if r_at_end:
        out.append(("r", None))
    return out


# The vowels of weak syllables, and which of them an American weak vowel is
WEAK_VOWELS = "I@y"
AMERICAN_WEAK = {"AH": "@", "IH": "I", "IY": "y"}


def same(a, b, weak=False):
    """Whether two forms are one, secondary stress aside (the dictionaries
    mark it by different rules); with `weak`, also where they differ only in
    which weak vowel an unstressed syllable has."""

    def plain(form):
        return [(dia, 1 if stress == 1 else (None if stress is None else 0)) for dia, stress in form]

    a, b = plain(a), plain(b)
    if not weak:
        return a == b

    def one(x, y):
        if x == y:
            return True
        if x[1] == y[1] == 0 and x[0] in WEAK_VOWELS and y[0] in WEAK_VOWELS:
            return True
        # sure, poor: CURE in the American dictionary, the vowel of north in the British one
        return x[1] == y[1] and {x[0], y[0]} == {"9", "O"}

    return len(a) == len(b) and all(one(x, y) for x, y in zip(a, b))


# What British English does with an American form, for words only CMUdict
# has: the reduced -ary, -ery, -ory and -mony (military, territory, ceremony),
# -ile with PRICE (missile, fertile) and -ization with PRICE.
BRITISH_ENDINGS = [
    (re.compile(r"(?:ary|ery|ory|aries|eries|ories)\Z"), re.compile(r"%[8EaO]r(y|yz)\Z"), r"@r\1"),
    (re.compile(r"(?:mony|monies)\Z"), re.compile(r"m%on(y|yz)\Z"), r"m@n\1"),
    (re.compile(r"(?:ile|iles)\Z"), re.compile(r"(?<=[tsdgbrpv])@l(z?)\Z"), r"Yl\1"),
    (re.compile(r"i[sz]ations?\Z"), re.compile(r"[@I]z'eS@n(z?)\Z"), r"Yz'eS@n\1"),
]


def british_of_american(word, form):
    """The British form of a word only the American dictionary has, where an
    ending is said differently; None where it is the same form."""
    text = dia_string(form)
    for spelled, said, replacement in BRITISH_ENDINGS:
        if spelled.search(word) and said.search(text):
            changed = said.sub(replacement, text)
            if "'" in changed:
                return parse_dia(changed)
    return None


def read_varcon(path):
    """British or Australian spelling -> the American spelling of the word."""
    variants = {}
    with open(path, encoding="iso-8859-1") as f:  # VarCon is Latin-1
        for line in f:
            line = line.split("#")[0].split("|")[0].strip()
            if not line or ":" not in line:
                continue
            american_word, others = None, []
            for part in line.split(" / "):
                tags, _, word = part.partition(":")
                word = word.strip()
                tags = tags.split()
                if "A" in tags:
                    american_word = american_word or word
                for tag in tags:
                    if tag in ("B", "D", "Z") and word:
                        others.append(word)
            if american_word:
                for other in others:
                    if other != american_word:
                        variants.setdefault(other, american_word)
    return variants


def read_heteronyms(path):
    """word -> [(tag, pattern of the form)]."""
    out = defaultdict(list)
    with open(path, encoding="utf-8") as f:
        for line in f:
            line = line.split("#")[0].rstrip()
            if not line.strip():
                continue
            word, tag, pattern = line.split("\t")[:3]
            pattern = pattern.replace("@first", FIRST_STRESS).replace("@later", LATER_STRESS)
            out[word].append((tag, re.compile(pattern)))
    return out


def read_accents(path):
    """word -> [(accents, form, standing)]: the hand rows of `accents.tsv`."""
    out = defaultdict(list)
    with open(path, encoding="utf-8") as f:
        for line in f:
            if line.startswith("#") or not line.strip():
                continue
            word, accents, form, standing, source = line.rstrip("\n").split("\t")[:5]
            if not source.strip() or standing not in ("V", "S", "D") or not accents or set(accents) - set("UGA"):
                sys.exit(f"accents.tsv: {word}: a row needs its accents, V, S or D, and its source")
            out[word].append((accents, parse_dia(form), standing))
    return out


def front_code(rows):
    """Sorted (word, value) rows as the table's text: blocks of `BLOCK` rows,
    the first of each written whole after `!`, the others as the length of
    the prefix shared with the row before (one character from `0` up) and the
    rest of the word."""
    lines, previous = [], ""
    for k, (word, value) in enumerate(rows):
        if k % BLOCK == 0:
            lines.append(f"!{word}\t{value}")
        else:
            shared = 0
            while shared < min(len(word), len(previous), 40) and word[shared] == previous[shared]:
                shared += 1
            lines.append(f"{chr(48 + shared)}{word[shared:]}\t{value}")
        previous = word
    return "\n".join(lines) + "\n"


def sha256(path):
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()


def plain(form):
    """A form's sounds without its stress marks."""
    return dia_string(form).replace("'", "").replace("%", "")


def base_of(word, entries):
    """The entry `word` is a regular inflection of: another entry plus -s, -es, -'s, -ed, -ing, or the
    -er and -est of a comparison, with the spelling changes of English (a final e dropped, a consonant
    doubled, y to i), whose first form begins with the first form of that entry. None for a headword.
    The sounds are asked too, so that need is not nee plus -d; an -er or -est form counts only where the
    lexicon has its partner (heftier and heftiest), so that stringer, an agent noun, and the name
    Henninger are no comparatives. An irregular form (went, children, mice) counts as a headword, and a
    name that looks like a plural (Owens beside Owen) as an inflection: this is a count by spelling and
    sound, not by grammar."""
    candidates = []
    if word.endswith("'s"):
        candidates.append(word[:-2])
    for ending in ("ies", "ied"):
        if word.endswith(ending):
            candidates.append(word[: -len(ending)] + "y")
    for ending, partner in (("ier", "iest"), ("iest", "ier")):
        if word.endswith(ending) and word[: -len(ending)] + partner in entries:
            candidates.append(word[: -len(ending)] + "y")
    for ending in ("s", "es", "ed", "ing", "er", "est"):
        if word.endswith(ending) and len(word) > len(ending) + 2:
            stem = word[: -len(ending)]
            if ending in ("er", "est") and stem + {"er": "est", "est": "er"}[ending] not in entries:
                continue
            candidates += [stem, stem + "e"]
            if len(stem) > 2 and stem[-1] == stem[-2]:
                candidates.append(stem[:-1])
    if word.endswith("d"):
        candidates.append(word[:-1])
    if word.endswith("r") and word[:-1] + "st" in entries:
        candidates.append(word[:-1])
    sounds = plain(entries[word][1][0][1])
    for base in candidates:
        if len(base) >= 3 and base != word and base in entries and sounds.startswith(plain(entries[base][1][0][1])):
            return base
    return None


def main():
    parser = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    parser.add_argument("sources", type=Path)
    parser.add_argument("--report", type=Path, default=HERE / "reports")
    parser.add_argument("--check", action="store_true", help="fail if the table would change")
    args = parser.parse_args()

    for name, digest in SOURCE_HASHES.items():
        found = sha256(args.sources / SOURCE_FILES[name])
        if found != digest:
            sys.exit(f"{name}: sha256 {found}, the table was built from {digest}")

    cmu, comments = read_cmudict(args.sources / SOURCE_FILES["cmudict"])
    brit = read_britfone(args.sources / SOURCE_FILES["britfone"])
    varcon = read_varcon(args.sources / SOURCE_FILES["varcon"])
    heteronyms = read_heteronyms(HERE / "heteronyms.tsv")
    american_rows = wiktionary.read_rows(args.sources / SOURCE_FILES["wiktionary"])
    cmu = {word: prons for word, prons in cmu.items() if WORD.match(word)}
    brit = {word: prons for word, prons in brit.items() if WORD.match(word)}

    def second_source_first(word, us_list, gb):
        """CMUdict's forms with, in the first place, a later one of them that a
        second source has where it does not have the first. Only two kinds of
        later form are looked at: the one that keeps the vowel of THOUGHT
        where the first has the merged one (`caught K AA1 T`, then
        `K AO1 T`; the reference accent keeps the two apart, as CMUdict's
        first forms of taught, law and water do), and the one with the other
        weak vowel (`service S ER1 V AH0 S`, then `S ER1 V IH0 S`). The second
        source is the British form for the first kind (its vowel says which
        set the word is in) and, for both, Wiktionary's General American
        transcription. Nothing else moves a later form forward: the first of
        either, route, data stays, and so does won beside the won of Korea."""
        first = us_list[0]
        theirs = None
        for other in us_list[1:]:
            if len(other) != len(first) or other == first:
                continue
            thought = weak = False
            for a, b in zip(first, other):
                if a == b:
                    continue
                if a[0] == "AA" and b[0] == "AO" and a[1] == b[1]:
                    thought = True
                elif {a[0], b[0]} == {"AH", "IH"} and a[1] == b[1] == 0:
                    weak = True
                else:
                    thought = weak = False
                    break
            if not thought and not weak:
                continue
            if thought and not weak and gb is not None and Pair(other, gb).cost < Pair(first, gb).cost:
                return [other] + [form for form in us_list if form is not other]
            if theirs is None:
                theirs = [wiktionary.key(reading, "U") for ipa in american_rows.get(word, {}).get("U", ()) for reading in wiktionary.variants(ipa)]
            if theirs:
                said_first = wiktionary.compare([wiktionary.key(arpabet_ipa(first), "U")], theirs)[0]
                said_other = wiktionary.compare([wiktionary.key(arpabet_ipa(other), "U")], theirs)[0]
                if said_other == "agree" and said_first != "agree":
                    return [other] + [form for form in us_list if form is not other]
        return us_list

    later_forms = 0
    for word in list(cmu):
        if len(cmu[word]) > 1:
            moved = second_source_first(word, cmu[word], brit[word][0] if word in brit else None)
            later_forms += moved is not cmu[word]
            cmu[word] = moved


    # Which letters spell which sounds, from the American dictionary itself
    aligner = Aligner()
    aligner.train([(word, tuple(s for s, _ in prons[0])) for word, prons in cmu.items()])

    def spelling_of(word, us):
        layout = aligner.align(word, tuple(s for s, _ in us))
        return Spelling(word, letter_of_each_sound(layout) if layout else None)

    r_final = {
        word for word, prons in cmu.items() if len(prons[0]) >= 1 and (prons[0][-1][0] == "ER" or (len(prons[0]) >= 2 and prons[0][-1][0] == "R" and prons[0][-2][1]))
    }

    def known_r_final(word):
        return word in r_final

    def best_pair(us_list, gb_list):
        pairs = [Pair(us, gb) for us in us_list for gb in gb_list]
        return min(pairs, key=lambda pair: pair.cost)

    # The BATH words: American AE, British ɑː
    bath_words = set()
    for word in set(cmu) & set(brit):
        us = cmu[word][0]
        pair = best_pair([us], brit[word])
        if any(dia == "B" for dia in pair.us_sets.values()):
            bath_words.add(word)

    def bath(word, letter):
        """Whether the a at `letter` of a word only CMUdict has lies in a BATH
        word it is made of: a BATH word and an ending, or a word, a BATH word
        and an ending (bathtub is not seen; grasses, afterwards, repasted are)."""
        if letter < 0:
            return False
        for ending in INFLECTIONS:
            if ending and not word.endswith(ending):
                continue
            stem = word[: len(word) - len(ending)] if ending else word
            for start in range(0, max(1, len(stem) - 2)):
                head, tail = stem[:start], stem[start:]
                if tail in bath_words and (not head or head in cmu) and start <= letter < len(stem):
                    if head or ending:
                        return True
        return False

    entries = {}  # word -> (tiers, [(tags, form)])
    stats = Counter()
    stats["American form from CMUdict's later form, which a second source has"] = later_forms
    odd_pairs = Counter()
    guess_check = Counter()
    review = []

    for word in sorted(set(cmu) | set(brit)):
        us_list, gb_list = cmu.get(word), brit.get(word)
        if us_list and gb_list:
            us1, gb1 = us_list[0], gb_list[0]
            spelling = spelling_of(word, us1)
            pair_us = best_pair([us1], gb_list)
            pair_gb = best_pair(us_list, [gb1])
            us_form, _ = american(word, us1, pair_us, spelling, known_r_final, bath)
            gb_form = british(word, gb1, pair_gb)
            # How well the spelling alone would have guessed the sets
            alone, _ = american(word, us1, None, spelling, known_r_final, bath)
            for (a, _), (b, _) in zip(alone, us_form) if len(alone) == len(us_form) else ():
                if b in "QACOB78aEIV3" and a in "QACOB78aEIV3" and not pair_us.odd:
                    guess_check[(b, a == b)] += 1
            if same(us_form, gb_form):
                entries[word] = ("CCD", [("", us_form)])
                stats["one form, both dictionaries"] += 1
            elif same(us_form, gb_form, weak=True):
                entries[word] = ("CCD", [("U", us_form), ("GA", gb_form)])
                stats["one form but for its weak vowels or the vowel of sure, both dictionaries"] += 1
            else:
                entries[word] = ("SSD", [("U", us_form), ("GA", gb_form)])
                stats["a form for each accent"] += 1
                for note in pair_us.odd:
                    odd_pairs[note] += 1
                review.append((word, "split", dia_string(us_form), dia_string(gb_form), " ".join(pair_us.odd)))
        elif us_list:
            us1 = us_list[0]
            spelling = spelling_of(word, us1)
            us_form, guessed = american(word, us1, None, spelling, known_r_final, bath)
            gb_form = british_of_american(word, us_form)
            if gb_form:
                entries[word] = ("SDD", [("U", us_form), ("GA", gb_form)])
                stats["American dictionary only, British ending derived"] += 1
            else:
                entries[word] = ("SDD", [("", us_form)])
                stats["American dictionary only"] += 1
            stats["... of them with a guessed set"] += bool(guessed)
        else:
            gb_form = british(word, gb_list[0], None)
            entries[word] = ("DSD", [("", gb_form)])
            stats["British dictionary only"] += 1

    # British and Australian spellings of American words
    variants = set()
    for other, american_word in sorted(varcon.items()):
        if WORD.match(other) and other not in entries and american_word in entries:
            tiers, forms = entries[american_word]
            entries[other] = (tiers, forms)
            variants.add(other)
            stats["spelling variants (VarCon)"] += 1

    # Heteronyms: the forms of the dictionaries, told apart by their use
    missing_uses = []
    for word, uses in heteronyms.items():
        american_forms, british_forms = [], []
        for us in cmu.get(word, []):
            spelling = spelling_of(word, us)
            pair = best_pair([us], brit[word]) if word in brit else None
            form, _ = american(word, us, pair, spelling, known_r_final, bath)
            american_forms.append(form)
        for gb in brit.get(word, []):
            pair = best_pair(cmu[word], [gb]) if word in cmu else None
            british_forms.append(british(word, gb, pair))
        forms = []
        for tag, pattern in uses:
            us_found = next((form for form in american_forms if pattern.search(dia_string(form))), None)
            gb_found = next((form for form in british_forms if pattern.search(dia_string(form))), None)
            if us_found is None and gb_found is None:
                # The dictionaries have one form of the word: it stays an ordinary entry
                missing_uses.append((word, tag, " ".join(dia_string(c) for c in american_forms + british_forms)))
            elif us_found is not None and gb_found is not None and not same(us_found, gb_found):
                # Each dictionary's own form of the use: the weak vowels, and what the sets do
                # not tell (the noun record has the vowel of comma in CMUdict, of north in Britfone)
                forms.append(("U" + tag, us_found))
                forms.append(("GA" + tag, gb_found))
            else:
                forms.append((tag, us_found if us_found is not None else gb_found))
        if len({dia_string(form) for _, form in forms}) < 2:
            continue
        entries[word] = (entries.get(word, ("SSD", None))[0], forms)
        stats["heteronyms"] += 1

    # Forms of single accents the sets do not give: before the word's others
    for word, own in read_accents(HERE / "accents.tsv").items():
        if word not in entries and set("".join(accents for accents, _, _ in own)) != set("UGA"):
            sys.exit(f"accents.tsv: {word} is in no dictionary and needs a form for each accent")
        tiers, forms = entries.get(word, ("DDD", []))
        tiers = list(tiers)
        for accents, _, standing in own:
            for accent in accents:
                tiers["UGA".index(accent)] = standing
        entries[word] = ("".join(tiers), [(accents, form) for accents, form, _ in own] + list(forms))
        stats["forms of one accent by hand (accents.tsv)"] += len(own)

    # Wiktionary, the second source (`wiktionary.py check --write`). First the forms one lexical set
    # away that its row for an accent asks for, where no dictionary of that accent has the word: the
    # entry's form (the accents that have a source say it as before), or a form for Australian English
    # alone. Wiktionary is then that accent's one source.
    mended = set()
    sets_path = HERE / "wiktionary_sets.tsv"
    for line in sets_path.read_text(encoding="utf-8").splitlines() if sets_path.exists() else ():
        fields = line.split("\t")
        if line.startswith("#") or len(fields) != 5 or fields[0] not in entries:
            continue
        word, scope, accent, form, _ = fields
        tiers, forms = entries[word]
        k = "UGA".index(accent)
        if tiers[k] != "D" or any(tags.strip("UGA") for tags, _ in forms):
            continue
        if scope == "*":
            at = next((i for i, (tags, _) in enumerate(forms) if not tags or accent in tags), None)
            if at is None:
                continue
            forms = list(forms)
            forms[at] = (forms[at][0], parse_dia(form))
        else:
            forms = [(accent, parse_dia(form))] + list(forms)
        entries[word] = (tiers[:k] + "S" + tiers[k + 1 :], forms)
        mended.add((word, accent))
        stats["sets taken from Wiktionary, " + {"U": "American", "G": "British", "A": "Australian"}[accent]] += 1
    # Then the standing of every form it agrees with: a second source where the accent had one, a
    # first one where the form was derived from another accent's
    agree_path = HERE / "wiktionary_agree.tsv"
    for line in agree_path.read_text(encoding="utf-8").splitlines() if agree_path.exists() else ():
        fields = line.split("\t")
        if line.startswith("#") or len(fields) != 2 or fields[0] not in entries:
            continue
        word, accents = fields
        tiers, forms = entries[word]
        tiers = list(tiers)
        for accent in accents:
            k = "UGA".index(accent)
            if (word, accent) in mended:
                continue
            if tiers[k] in "CS":
                tiers[k] = "V"
                stats["forms Wiktionary confirms, " + {"U": "American", "G": "British", "A": "Australian"}[accent]] += 1
            elif tiers[k] == "D":
                tiers[k] = "S"
                stats["derived forms Wiktionary has, " + {"U": "American", "G": "British", "A": "Australian"}[accent]] += 1
        entries[word] = ("".join(tiers), forms)

    # One main stress for every word that has no weak form. Both dictionaries
    # have entries without one (Britfone: dye, cascade, germ; CMUdict:
    # endometrial, reapply): the stress of the word's other form where the
    # syllables match, else the first secondary stress, the first vowel that
    # is not weak, the first vowel. They go to the review queue.
    weak_words = set(re.findall(r'(?:\bword\(|word: )"([a-z\']+)"', FUNCTION_WORDS.read_text(encoding="utf-8")))
    for word in sorted(entries):
        tiers, forms = entries[word]
        if word in weak_words or word.startswith("'"):
            continue
        # A weak form beside a full one (Britfone's just, per, um with a
        # schwa and no stress) is no form to cite: the word's other form is
        # the form of every accent
        if len(forms) == 2 and all(tags in ("U", "GA") for tags, _ in forms):
            weak = [
                all(stress != 1 and (stress is None or dia in "@y") for dia, stress in form)
                and any(stress is not None for _, stress in form)
                for _, form in forms
            ]
            if weak[0] != weak[1]:
                kept = forms[0 if weak[1] else 1][1]
                review.append((word, "weak form left out", dia_string(forms[weak.index(True)][1]), dia_string(kept), ""))
                tiers = "".join("S" if tier == "S" else tier for tier in tiers)
                entries[word] = (tiers, [("", kept)])
                stats["weak forms left out for the word's full form"] += 1
                continue
        fixed, changed = [], False
        for tags, form in forms:
            stresses = [stress for _, stress in form if stress is not None]
            if not stresses or 1 in stresses:
                fixed.append((tags, form))
                continue
            others = [[stress for _, stress in other if stress is not None] for _, other in forms]
            pattern = next((other for other in others if len(other) == len(stresses) and 1 in other), None)
            if pattern is not None:
                at = pattern.index(1)
            elif 2 in stresses:
                at = stresses.index(2)
            else:
                vowels = [dia for dia, stress in form if stress is not None]
                at = next((i for i, dia in enumerate(vowels) if dia not in "@y"), 0)
            vowel, new_form = -1, []
            for dia, stress in form:
                if stress is not None:
                    vowel += 1
                    if vowel == at:
                        stress = 1
                new_form.append((dia, stress))
            review.append((word, "no main stress", dia_string(form), dia_string(new_form), tags))
            fixed.append((tags, new_form))
            changed = True
        if changed:
            entries[word] = (tiers, fixed)
            stats["forms given the main stress their source lacks"] += 1
        # Several main stresses (CMUdict writes two in compounds and letter
        # names, 1,518 words) would give a word two accents of the melody.
        # The one that stays is where the word's other sources put their one
        # main stress, if on one of them: for an American form Wiktionary's
        # American rows, then Britfone; for a British or shared form Britfone,
        # then Wiktionary's. Else the last: of the CMUdict words with two whose
        # Wiktionary rows agree on one, 61 have it on the last and 42 on the
        # first (baseball, downtown; read 2026-12-09). The others become
        # secondary stresses, and the choice goes to the review queue.
        fixed, changed = [], False
        for tags, form in entries[word][1]:
            vowels = [stress for _, stress in form if stress is not None]
            mains = [n for n, stress in enumerate(vowels) if stress == 1]
            if len(mains) < 2:
                fixed.append((tags, form))
                continue

            def from_britfone():
                for pron in brit.get(word, ()):
                    theirs = [stress for _, stress in pron if stress is not None]
                    if len(theirs) == len(vowels) and theirs.count(1) == 1 and theirs.index(1) in mains:
                        return theirs.index(1)
                return None

            def from_wiktionary(accents):
                votes = set()
                for accent in accents:
                    for ipa in american_rows.get(word, {}).get(accent, ()):
                        for reading in wiktionary.variants(ipa):
                            tokens, main = wiktionary.key(reading, accent)
                            if main is None:
                                continue
                            nuclei = [k for k, token in enumerate(tokens) if token[0] in wiktionary.VOWEL_START]
                            if len(nuclei) == len(vowels) and main in nuclei:
                                votes.add(nuclei.index(main))
                return votes.pop() if len(votes) == 1 and next(iter(votes)) in mains else None

            if tags == "U":
                found = [(from_wiktionary("U"), "Wiktionary"), (from_britfone(), "Britfone")]
            else:
                found = [(from_britfone(), "Britfone"), (from_wiktionary("GU" if not tags else "G"), "Wiktionary")]
            choice, why = next(((at, why) for at, why in found if at is not None), (mains[-1], "the last"))
            vowel, new_form = -1, []
            for dia, stress in form:
                if stress is not None:
                    vowel += 1
                    if stress == 1 and vowel != choice:
                        stress = 2
                new_form.append((dia, stress))
            review.append((word, f"several main stresses: {why}", dia_string(form), dia_string(new_form), tags))
            stats[f"forms with several main stresses, one kept by {why}"] += 1
            fixed.append((tags, new_form))
            changed = True
        if changed:
            entries[word] = (entries[word][0], fixed)

    rows = []
    for word in sorted(entries):
        tiers, forms = entries[word]
        value = tiers + "|".join((f"{tags}:" if tags else "") + dia_string(form) for tags, form in forms)
        rows.append((word, value))
    text = front_code(rows)

    for word in entries:
        for accent, tier in zip(("American", "British", "Australian"), entries[word][0]):
            stats[f"standing {tier}, {accent}"] += 1
    for word in entries:
        if word in variants:
            continue
        stats["kind: inflected form" if base_of(word, entries) else "kind: headword"] += 1
    stats["kind: spelling variant"] = len(variants)
    stats["entries"] = len(rows)
    stats["table bytes"] = len(text.encode("utf-8"))
    args.report.mkdir(parents=True, exist_ok=True)
    report = {
        "counts": dict(sorted(stats.items())),
        "pairs outside the correspondences": dict(odd_pairs.most_common(60)),
        "guessed sets on words both dictionaries have": {
            dia: {"right": guess_check[(dia, True)], "wrong": guess_check[(dia, False)]}
            for dia in sorted({key[0] for key in guess_check})
        },
        "BATH words": len(bath_words),
        "heteronym uses the dictionaries have no form for": [" ".join(row[:2]) for row in missing_uses],
    }
    (args.report / "lexicon.json").write_text(json.dumps(report, ensure_ascii=False, indent=1) + "\n", encoding="utf-8")
    with open(args.report / "review.tsv", "w", encoding="utf-8") as f:
        f.write("word\twhy\tAmerican\tBritish\tpairs\n")
        for row in review:
            f.write("\t".join(row) + "\n")
    print(json.dumps(report, ensure_ascii=False, indent=1))

    if args.check:
        if not TABLE.exists() or TABLE.read_text(encoding="utf-8") != text:
            sys.exit(f"{TABLE} is not what the sources give")
        return
    TABLE.parent.mkdir(parents=True, exist_ok=True)
    TABLE.write_text(text, encoding="utf-8")


if __name__ == "__main__":
    main()

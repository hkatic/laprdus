#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""Wiktionary as a second source of the English pronunciations.

    python3 tools/english/wiktionary.py extract DUMP.jsonl.gz wiktionary.tsv [--every wiktionary_all.tsv]
    python3 tools/english/wiktionary.py check wiktionary.tsv --engine PROGRAM [--report DIR] [--write]

`extract` reads the English entries of a Wiktextract dump (kaikki.org; the text
of Wiktionary, CC BY-SA 4.0) and keeps every pronunciation that is labelled
with one of the three accents: word, part of speech, labels, IPA.

`check` lays each of them beside the forms the engine's lexicon has for the
word in that accent (PROGRAM is `english_phones`, asked with `--forms`) and
says for every word and accent whether the two agree:

    agree   the same sounds and the same main stress as one of Wiktionary's forms
    weak    the same but for a weak vowel written ɪ in one and ə in the other
    stress  the same sounds, the main stress on another syllable
    differ  anything else

Wiktionary decides nothing. Where it agrees with a form, the form has a second
source in that accent (or a first one, where it was derived from another
accent's): `--write` writes those words to `wiktionary_agree.tsv`, which
`lexicon.py` reads for the standing of each entry. Where it differs, the word
goes to the review queue (`reports/wiktionary_review.tsv`): nothing is changed
by itself.

Two transcriptions are compared sound by sound after both are brought to one
way of writing the accent (`US`, `GB`, `AU` below): Wiktionary's editors write
RP /e/ or /ɛ/, /æ/ or /a/, /əʊ/ or /oʊ/, GA /ɝ/ or /ɜɹ/, and Australian
English in two systems (Harrington, Cox and Evans's, which the engine prints,
and Mitchell and Delbridge's, close to RP's). A [ɾ] stands for t or d.
"""

import argparse
import gzip
import json
import re
import subprocess
import sys
import unicodedata
from collections import Counter, defaultdict
from pathlib import Path

HERE = Path(__file__).resolve().parent

# The labels of an accent, and the labels that make a row something else
# than the accent's ordinary form.
LABELS = {
    "U": {"General-American", "US"},
    "G": {"Received-Pronunciation", "UK"},
    "A": {"Australia", "General-Australian"},
}
ALSO = {"Canada", "New-Zealand", "General-American", "US", "Received-Pronunciation", "UK", "Australia", "General-Australian"}
ACCENTS = "UGA"

VOWEL_START = set("iɪeɛæaɑɒɔoʊuʌɐəɜʉ")


def extract(dump, out, every=None):
    """`out`: the rows labelled with one of the three accents and nothing else. `every`, where given:
    every English pronunciation with all it is labelled with (word, part of speech, the number of its
    etymology, labels, note, IPA), which `verify.py` reads for what a word is in a use."""
    kept = 0
    wide = open(every, "w", encoding="utf-8") if every else None
    with gzip.open(dump, "rt", encoding="utf-8") as lines, open(out, "w", encoding="utf-8") as table:
        for line in lines:
            try:
                entry = json.loads(line)
            except ValueError:
                continue
            word = entry.get("word", "")
            if entry.get("lang_code") != "en" or not word or " " in word or len(word) > 40:
                continue
            for sound in entry.get("sounds", ()):
                ipa, tags = sound.get("ipa"), set(sound.get("tags") or ())
                if wide and ipa:
                    fields = [word, entry.get("pos", ""), str(entry.get("etymology_number") or ""), ",".join(sorted(tags)), sound.get("note") or "", ipa]
                    wide.write("\t".join(field.replace("\t", " ").replace("\n", " ") for field in fields) + "\n")
                if not ipa or not tags or tags - ALSO:
                    continue
                accents = "".join(a for a in ACCENTS if tags & LABELS[a])
                if accents:
                    table.write("\t".join([word, entry.get("pos", ""), accents, ipa]) + "\n")
                    kept += 1
    if wide:
        wide.close()
    print(kept, "pronunciations with a label of one of the three accents", file=sys.stderr)


def read_rows(path):
    """word -> accent -> [IPA], from `extract`'s table or the wider one with every label."""
    rows = defaultdict(lambda: defaultdict(list))
    with open(path, encoding="utf-8") as table:
        for line in table:
            fields = line.rstrip("\n").split("\t")
            if len(fields) < 4:
                continue
            word, _, labels, ipa = fields[:4]
            if set(labels) <= set(ACCENTS) and labels:
                accents = labels
            else:
                tags = set(labels.split(","))
                if not labels or tags - ALSO:
                    continue
                accents = "".join(a for a in ACCENTS if tags & LABELS[a])
            if word != word.lower() or not re.fullmatch(r"[a-z']+", word):
                continue
            for accent in accents:
                rows[word][accent].append(ipa)
    return rows


STRIP = "ˌ.‿͡ʰ̥̯̃̆ ˑ̬̪̚ʲʷ̞̝̟̠̈̊ˈ-"
COMMON = [
    ("ɹ̩", "əɹ"), ("ɚ", "əɹ"), ("ɝ", "ɜɹ"), ("ɜ˞", "ɜɹ"), ("ə˞", "əɹ"), ("˞", "ɹ"),
    ("l̩", "əl"), ("n̩", "ən"), ("m̩", "əm"), ("ɫ̩", "əl"), ("ᵊ", "ə"),
    ("ɻ", "ɹ"), ("r", "ɹ"), ("ɫ", "l"), ("g", "ɡ"), ("ʍ", "w"), ("hw", "w"),
    ("ɘ", "ə"), ("ɨ", "ɪ"), ("ᵻ", "ɪ"), ("ᵿ", "ʊ"), ("ʔ", "t"), ("ʤ", "dʒ"), ("ʧ", "tʃ"), ("ɵ", "ʊ"),
]
# (ɛɚ, ɪɚ, ʊɚ, aɪɚ, aʊɚ are one editor's writing of what the next writes ɛɹ, ɪɹ, ʊɹ, aɪɹ, aʊɹ: care, clear, fire, our)
US = [
    ("ː", ""), ("ɛəɹ", "ɛɹ"), ("ɪəɹ", "ɪɹ"), ("ʊəɹ", "ʊɹ"), ("ɔəɹ", "ɔɹ"), ("aɪəɹ", "aɪɹ"), ("aʊəɹ", "aʊɹ"),
    ("ɜɹ", "əɹ"), ("ʌɹ", "əɹ"), ("ɐ", "ʌ"), ("a", "A"), ("Aɪ", "aɪ"), ("Aʊ", "aʊ"), ("A", "ɑ"),
    ("ɒ", "ɑ"), ("e", "E"), ("Eɪ", "eɪ"), ("E", "eɪ"), ("o", "O"), ("Oʊ", "oʊ"), ("O", "oʊ"),
    ("iɹ", "ɪɹ"), ("eɪɹ", "ɛɹ"), ("æɹ", "ɛɹ"), ("uɹ", "ʊɹ"), ("oʊɹ", "ɔɹ"), ("ɑɹ", "ɑɹ"),
]
# S is SQUARE, written ɛː, ɛə or eə
GB = [
    ("(ɹ)", ""), ("ɛː", "S"), ("ɛə", "S"), ("eə", "S"), ("ː", ""), ("e", "E"), ("Eɪ", "eɪ"), ("E", "ɛ"), ("ɛɪ", "eɪ"),
    ("æ", "a"), ("ɐ", "ʌ"), ("oʊ", "əʊ"), ("əw", "əʊ"), ("ʌɪ", "aɪ"), ("ɑɪ", "aɪ"), ("ʉ", "u"),
]
# Mitchell and Delbridge's symbols in Harrington, Cox and Evans's
AU_MD = [
    ("aɪ", "ɑe"), ("ɑɪ", "ɑe"), ("eɪ", "æɪ"), ("ɔɪ", "oɪ"), ("aʊ", "æɔ"), ("oʊ", "əʉ"), ("əʊ", "əʉ"), ("eə", "eː"), ("ɛə", "eː"),
    ("ɑː", "ɐː"), ("aː", "ɐː"), ("ɔː", "oː"), ("uː", "ʉː"), ("ʌ", "ɐ"), ("ɒ", "ɔ"), ("ɛ", "e"),
]
AU_MARKS_HCE = ("ʉ", "ɐ", "æɪ", "ɑe", "æɔ", "oː", "eː", "oɪ")
AU_MARKS_MD = ("ɒ", "ʌ", "aɪ", "eɪ", "aʊ", "ɔɪ", "ɔː", "ɑː", "uː", "əʊ", "oʊ", "ɑɪ")
# A plain a is the open central vowel in the Australian rows: STRUT short, PALM long. The vowel of
# mouth is written æʊ in many of Wiktionary's Australian rows and æɔ by Harrington, Cox and Evans
AU = [("(ɹ)", ""), ("ɛ", "e"), ("iː", "i"), ("ʉː", "ʉ"), ("ɜː", "ɜ"), ("oː", "o"), ("æʊ", "æɔ"), ("a", "ɐ")]
TOKENS = sorted(
    ["eɪ", "oʊ", "aɪ", "aʊ", "ɔɪ", "əʊ", "ɪə", "ʊə", "æɪ", "əʉ", "ɑe", "æɔ", "oɪ", "ɐː", "eː", "tʃ", "dʒ"], key=len, reverse=True
)


def variants(ipa):
    """The readings of a transcription with optional sounds in parentheses: with and without each."""
    out = [""]
    for piece in re.split(r"(\([^)]*\))", ipa):
        if piece.startswith("("):
            out = [o + extra for o in out for extra in ("", piece[1:-1])][:16]
        else:
            out = [o + piece for o in out]
    return out


def key(ipa, accent):
    """The sounds of a transcription, brought to one writing of the accent, and the vowel that has the main stress."""
    text = unicodedata.normalize("NFC", ipa).strip("/[]")
    if accent == "A":
        # The marks of a narrower writing (/ˈpɹɑ̟ɪ̯s/ price) stand between the letters the two notations are told by
        text = "".join(c for c in text if not (unicodedata.combining(c) and c in STRIP))
    if accent == "A" and not any(mark in text for mark in AU_MARKS_HCE) and any(mark in text for mark in AU_MARKS_MD):
        for old, new in AU_MD:
            text = text.replace(old, new)
    for old, new in COMMON:
        text = text.replace(old, new)
    stress = text.find("ˈ")
    text = "".join(c if c == "ˈ" or c not in STRIP else "" for c in text)
    marked = text.find("ˈ") if stress >= 0 else -1
    text = text.replace("ˈ", "\0")
    if accent != "U":
        # No r but before a vowel: ɚ and ɝ, written out above, lose theirs, around keeps its own
        text = text.replace("(ɹ)", "")
        text = re.sub(r"ɹ(?!\x00?[%s])" % "".join(VOWEL_START), "", text)
    for old, new in {"U": US, "G": GB, "A": AU}[accent]:
        text = text.replace(old, new)
    tokens, main, i = [], None, 0
    pending = False
    while i < len(text):
        if text[i] == "\0":
            pending = True
            i += 1
            continue
        token = next((t for t in TOKENS if text.startswith(t, i)), text[i])
        if pending and token[0] in VOWEL_START:
            main, pending = len(tokens), False
        tokens.append(token)
        i += len(token)
    if marked < 0:
        main = None
    return tokens, main


def same_sound(a, b):
    return a == b or {a, b} in ({"ɾ", "t"}, {"ɾ", "d"})


# The vowels of weak syllables that one transcriber writes one way and the next another: the ɪ or ə of
# roses and before, the i or ɪ of happy and react, the ʌ or ə of an unstressed un-, the ʊ or ə of to
WEAK = [{"ɪ", "ə"}, {"i", "ɪ"}, {"i", "ə"}, {"ʌ", "ə"}, {"ɐ", "ə"}, {"ʊ", "ə"}, {"ʉ", "ə"}, {"u", "ʊ"}, {"u", "ə"}]


def weak_only(a, b, main_a):
    """The two differ only in the vowels of weak syllables."""
    return len(a) == len(b) and all(same_sound(x, y) or ({x, y} in WEAK and k != main_a) for k, (x, y) in enumerate(zip(a, b)))


def compare(ours, theirs):
    """The verdict for one accent, and for a 'differ' the pairs of sounds that differ."""
    best, pairs = "differ", None
    order = {"agree": 0, "weak": 1, "stress": 2, "differ": 3}
    for a, main_a in ours:
        for b, main_b in theirs:
            sounds = len(a) == len(b) and all(same_sound(x, y) for x, y in zip(a, b))
            stress = main_a is None or main_b is None or main_a == main_b or sum(t[0] in VOWEL_START for t in a) < 2
            if sounds and stress:
                verdict = "agree"
            elif sounds:
                verdict = "stress"
            elif stress and weak_only(a, b, main_a):
                verdict = "weak"
            else:
                verdict = "differ"
                if pairs is None and len(a) == len(b):
                    pairs = [(x, y) for x, y in zip(a, b) if not same_sound(x, y)]
            if order[verdict] < order[best]:
                best = verdict
    return best, pairs


# The lexical sets one accent merges and another keeps apart, as the lexicon writes them (`dia.py`): what
# a form that was made from another accent's may have wrong. American English has one vowel for TRAP and
# BATH, for LOT and PALM, for CLOTH and THOUGHT, and no yod after t, d, n; before r it has one vowel for
# DRESS and SQUARE, for KIT and NEAR, for STRUT and NURSE.
SETS = {
    "a": "BA", "B": "aA", "A": "QBa", "Q": "ACO", "C": "QO", "O": "CQ",
    "E": "8", "8": "Ea", "I": "7", "7": "I", "V": "3", "3": "V", "U": "9u", "9": "UO",
}  # fmt: skip
YOD_AFTER = "tdnszlT"


def candidates(form):
    """The forms one set or one yod away from a form."""
    out = []
    for k, sym in enumerate(form):
        for other in SETS.get(sym, ""):
            out.append(form[:k] + other + form[k + 1 :])
        if sym == "u" and k and form[k - 1] in YOD_AFTER + "'%" and (form[k - 1] in YOD_AFTER or (k > 1 and form[k - 2] in YOD_AFTER)):
            at = k - 1 if form[k - 1] in "'%" else k
            out.append(form[:at] + "j" + form[at:])
        if sym == "j" and k + 1 < len(form) and form[k + 1 :].lstrip("'%").startswith("u"):
            out.append(form[:k] + form[k + 1 :])
    return out


def parse_entry(text):
    """The standings and the forms of an entry: [(accents, uses, form)]."""
    tiers, forms = text[:3], []
    for piece in text[3:].split("|"):
        tags, _, form = piece.rpartition(":")
        forms.append(("".join(c for c in tags if c.isupper()), "".join(c for c in tags if c.islower()), form))
    return tiers, forms


def ask(engine, flag, lines):
    done = subprocess.run([engine, flag], input="\n".join(lines) + "\n", capture_output=True, text=True, check=True)
    return [line.split("\t") for line in done.stdout.splitlines()]


def check(args):
    rows = read_rows(args.table)
    words = sorted(rows)
    counts = {a: Counter() for a in ACCENTS}
    differences = {a: Counter() for a in ACCENTS}
    review, agree, to_try = [], [], []
    for fields in ask(args.engine, "--forms", words):
        word, said, entry = fields[0], fields[1:4], fields[4] if len(fields) > 4 else ""
        agreed = ""
        tiers, forms = parse_entry(entry) if entry else ("", [])
        by_use = any(uses for _, uses, _ in forms)
        for accent, own in zip(ACCENTS, said):
            theirs = rows[word].get(accent)
            if not theirs:
                continue
            if not own:
                counts[accent]["not in the lexicon"] += 1
                continue
            # A word has one form in an accent unless its forms differ by use (record, lead)
            listed = own.split(" | ")
            ours = [key(form, accent) for form in (listed if by_use else listed[:1])]
            keys = [key(v, accent) for ipa in theirs for v in variants(ipa)]
            verdict, pairs = compare(ours, keys)
            counts[accent][verdict] += 1
            if verdict == "agree":
                agreed += accent
                continue
            review.append([word, accent, verdict, own, " ".join(theirs)])
            if pairs and len(pairs) <= 2:
                for x, y in pairs:
                    differences[accent][x + ":" + y] += 1
            # A form that no source of this accent gave may have a set wrong
            if verdict == "differ" and tiers["UGA".index(accent)] == "D" and not by_use:
                general = [form for accents, _, form in forms if not accents or accent in accents]
                if general:
                    to_try.append((word, accent, general[0], keys, tiers, len(review) - 1))
        if agreed:
            agree.append((word, agreed))

    # The forms one set away that make the accent's form Wiktionary's, and leave alone the form of every
    # accent that has a source: the British form of a word only the American dictionary has (the whole
    # entry gets the form), or a form for Australian English alone
    asked = sorted({c for _, _, form, _, _, _ in to_try for c in [form] + candidates(form)})
    said = {fields[0]: fields[1:4] for fields in ask(args.engine, "--map", asked)} if asked else {}
    sets = []
    for word, accent, form, keys, tiers, row in to_try:
        k = "UGA".index(accent)
        found = []
        for other in candidates(form):
            if other not in said or not said[other][k]:
                continue
            sourced = [j for j in range(3) if tiers[j] != "D"]
            whole = all(said[other][j] == said[form][j] for j in sourced)
            if accent != "A" and not whole:
                continue
            if compare([key(said[other][k], accent)], keys)[0] == "agree":
                found.append((other, "*" if whole else accent))
        if len({other for other, _ in found}) == 1:
            other, scope = found[0]
            source = "Wiktionary %s: %s" % ({"U": "General American", "G": "Received Pronunciation", "A": "Australia"}[accent], " ".join(rows[word][accent]))
            sets.append((word, scope, accent, other, source))
            review[row][2] += ", set taken from Wiktionary: " + other
            counts[accent]["... of them mended by one set"] += 1

    for accent in ACCENTS:
        total = sum(v for k, v in counts[accent].items() if k in ("agree", "weak", "stress", "differ"))
        print(accent, "compared", total, dict(counts[accent]))
        print("   ours:theirs", " ".join("%s %d" % pair for pair in differences[accent].most_common(args.top)))
    if args.report:
        with open(Path(args.report) / "wiktionary_review.tsv", "w", encoding="utf-8") as out:
            out.write("# word\taccent\tverdict\tthe lexicon's forms\tWiktionary's\n")
            for row in review:
                out.write("\t".join(row) + "\n")
        summary = {a: dict(counts[a]) for a in ACCENTS}
        with open(Path(args.report) / "wiktionary.json", "w", encoding="utf-8") as out:
            json.dump(summary, out, indent=1, ensure_ascii=False, sort_keys=True)
            out.write("\n")
    if args.write:
        # A set taken earlier is in the table by now, and its word agrees: the row stays
        kept = {}
        path = HERE / "wiktionary_sets.tsv"
        agreed = dict(agree)
        if path.exists():
            for line in path.read_text(encoding="utf-8").splitlines():
                fields = line.split("\t")
                if not line.startswith("#") and len(fields) == 5 and fields[2] in agreed.get(fields[0], ""):
                    kept[(fields[0], fields[2])] = tuple(fields)
        for row in sets:
            kept[(row[0], row[2])] = row
        with open(path, "w", encoding="utf-8") as out:
            out.write("# Forms one lexical set away from the lexicon's that Wiktionary's row for an accent asks for, where no\n")
            out.write("# dictionary of that accent has the word: word, * (the form of the whole entry; the forms of the accents\n")
            out.write("# that have a source stay what they are) or A (a form for Australian English alone), the accent whose\n")
            out.write("# row it is, the form, the row. Written by wiktionary.py; read by lexicon.py.\n")
            for key_ in sorted(kept):
                out.write("\t".join(kept[key_]) + "\n")
        with open(HERE / "wiktionary_agree.tsv", "w", encoding="utf-8") as out:
            out.write("# Words whose form in the lexicon is the one Wiktionary gives for an accent (U American, G British,\n")
            out.write("# A Australian). Written by wiktionary.py; read by lexicon.py for the standing of each entry.\n")
            for word, accents in agree:
                out.write(word + "\t" + accents + "\n")
        print("written:", len(agree), "words that agree,", len(kept), "sets")


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    sub = ap.add_subparsers(dest="command", required=True)
    one = sub.add_parser("extract")
    one.add_argument("dump")
    one.add_argument("out")
    one.add_argument("--every", help="also write every English pronunciation with its labels here")
    two = sub.add_parser("check")
    two.add_argument("table")
    two.add_argument("--engine", required=True)
    two.add_argument("--report")
    two.add_argument("--write", action="store_true")
    two.add_argument("--top", type=int, default=30)
    args = ap.parse_args()
    if args.command == "extract":
        extract(args.dump, args.out, args.every)
    else:
        check(args)


if __name__ == "__main__":
    main()

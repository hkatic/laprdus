#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""The verification tables of the English pronunciations, one for each accent.

    python3 tools/english/verify.py SOURCES --engine PROGRAM [--check]

SOURCES is the folder `lexicon.py` reads (CMUdict, Britfone, the extract of
Wiktionary); PROGRAM is the engine's `english_phones`, asked with `--texts`.

For each accent, every row of `verification/words.tsv` (the words the request
for English named, minimal pairs, heteronyms in a sentence that tells which,
irregular spellings, names, words no dictionary has), every word of
`verification/frequent.txt` (the 2,000 most frequent words) and every word of
`verification/described.tsv` is said by the engine, alone or in its sentence,
and laid beside up to three sources that do not depend on one another:

    1  the accent's dictionary: CMUdict for en-US, Britfone for en-GB. There is
       no open dictionary of Australian English: en-AU has no first source.
    2  Wiktionary's phonemic transcriptions of the word that are labelled
       for the accent, or for no variety at all (CC BY-SA 4.0; read from
       `wiktionary.py extract --every`). For a heteronym, those of the use the
       row names (`noun/1`: the part of speech and the number of the
       etymology in Wiktionary's entry). Forms it calls dialectal, dated,
       rare or a merger's are left out.
    3  a published description of the accent: for a word alone, the vowel its
       word list gives the word under the stress (`described.tsv`); for a
       function word in a sentence, the forms it has in connected speech
       (`weak.tsv`)

and written to `verification/en_us.tsv`, `en_gb.tsv`, `en_au.tsv`:

    word, context, expected, actual, source 1, source 2, source 3, variants, status

`expected` is what the sources say, `actual` what the engine says (in a
sentence, the word's part of it). The status of a row:

    verified    two or three sources have the word and each agrees with the engine
    single      one source agrees, the others do not have the word or give a
                form that differs in a weak vowel alone (listed under variants)
    unresolved  a source has the word and says something else: the stress, a
                sound, or (with no source agreeing) a weak vowel. For a word
                its sentence leaves unstressed, a dictionary that lists only
                other forms is not counted against it (dictionaries do not
                list every weak form), but a weak form no source has is
                unresolved
    predicted   no source has the word in this accent: the engine's form comes
                from another accent's by rule, or from the letter-to-sound rules

An unresolved row says first, among the variants, where the trace and its
sources part: "in: text to phones" (a sound differs), "in: stress assignment"
(the sounds agree, the stress does not), "in: weak form" or "in: weak vowel"
(a reduced form or vowel no source confirms). Whether the audio realizes the
trace well is a listener's question and is never written here.

Nothing here is a listener's judgement, and "verified" means only that two
written sources and the engine agree on the sounds and the main stress. The
first source is not independent of the engine's lexicon, which was made from
it: for it the table checks that the form survived the way through the
lexicon. `--check` fails where a table would change.

The engine's test `the_verification_tables_are_what_the_engine_says` reads the
three tables: every `actual` must be what the engine says now.
"""

import argparse
import hashlib
import json
import re
import subprocess
import sys
from collections import Counter, defaultdict
from pathlib import Path

import dia
from lexicon import SOURCE_FILES
from wiktionary import compare, key, same_sound, variants

HERE = Path(__file__).resolve().parent
TABLES = HERE / "verification"
ACCENTS = [("U", "en_us", "en-US", "CMUdict"), ("G", "en_gb", "en-GB", "Britfone"), ("A", "en_au", "en-AU", "")]

# The broad notation of a description, in the writing the comparison knows
DESCRIBED_AS = {"U": {"ai": "aɪ", "au": "aʊ", "o": "oʊ", "e": "eɪ", "ɜ": "ɝ"}}
USES = {"noun", "verb", "adj"}
# Every English pronunciation of Wiktionary with its labels (`wiktionary.py extract --every`), of the
# Wiktextract dump of kaikki.org of 30 October 2026
WIKTIONARY_FILE = "wiktextract/wiktionary_all.tsv"
WIKTIONARY_HASH = "e2094320bfbaf69d8d084bb865541b480b9c2e6cc5fbf5f47977e29bdc16a733"
VOWEL_START = set("iɪeɛæaɑɒɔoʊuʌɐəɜʉS")


def read_cmudict(path):
    """word -> its forms in the IPA, in the file's order."""
    entries, _ = dia.read_cmudict(path)
    forms = {}
    for word, prons in entries.items():
        try:
            forms[word] = [dia.arpabet_ipa(pron) for pron in prons]
        except KeyError:
            continue
    return forms


def read_britfone(path):
    forms = defaultdict(list)
    with open(path, encoding="utf-8") as table:
        for line in table:
            word, _, sounds = line.strip().partition(",")
            word = re.sub(r"\(\d+\)$", "", word).lower()
            if word and sounds:
                forms[word].append(sounds.replace(" ", ""))
    return forms


# What Wiktionary labels a pronunciation with (the labels of Wiktextract and the notes beside them,
# in small letters): the names of the three accents, what says nothing of where a form is said, and
# what makes a form something else than the accent's ordinary one. A row with any other label is
# another variety's.
OURS = {
    "U": {"general-american", "general american", "us", "ga"},
    "G": {"received-pronunciation", "received pronunciation", "uk", "rp"},
    "A": {"australia", "general-australian", "general australian", "australian"},
}
SOUTHERN_BRITISH = {"british", "southern", "standard"}
NEUTRAL = {
    "", "strong form", "weak form", "stressed", "unstressed", "stressed form", "unstressed form", "also", "phoneme",
    "name", "letter", "proper-noun", "standard", "contemporary", "before a consonant", "before a vowel",
    "alternative pronunciation",
}  # fmt: skip
NOT_ORDINARY = (
    "dialect", "obsolete", "nonstandard", "rare", "dated", "uncommon", "archaic", "proscribed", "colloquial",
    "regional", "early", "merger", "some accents", "interrogative", "raising", "humorous", "sometimes", "informal",
)  # fmt: skip


def accents_of(labels, note):
    """The accents a row of Wiktionary is for, and whether it names them: ours it names; all three where it names no variety."""
    pieces = {piece.strip(" ]").lower() for piece in labels.split(",")} | {piece.strip(" ]").lower() for piece in re.split(r"[;,]", note)}
    # The accent without a merger or a raising is the reference accent
    pieces = {piece for piece in pieces if not piece.startswith("without ")}
    if any(word in piece for piece in pieces for word in NOT_ORDINARY):
        return "", False
    # Standard Southern British in the transcription of Lindsey's (/oːl/ all, /wɑjnd/ wind), which
    # the comparison does not read: the rows in the Received Pronunciation's symbols stand for it
    if SOUTHERN_BRITISH <= pieces:
        return "", False
    found = "".join(accent for accent in "UGA" if pieces & OURS[accent])
    if found:
        return found, True
    return ("UGA" if pieces <= NEUTRAL else ""), False


def read_wiktionary(path, wanted):
    """word -> accent -> [(part of speech, etymology, IPA, whether the row names the accent)], the phonemic transcriptions alone."""
    rows = defaultdict(lambda: defaultdict(list))
    names = defaultdict(lambda: defaultdict(list))
    with open(path, encoding="utf-8") as table:
        for line in table:
            fields = line.rstrip("\n").split("\t")
            if len(fields) < 6 or fields[0].lower() not in wanted:
                continue
            word, pos, etymology, labels, note, ipa = fields[:6]
            # A word's own entry; the entry with a capital (London, Sarah) is kept apart
            if word == word.lower():
                into = rows[word]
            elif word == word[:1].upper() + word[1:].lower():
                into = names[word.lower()]
            else:
                continue
            accents, named = accents_of(labels, note)
            for accent in accents:
                for form in re.findall(r"/([^/\[\]]+)/", ipa):
                    if form.endswith("-") or form.startswith("-"):
                        continue
                    if (pos, etymology, form, named) not in into[accent]:
                        into[accent].append((pos, etymology, form, named))
    # ... and stands for a word that has no entry in small letters at all (to is not the surname To)
    for word, found in names.items():
        if word not in rows:
            rows[word] = found
    return rows


def read_rows():
    """[(word, context, use)]: the named words first, then the described and the frequent ones."""
    rows, seen = [], set()
    with open(TABLES / "words.tsv", encoding="utf-8") as table:
        for line in table:
            if line.startswith("#") or not line.strip():
                continue
            word, context, use = line.rstrip("\n").split("\t")
            rows.append((word, context, use))
            if context == "-":
                seen.add(word)
    described = defaultdict(dict)
    with open(TABLES / "described.tsv", encoding="utf-8") as table:
        for line in table:
            if line.startswith("#") or not line.strip():
                continue
            accent, word, vowel, where = line.rstrip("\n").split("\t")
            described[accent][word] = (vowel, where)
    weak = defaultdict(dict)
    with open(TABLES / "weak.tsv", encoding="utf-8") as table:
        for line in table:
            if line.startswith("#") or not line.strip():
                continue
            accent, word, forms, where = line.rstrip("\n").split("\t")
            weak[accent][word] = (forms.split(), where)
    frequent = [line.strip() for line in open(TABLES / "frequent.txt", encoding="utf-8") if line.strip() and not line.startswith("#")]
    return rows, seen, (described, weak), frequent


def words_of(text):
    return [re.sub(r"^[^\w']+|[^\w']+$", "", piece).lower() for piece in text.split()]


def part_of(said, context, word):
    """The engine's sounds of `word` in what it said of `context`, and the sounds of the word after it."""
    tokens = [token for token in said.split() if token not in ("|", "‖")]
    words = words_of(context)
    target = words_of(word)
    if len(tokens) != len(words) or not target:
        return None, None
    for at in range(len(words) - len(target) + 1):
        if words[at : at + len(target)] == target:
            after = tokens[at + len(target)] if at + len(target) < len(tokens) else None
            return " ".join(tokens[at : at + len(target)]), after
    return None, None


def keys(forms, accent):
    return [key(reading, accent) for form in forms for reading in variants(form)]


def judge(actual, forms, accent):
    return compare(keys([actual], accent), keys(forms, accent))[0]


def described_verdict(actual, vowel, accent):
    """Whether the vowel under the main stress is the one a description gives the word."""
    tokens, main = key(actual, accent)
    wanted, _ = key(DESCRIBED_AS.get(accent, {}).get(vowel, vowel), accent)
    if main is None:
        main = next((i for i, token in enumerate(tokens) if token[0] in VOWEL_START), None)
    if main is None:
        return "differ"
    found = tokens[main : main + len(wanted)]
    return "agree" if len(found) == len(wanted) and all(same_sound(a, b) for a, b in zip(found, wanted)) else "differ"


def table_of(accent, locale, dictionary, rows, said, sources):
    cmu, brit, wiktionary, (described, weak) = sources
    column = "UGA".index(accent)
    first = {"U": cmu, "G": brit}.get(accent, {})
    lines, counts = [], Counter()
    for word, context, use in rows:
        text = word if context == "-" else context
        line = said[text][column]
        notes = []
        if context == "-":
            actual, after = line, None
        else:
            actual, after = part_of(line, context, word)
        if actual is None:
            lines.append("\t".join([word, context, "", line, "-", "-", "-", "in: text to phones; the words of the sentence could not be told apart", "unresolved"]))
            counts["unresolved"] += 1
            continue
        compared = actual
        # A linking r belongs to the join, not to the word: far away, with the r the word alone lacks
        if accent in "GA" and after and compared.endswith("ɹ") and after.lstrip("ˈˌ")[:1] in VOWEL_START:
            compared = compared[:-1]
            notes.append("linking r before the next word's vowel")
        if "ɾ" in actual:
            notes.append("ɾ for t or d between vowels")
        if "ʔ" in actual:
            notes.append("ʔ for t before a consonant")
        single_word = " " not in word
        verdicts, expected, others = [], [], []
        # A word that its sentence leaves without a stress is in a weak form, and the dictionaries
        # do not list every weak form: one that has only other forms is not counted against it
        weak_form = context != "-" and "ˈ" not in actual
        unlisted = False
        # 1: the accent's dictionary
        forms = first.get(word, []) if single_word else []
        if forms:
            verdict = judge(compared, forms, accent)
            if weak_form and verdict != "agree":
                cell_1, unlisted = f"{dictionary} has no such weak form", True
                others.append(" ~ ".join(forms))
            else:
                verdicts.append(verdict)
                cell_1 = f"{dictionary} {verdict}"
                (expected if verdict == "agree" else others).append(" ~ ".join(forms))
        else:
            cell_1 = "-"
        # 2: Wiktionary, by the use where the row names one and Wiktionary tells the uses apart
        found = wiktionary.get(word, {}).get(accent, []) if single_word else []
        wanted_pos, _, wanted_etymology = use.partition("/")
        if wanted_pos in USES:
            of_use = [row for row in found if row[0] == wanted_pos and (not wanted_etymology or row[1] == wanted_etymology)]
            # Where Wiktionary has the use only for another accent, it tells nothing here
            found = of_use if of_use or any(row[0] == wanted_pos for row in found) else found
        forms = list(dict.fromkeys(form for _, _, form, _ in found))
        if forms:
            verdict = judge(compared, forms, accent)
            # A row that names no variety of English is every accent's: for the Australian one,
            # which has no dictionary here, it is read through the correspondences of the sets,
            # and the cell says that it is not a statement about the accent itself
            named = any(row[3] for row in found if verdict != "agree" or judge(compared, [row[2]], accent) == "agree")
            source = "Wiktionary" if named else "Wiktionary (no accent named)"
            if weak_form and verdict != "agree":
                cell_2, unlisted = f"{source} has no such weak form", True
                others.append(" ~ ".join(forms))
            else:
                verdicts.append(verdict)
                cell_2 = f"{source} {verdict}"
                (expected if verdict == "agree" else others).append(" ~ ".join(forms))
        else:
            cell_2 = "-"
        # 3: a description's word list
        if single_word and word in described[accent] and context == "-":
            vowel, where = described[accent][word]
            verdict = described_verdict(compared, vowel, accent)
            verdicts.append(verdict)
            cell_3 = f"{where}: {vowel}, {verdict}"
            if verdict != "agree":
                others.append(vowel)
        elif single_word and word in weak[accent] and weak_form:
            forms, where = weak[accent][word]
            verdict = judge(compared, forms, accent)
            verdicts.append(verdict)
            cell_3 = f"{where}: {' '.join(forms)}, {verdict}"
            if verdict != "agree":
                others.append(" ~ ".join(forms))
        else:
            cell_3 = "-"
        agree = verdicts.count("agree")
        if any(verdict in ("stress", "differ") for verdict in verdicts):
            status = "unresolved"
        elif agree >= 2:
            status = "verified"
        elif agree == 1:
            status = "single"
        elif verdicts or unlisted:
            status = "unresolved"
        else:
            status = "predicted"
        if others:
            notes.insert(0, "also " + " ~ ".join(others))
        if status == "unresolved":
            # Where the engine's trace and a source part: a sound (text to phones), the stress alone
            # (stress assignment), or a weak form or vowel no source confirms. What the audio makes of
            # the trace (acoustic realization) is for a listener, not for this table.
            if "differ" in verdicts:
                kind = "in: text to phones"
            elif "stress" in verdicts:
                kind = "in: stress assignment"
            elif unlisted:
                kind = "in: weak form"
            else:
                kind = "in: weak vowel"
            notes.insert(0, kind)
        counts[status] += 1
        if status in ("verified", "single") and "(no accent named) agree" in cell_2:
            counts[f"{status}, by a Wiktionary row that names no accent"] += 1
        lines.append("\t".join([word, context, " ~ ".join(expected), actual, cell_1, cell_2, cell_3, "; ".join(notes), status]))
    header = (
        f"# How {locale} says the words of words.tsv, described.tsv and frequent.txt, "
        "beside its sources. Written by tools/english/verify.py: do not edit.\n"
        "# word\tcontext\texpected\tactual\tsource 1\tsource 2\tsource 3\tvariants\tstatus\n"
    )
    return header + "\n".join(lines) + "\n", counts


def main():
    parser = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    parser.add_argument("sources", type=Path)
    parser.add_argument("--engine", type=Path, required=True)
    parser.add_argument("--check", action="store_true", help="fail if a table would change")
    args = parser.parse_args()

    cmu = read_cmudict(args.sources / SOURCE_FILES["cmudict"])
    brit = read_britfone(args.sources / SOURCE_FILES["britfone"])
    rows, seen, descriptions, frequent = read_rows()
    described = descriptions[0]
    for accent in "UGA":
        for word in described[accent]:
            if word not in seen:
                rows.append((word, "-", "-"))
                seen.add(word)
    for word in frequent:
        if word not in seen:
            rows.append((word, "-", "-"))
            seen.add(word)

    extract = args.sources / WIKTIONARY_FILE
    digest = hashlib.sha256(extract.read_bytes()).hexdigest()
    if digest != WIKTIONARY_HASH:
        sys.exit(f"{extract}: sha256 {digest}, the tables were made from {WIKTIONARY_HASH}")
    wiktionary = read_wiktionary(extract, {word for word, _, _ in rows})

    texts = list(dict.fromkeys(word if context == "-" else context for word, context, _ in rows))
    done = subprocess.run([str(args.engine), "--texts"], input="\n".join(texts) + "\n", capture_output=True, text=True, check=True)
    said = {}
    for line in done.stdout.splitlines():
        fields = line.split("\t")
        said[fields[0]] = (fields[1:4] + ["", "", ""])[:3]
    missing = [text for text in texts if text not in said]
    if missing:
        sys.exit(f"the engine did not answer for {missing[:5]}")

    stale = []
    report = {}
    statuses = ("verified", "single", "unresolved", "predicted")
    for accent, name, locale, dictionary in ACCENTS:
        text, counts = table_of(accent, locale, dictionary, rows, said, (cmu, brit, wiktionary, descriptions))
        path = TABLES / f"{name}.tsv"
        if args.check:
            if not path.exists() or path.read_text(encoding="utf-8") != text:
                stale.append(path.name)
        else:
            path.write_text(text, encoding="utf-8")
        total = sum(counts[status] for status in statuses)
        report[locale] = {"rows": total, **{key: counts[key] for key in sorted(counts, key=lambda key: (key.split(",")[0] not in statuses or statuses.index(key.split(",")[0]), key))}}
        print(f"{name}: {total} rows: " + ", ".join(f"{status} {counts[status]}" for status in statuses))
    summary = json.dumps(report, ensure_ascii=False, indent=1) + "\n"
    path = TABLES / "summary.json"
    if args.check:
        if not path.exists() or path.read_text(encoding="utf-8") != summary:
            stale.append(path.name)
    else:
        path.write_text(summary, encoding="utf-8")
    if stale:
        sys.exit(f"not what the engine and the sources give: {', '.join(stale)}")


if __name__ == "__main__":
    main()

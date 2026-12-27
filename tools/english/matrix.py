#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
matrix.py - The pronunciation coverage matrix of each English accent.

What running English attests, and how much of it the verification tables
cover (`verification/en_us.tsv`, `en_gb.tsv`, `en_au.tsv`):

    letters      the names of A to Z, as the engine says them
    graphemes    letters and spellings of two or more letters in words
    phones       every phone of the accent, in stressed and unstressed syllables
    contrasts    pairs of phones, and a minimal pair for each where there is one
    clusters     the consonants a word begins and ends with
    pairs        two phones side by side, tagged by the boundary between them
                 (inside a syllable, between syllables, between words) and by
                 the stress of their syllables (S a stressed one, U none)
    triples      three phones side by side, tagged the same way

"Attested" is what the engine makes of running text: the nine held-out pages
of `coverage.py` (they are downloaded, not checked in). "Covered" is what the
engine makes of a row whose pronunciation two sources confirm (verified) or
one has (single). Nothing is attested that the text does not have, and a
context that English does not allow is never listed: a gap is something the
text has and no confirmed row does. Neither column is a listener's judgement.

    python3 -I tools/english/matrix.py HELDOUT --engine target/release/examples/english_phones

writes `reports/matrix.json` (the counts, the contrasts and their pairs) and
`reports/matrix_gaps.tsv` (the attested pairs and triples no confirmed row
has, most frequent first, by accent).
"""
import json
import re
import subprocess
import sys
from collections import Counter, defaultdict
from pathlib import Path

HERE = Path(__file__).resolve().parent
REPORTS = HERE / "reports"
TABLES = HERE / "verification"
ACCENTS = [("en-US", "en_us"), ("en-GB", "en_gb"), ("en-AU", "en_au")]

# The symbols of the engine's trace (`phones::name()`, `acoustics.rs`), longest first
VOWELS = [
    "æɪ", "æɔ", "aɪ", "aʊ", "ɐː", "ɑː", "ɑe", "eː", "eɪ", "əʉ", "əʊ", "ɛː", "ɜː", "iː", "ɪə", "oː", "oɪ", "oʊ",
    "ɔː", "ɔɪ", "uː", "ʉː", "ʊə", "a", "æ", "ɐ", "ɑ", "ɒ", "e", "ə", "ɛ", "ɚ", "ɝ", "i", "ɪ", "ɔ", "u", "ʊ", "ʌ",
]  # fmt: skip
CONSONANTS = ["tʃ", "dʒ", "p", "b", "t", "d", "k", "ɡ", "f", "v", "θ", "ð", "s", "z", "ʃ", "ʒ", "h", "m", "n", "ŋ", "l", "ɹ", "w", "j", "ɾ", "ʔ"]
SYMBOLS = sorted(VOWELS + CONSONANTS, key=len, reverse=True)
SYLLABIC = "̩"
GRAPHEMES = list("abcdefghijklmnopqrstuvwxyz") + [
    "th", "sh", "ch", "tch", "ph", "gh", "ng", "nk", "ck", "wh", "wr", "kn", "gn", "qu", "dg", "ough", "augh", "igh",
    "ee", "ea", "ei", "ie", "ey", "ai", "ay", "oa", "oo", "ou", "ow", "oi", "oy", "au", "aw", "ew", "eu", "ue", "ui",
    "ar", "er", "ir", "or", "ur", "air", "ear", "eer", "ore", "our", "ure", "tion", "sion", "cian", "ous", "le", "mb",
]  # fmt: skip
# Consonant pairs told apart by one feature, which a listener confuses first
CONSONANT_CONTRASTS = [
    ("p", "b"), ("t", "d"), ("k", "ɡ"), ("f", "v"), ("θ", "ð"), ("s", "z"), ("ʃ", "ʒ"), ("tʃ", "dʒ"), ("θ", "f"),
    ("ð", "d"), ("θ", "s"), ("s", "ʃ"), ("tʃ", "ʃ"), ("v", "w"), ("v", "b"), ("l", "ɹ"), ("w", "ɹ"), ("m", "n"),
    ("n", "ŋ"), ("h", ""), ("j", ""), ("p", "t"), ("t", "k"), ("b", "d"), ("d", "ɡ"),
]  # fmt: skip


def phones_of(trace):
    """A trace as words of syllables of (phone, stress): stress 1, 2 or 0."""
    words = []
    for word in trace.split(" "):
        if not word or word in ("|", "‖"):
            if words and words[-1] != "PAUSE":
                words.append("PAUSE")
            continue
        syllables = []
        for syllable in word.split("."):
            stress = 1 if "ˈ" in syllable else 2 if "ˌ" in syllable else 0
            text = syllable.replace("ˈ", "").replace("ˌ", "")
            phones, i = [], 0
            while i < len(text):
                if text[i] == SYLLABIC:
                    if phones:
                        phones[-1] += SYLLABIC
                    i += 1
                    continue
                symbol = next((s for s in SYMBOLS if text.startswith(s, i)), None)
                if symbol is None:
                    i += 1
                    continue
                phones.append(symbol)
                i += len(symbol)
            syllables.append([(p, stress) for p in phones])
        words.append(syllables)
    return words


def is_vowel(phone):
    return phone in VOWELS or phone.endswith(SYLLABIC)


def stream(words):
    """The phones of a trace in order, each with the boundary before it: '' (inside a syllable), '.'
    (between syllables), '#' (between words), or None after a pause."""
    out, boundary = [], None
    for word in words:
        if word == "PAUSE":
            boundary = None
            continue
        for k, syllable in enumerate(word):
            for m, (phone, stress) in enumerate(syllable):
                before = boundary if (k == 0 and m == 0) else ("." if m == 0 else "")
                out.append((phone, "S" if stress else "U", before))
        boundary = "#"
    return out


def contexts(words):
    pairs, triples = Counter(), Counter()
    run = []
    for item in stream(words) + [(None, None, None)]:
        if item[0] is None or item[2] is None:
            for n in range(len(run) - 1):
                (a, sa, _), (b, sb, bound) = run[n], run[n + 1]
                pairs[(a, b, bound or "", sa + sb)] += 1
            for n in range(len(run) - 2):
                (a, sa, _), (b, sb, b1), (c, sc, b2) = run[n], run[n + 1], run[n + 2]
                triples[(a, b, c, (b1 or "") + "|" + (b2 or ""), sa + sb + sc)] += 1
            run = [item] if item[0] is not None else []
        else:
            run.append(item)
    return pairs, triples


def clusters(words):
    onsets, codas = Counter(), Counter()
    for word in words:
        if word == "PAUSE":
            continue
        flat = [p for syllable in word for p, _ in syllable]
        vowels = [k for k, p in enumerate(flat) if is_vowel(p)]
        if not vowels:
            continue
        onsets[" ".join(flat[: vowels[0]])] += 1
        codas[" ".join(flat[vowels[-1] + 1 :])] += 1
    return onsets, codas


def read_rows(locale):
    rows = []
    for line in (TABLES / f"{locale}.tsv").read_text(encoding="utf-8").splitlines():
        if line.startswith("#"):
            continue
        f = line.split("\t")
        if len(f) == 9:
            rows.append(f)
    return rows


def main():
    args = sys.argv[1:]
    if len(args) != 3 or args[1] != "--engine":
        sys.exit(__doc__)
    folder, engine = Path(args[0]), args[2]
    lines = []
    for page in sorted(folder.glob("*.txt")):
        for paragraph in page.read_text(encoding="utf-8").splitlines():
            for sentence in re.split(r"(?<=[.!?])\s+", paragraph.strip()):
                if len(sentence) > 3 and not sentence.startswith("="):
                    lines.append(sentence.replace("\t", " "))
    letters = " ".join("ABCDEFGHIJKLMNOPQRSTUVWXYZ")
    answer = subprocess.run([engine, "--texts"], input="\n".join([letters] + lines) + "\n", capture_output=True, text=True, check=True)
    said = [line.split("\t") for line in answer.stdout.splitlines()]
    letter_row, said = said[0], said[1:]
    # The words of the text one by one, for their minimal pairs
    types = sorted({w.lower() for line in lines for w in re.findall(r"[A-Za-z]+", line)})
    answer = subprocess.run([engine, "--texts"], input="\n".join(types) + "\n", capture_output=True, text=True, check=True)
    alone = [line.split("\t") for line in answer.stdout.splitlines()]

    report, gaps = {}, []
    for column, (locale, name) in enumerate(ACCENTS, start=1):
        text_words = []
        spelled = Counter()
        for row in said:
            text_words.extend(phones_of(row[column]))
            for word in re.findall(r"[a-z]+", row[0].lower()):
                spelled[word] += 1
        pairs, triples = contexts(text_words)
        onsets, codas = clusters(text_words)
        phone_count = Counter((p, "S" if s else "U") for w in text_words if w != "PAUSE" for syl in w for p, s in syl)

        rows = read_rows(name)
        confirmed = [r for r in rows if r[8] in ("verified", "single")]
        verified = [r for r in rows if r[8] == "verified"]
        c_pairs, c_triples, c_onsets, c_codas, c_phones = Counter(), Counter(), Counter(), Counter(), Counter()
        v_pairs = Counter()
        for r in confirmed:
            words = phones_of(r[3])
            p, t = contexts(words)
            c_pairs.update(p)
            c_triples.update(t)
            o, c = clusters(words)
            c_onsets.update(o)
            c_codas.update(c)
            c_phones.update((ph, "S" if s else "U") for w in words if w != "PAUSE" for syl in w for ph, s in syl)
            if r[8] == "verified":
                v_pairs.update(p)

        def cover(attested, covered):
            types = len(attested)
            hit = [k for k in attested if k in covered]
            tokens = sum(attested.values())
            return {
                "attested": types,
                "covered": len(hit),
                "share of kinds": round(len(hit) / types, 4) if types else None,
                "share of running text": round(sum(attested[k] for k in hit) / tokens, 4) if tokens else None,
            }

        # Minimal pairs among the words of the confirmed rows, and among the words of the text
        def minimal_pairs(words_and_phones):
            slots = defaultdict(list)
            for word, flat in words_and_phones:
                for k in range(len(flat)):
                    slots[tuple(flat[:k]) + ("_",) + tuple(flat[k + 1 :])].append((flat[k], word))
                    slots[tuple(flat[:k]) + ("_", flat[k]) + tuple(flat[k + 1 :])].append(("", word))
                for k in range(len(flat) + 1):
                    slots[tuple(flat[:k]) + ("_",) + tuple(flat[k:])].append(("", word))
            found = {}
            for members in slots.values():
                by_phone = {}
                for phone, word in members:
                    by_phone.setdefault(phone, word)
                for a in by_phone:
                    for b in by_phone:
                        if a < b and (a, b) not in found and by_phone[a] != by_phone[b]:
                            found[(a, b)] = (by_phone[a], by_phone[b])
            return found

        def flat_of(trace):
            return [p for w in phones_of(trace) if w != "PAUSE" for syl in w for p, _ in syl]

        confirmed_words = [(r[0], flat_of(r[3])) for r in confirmed if r[1] == "-" and " " not in r[0]]
        text_types = [(row[0], flat_of(row[column])) for row in alone if " " not in row[column].strip()]
        pairs_confirmed = minimal_pairs(confirmed_words)
        pairs_text = minimal_pairs(text_types)
        # The vowels that carry stress: the weak ones (ə, ɚ, the i of happY) stand where no stressed
        # vowel does, and have no minimal pair with one
        vowels_here = sorted(
            {p for (p, stress), n in phone_count.items() if stress == "S" and p in VOWELS and p not in ("ə", "ɚ", "i") and n >= 5}
        )
        contrast_list = [(a, b) for k, a in enumerate(vowels_here) for b in vowels_here[k + 1 :]] + CONSONANT_CONTRASTS
        contrasts = []
        for a, b in contrast_list:
            key = tuple(sorted((a, b)))
            row = {"contrast": f"{a or '∅'}:{b or '∅'}"}
            if key in pairs_confirmed:
                row["confirmed pair"] = " / ".join(pairs_confirmed[key])
            elif key in pairs_text:
                row["text pair (not confirmed)"] = " / ".join(pairs_text[key])
            else:
                row["gap"] = "no minimal pair in the rows or the text"
            contrasts.append(row)

        graphemes = []
        confirmed_spellings = {r[0].lower() for r in confirmed if r[1] == "-"}
        for g in GRAPHEMES:
            in_text = sum(n for w, n in spelled.items() if g in w)
            in_rows = sum(1 for w in confirmed_spellings if g in w)
            graphemes.append({"grapheme": g, "words of the text": in_text, "confirmed words": in_rows})

        report[locale] = {
            "letters": letter_row[column],
            "phones": {
                f"{p} ({s})": {"text": n, "confirmed rows": c_phones[(p, s)]}
                for (p, s), n in sorted(phone_count.items(), key=lambda item: -item[1])
            },
            "phones without a confirmed row": sorted(f"{p} ({s})" for (p, s) in phone_count if (p, s) not in c_phones),
            "graphemes": graphemes,
            "contrasts": contrasts,
            "contrasts without a confirmed minimal pair": sum(1 for c in contrasts if "confirmed pair" not in c),
            "onsets": cover(onsets, c_onsets),
            "codas": cover(codas, c_codas),
            "onsets without a confirmed row": [k for k, _ in onsets.most_common() if k not in c_onsets][:40],
            "codas without a confirmed row": [k for k, _ in codas.most_common() if k not in c_codas][:40],
            "pairs": cover(pairs, c_pairs),
            "pairs, verified rows alone": cover(pairs, v_pairs),
            "triples": cover(triples, c_triples),
            "pairs by boundary": {
                name_: cover(Counter({k: n for k, n in pairs.items() if k[2] == b}), c_pairs)
                for b, name_ in (("", "inside a syllable"), (".", "between syllables"), ("#", "between words"))
            },
        }
        for kind, attested, covered in (("pair", pairs, c_pairs), ("triple", triples, c_triples)):
            for key, n in attested.most_common():
                if key not in covered:
                    gaps.append((locale, kind, " ".join(x if x else "∅" for x in key[:-2]), key[-2], key[-1], n))
        r = report[locale]
        print(
            f"{locale}: phones {len(phone_count) - len(r['phones without a confirmed row'])} of {len(phone_count)}; "
            f"contrasts with a confirmed pair {len(contrasts) - r['contrasts without a confirmed minimal pair']} of {len(contrasts)}; "
            f"onsets {r['onsets']['covered']}/{r['onsets']['attested']}, codas {r['codas']['covered']}/{r['codas']['attested']}; "
            f"pairs {r['pairs']['covered']}/{r['pairs']['attested']} ({r['pairs']['share of running text']:.1%} of the text), "
            f"triples {r['triples']['covered']}/{r['triples']['attested']} ({r['triples']['share of running text']:.1%})"
        )
    report["source of the attested contexts"] = "the nine held-out pages of coverage.py, read by the engine"
    (REPORTS / "matrix.json").write_text(json.dumps(report, ensure_ascii=False, indent=1) + "\n", encoding="utf-8")
    with open(REPORTS / "matrix_gaps.tsv", "w", encoding="utf-8") as out:
        out.write("# Contexts the held-out text has and no verified or single-source row does, most frequent first\n")
        out.write("# boundary: '' inside a syllable, '.' between syllables, '#' between words; stress S or U per phone\n")
        out.write("locale\tkind\tphones\tboundary\tstress\ttimes in the text\n")
        kept = Counter()
        for row in gaps:
            if kept[(row[0], row[1])] < 300:
                kept[(row[0], row[1])] += 1
                out.write("\t".join(str(x) for x in row) + "\n")


if __name__ == "__main__":
    main()

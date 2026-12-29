#!/usr/bin/env python3
"""The ekavian and ikavian spellings of ijekavian words, for tables/jat.txt.

The accents of Croatian, Serbian and Bosnian are one set (ISSUES.md I-199),
and most of what the lexicon and the rules know is spelled with ije and je
(mlijeko, promijeniti). The front end reads mleko and mliko as that word, by
the table this script writes into languages/hr, sr and bs.

    python tools/formant/jat_words.py <hrLex_v1.3.gz> <srLex_v1.3.gz> [--report FILE]

hrLex 1.3 and srLex 1.3 (Ljubešić; CLARIN.SI 11356/1232 and 11356/1233, CC
BY-SA 4.0): every form with its lemma, its grammatical tag and its frequency
in hrWaC and srWaC. About 40 seconds.

An ekavian form is taken when its lemma is the ekavian spelling of the
ijekavian form's lemma, with the same grammar, and when it is that word more
often than any other so spelled (vesti: vijesti; not veće: vijeće, nor nema).
Croatian writes no ekavian, so a spelling it uses more than the ijekavian one is
another word (selo is no sijelo, a test no tijesto).
An ikavian form is taken when neither lexicon has another word so spelled (not
bili, mira, pisma) and it is not in NOT_IKAVIAN; those of IKAVIAN are added.

A row of the table is the word with its jats marked, in the list notation of
the lexicon (stem|ending|ending), after e (ekavian), i (ikavian) or b (both):

    Y  ije  e  i      svYt     svijet, svet, svit
    E  je   e  i      mEsto    mjesto, mesto, misto
    O  io   eo io     vidO     vidio, video
    J  ij   ej ij     smJati   smijati, smejati
"""

import argparse
import gzip
import itertools
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
TABLES = [ROOT / "src/common/languages" / code / "tables/jat.txt" for code in ("hr", "sr", "bs")]

LETTERS = set("abcčćdđefghijklmnoprsštuvzž")
CONSONANTS = "bcčćdđfghjklmnprsštvzž"
JAT = re.compile(rf"ije(?=[{CONSONANTS}])|(?<=[bcčdfghklmnprsštvzž])je|io$|ij(?=[aeou])")
MARKS = {"ije": "Y", "je": "E", "io": "O", "ij": "J"}
EKAVIAN = {"Y": "e", "E": "e", "O": "eo", "J": "ej"}
IKAVIAN_SOUNDS = {"Y": "i", "E": "i", "O": "io", "J": "ij"}
IJEKAVIAN = {"Y": "ije", "E": "je", "O": "io", "J": "ij"}

# A form used fewer times than this in srWaC (hrWaC for the ikavian) is left out
EKAVIAN_USED = 5
IKAVIAN_USED = 300

# Ekavian spellings that are another word although the count says otherwise:
# prored, the space between lines, lepak, the glue, the imperative and the noun
# of zamena in one, prevara, which Croatian has beside prijevara with an accent of
# its own, and mesni, of meat, beside mjesni
NOT_EKAVIAN = set(
    """
    proredi prorede lepka zameni reko prevara prevare prevari prevaru prevarom
    mesni mesna mesno mesne mesnu mesnog mesnoga mesnom mesnome mesnomu mesnoj mesnih mesnim mesnima
    """.split()
)
# No jat in these: premijer is no premer
NO_JAT = ("premijer", "rivijer", "garderobijer", "orijent")
# ... and that are this word although the count says another (svetlo the light,
# odela the suits, not a department), or the lexicon has a wrong lemma
EKAVIAN_ANYWAY = {
    "svetlo": "svEtlo", "odela": "odYla", "odelom": "odYlom", "reka": "rYka",
    "rešen": "rYšen", "rešeno": "rYšeno", "rešena": "rYšena", "rešeni": "rYšeni", "rešene": "rYšene",
    "rešenog": "rYšenog", "rešenih": "rYšenih", "rešenim": "rYšenim", "rešenu": "rYšenu",
}
# Ikavian spellings that are another word, a name or an English one (big, live,
# Lisa, Vinci), which the lexicons do not show: every one of up to five letters
# was read on 26 December 2026, and the longer ones that are common words
NOT_IKAVIAN = set(
    """
    razumim razumiš razumimo razumite big biga bigom bigu korin kris krisa lis lisa lisu live niga nige nigom nigu
    nim nima nime nimi nimih nimim nimo nimog nizi pini piniš plini posio prike priki priko ovis ovisa ovisu ovisom
    sića siću sićom siča siče siči sičom siču stig trim trimu unit vinci vinča otira priboj
    """.split()
)
# Ikavian words that the lexicons have as a rare form of another (tilo as til,
# lipši as lipsati), in the marks of the table; not those with a common meaning
# of their own (rika, the roar, svita, the entourage, viri, peeks)
IKAVIAN = """
    svYt svYtu svYtom rYči cYna cYne cYnu cYnom tYlo tYla tYlu tYlom lYpo lEpši lEpše vErna vErni
    vErski vErske vErskih vEčno volEti volEla volElo volEli volEle doživEti doživEla doživEli kolEna stYna stYne
    odEći
""".split()


def read(path):
    """form -> {lemma: [frequency, {tag}]}"""
    forms = {}
    with gzip.open(path, "rt", encoding="utf-8") as lines:
        for line in lines:
            form, lemma, tag, _, _, _, frequency, _ = line.split("\t")
            if len(form) < 2 or not LETTERS.issuperset(form):
                continue
            entry = forms.setdefault(form, {}).setdefault(lemma, [0, set()])
            entry[0] += int(frequency)
            entry[1].add(tag[:4])
    return forms


def spell(marked, sounds):
    return "".join(sounds.get(c, c) for c in marked)


def marked(word, kinds):
    """Every way to mark one jat or more of the word"""
    spots = [m for m in JAT.finditer(word) if m.group() in kinds]
    for count in range(1, len(spots) + 1):
        for chosen in itertools.combinations(spots, count):
            result = word
            for spot in reversed(chosen):
                result = result[: spot.start()] + MARKS[spot.group()] + result[spot.end() :]
            yield result


class Twins:
    def __init__(self, sounds, kinds):
        self.sounds, self.kinds, self.known = sounds, kinds, {}

    def __call__(self, lemma):
        if lemma not in self.known:
            self.known[lemma] = {spell(m, self.sounds) for m in marked(lemma, self.kinds)}
        return self.known[lemma]


def ekavian(croatian, serbian):
    """ekavian form -> marked form, the ambiguous ones for the report, and
    every marked form that has an ekavian twin"""
    twins = Twins(EKAVIAN, MARKS)
    found = {}
    for form, readings in croatian.items():
        if ("j" not in form and not form.endswith("io")) or form.startswith(NO_JAT):
            continue
        for mark in marked(form, MARKS):
            spelled = spell(mark, EKAVIAN)
            for lemma, (count, tags) in readings.items():
                for other, (used, other_tags) in serbian.get(spelled, {}).items():
                    if other in twins(lemma) and tags & other_tags:
                        entry = found.setdefault(spelled, {}).setdefault(mark, [0, 0, set()])
                        entry[0] += used
                        entry[1] += count
                        entry[2].add(other)
    # The lemmas with a jat, whichever form they were found by (mesečni)
    lemmas = {l for readings in croatian.values() for l in readings if "j" in l}
    with_jat = {t for l in lemmas for t in twins(l)}
    table, ambiguous = {}, []
    for spelled, marks in found.items():
        lemmas = set().union(*(entry[2] for entry in marks.values()))
        own = others = 0
        for lemma, (used, _) in serbian[spelled].items():
            if lemma in lemmas or (lemma in with_jat and lemma[:3] == spelled[:3]):
                own += used
            else:
                others += used
        best = max(marks, key=lambda m: marks[m][:2])
        written = sum(count for count, _ in croatian.get(spelled, {}).values())
        if written > sum(count for count, _ in croatian[spell(best, IJEKAVIAN)].values()):
            others += own + 1
        if others * 20 > own or len(marks) > 1:
            spellings = sorted(marks, key=lambda m: marks[m][:2], reverse=True)
            ambiguous.append((own + others, spelled, "/".join(spell(m, IJEKAVIAN) for m in spellings), own, others))
        if own >= max(others, EKAVIAN_USED) and spelled not in NOT_EKAVIAN:
            table[spelled] = best
    table.update(EKAVIAN_ANYWAY)
    return table, sorted(ambiguous, reverse=True), {mark for marks in found.values() for mark in marks}


def ikavian(croatian, serbian, jats):
    """ikavian form -> marked form, of the marked forms an ekavian one bears out"""
    table = {}
    # (sorted: of two marked forms used equally often the first is taken, and a set has
    # another order in every run)
    for mark in sorted(jats):
        if "Y" not in mark and "E" not in mark:
            continue
        used = sum(count for count, _ in croatian[spell(mark, IJEKAVIAN)].values())
        spelled = spell(mark, IKAVIAN_SOUNDS)
        others = sum(c for lexicon in (croatian, serbian) for c, _ in lexicon.get(spelled, {}).values())
        if used >= IKAVIAN_USED and others * 500 <= used and spelled not in NOT_IKAVIAN:
            if table.get(spelled, ("", 0))[1] < used:
                table[spelled] = (mark, used)
    table = {spelled: mark for spelled, (mark, _) in table.items()}
    table.update((spell(mark, IKAVIAN_SOUNDS), mark) for mark in IKAVIAN)
    return table


def rows(words):
    """The marked words as stem|ending|ending, the stem up to the last mark"""
    groups = {}
    for word in words:
        stem = max(word.rfind(c) for c in "YEOJ") + 1
        groups.setdefault(word[:stem], set()).add(word[stem:])
    for stem, endings in sorted(groups.items()):
        yield stem if endings == {""} else "|".join([stem, *sorted(endings)])


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("hrlex", type=Path)
    parser.add_argument("srlex", type=Path)
    parser.add_argument("--report", type=Path, help="the spellings that are two words, the commonest first")
    options = parser.parse_args()
    croatian, serbian = read(options.hrlex), read(options.srlex)
    east, ambiguous, jats = ekavian(croatian, serbian)
    west = ikavian(croatian, serbian, jats)
    # A marked word in both tables is one row
    both = set(east.values()) & set(west.values())
    both = {m for m in both if east.get(spell(m, EKAVIAN)) == m and west.get(spell(m, IKAVIAN_SOUNDS)) == m}
    lines = [f"b {row}" for row in rows(both)]
    lines += [f"e {row}" for row in rows(set(east.values()) - both)]
    lines += [f"i {row}" for row in rows(set(west.values()) - both)]
    text = "\n".join(lines) + "\n"
    for path in TABLES:
        path.write_text(text, encoding="utf-8", newline="\n")
    print(f"{len(east)} ekavian and {len(west)} ikavian spellings, {len(lines)} rows, {len(text.encode())} bytes")
    if options.report:
        with options.report.open("w", encoding="utf-8", newline="\n") as out:
            for total, spelled, form, own, others in ambiguous:
                out.write(f"{spelled}\t{form}\t{own}\t{others}\n")


if __name__ == "__main__":
    main()

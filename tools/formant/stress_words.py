#!/usr/bin/env python3
"""The stressed syllable of common words, for tables/stress.txt (ISSUES.md I-201).

Stress in Croatian, Serbian and Bosnian is lexical. What the hand-written lexicon
does not know was left to the rules for endings and then to the first syllable,
which is right for most short words and wrong for most long ones (repùblika,
zakonodávstvo). This script takes the stress of such words from recorded speech
and from open dictionaries, and writes the ones the engine has otherwise into
languages/hr, sr and bs, which share one set of accents (I-199).

    python tools/formant/stress_words.py count <sources>
    python tools/formant/stress_words.py write <sources>
    python tools/formant/stress_words.py check <sources>

count  reads the recordings and the two lexicons once (a minute) and keeps what the
       other steps need in stress_counts.tsv and stress_forms.tsv
write  empties the tables, builds the engine, asks it for every word, writes the
       words it has otherwise and builds again; then what check does
check  lists the commonest words the engine still has otherwise. Run it after every
       change of the accents: a word on the list is a candidate for a correction,
       not an error by itself

The sources, in one folder outside the repository:

- ParlaSpeech-RS and -HR 3.0 (CLARIN.SI, hdl 11356/1833, CC BY-SA 4.0), the
  vertical files: the stressed syllable of every word in recorded sessions of the
  Serbian and the Croatian parliament. Only counts are kept, no speaker
- hrLex and srLex 1.3 (CLARIN.SI, CC BY-SA 4.0): the forms of a word and their use
- the Serbo-Croatian entries of the English Wiktionary as JSON lines
  (kaikki.org, CC BY-SA 4.0): syllable, length and tone
- skolski/: pages of Školski rječnik hrvatskoga jezika (rjecnik.hr), one text file
  a word, looked up a word at a time; without them the other sources decide
- for a verb that is not there, the answer of Hrvatski jezični portal, where
  verb_accents.py has kept one

The order: what nearly every speaker of both countries says (the maintainer,
27 December 2026: parlamènt, korèktno), Školski rječnik, Wiktionary, the
speakers of one country. Written by hand stays above all of it, and a verb's forms
follow the dictionaries (26 December 2026).
"""

import argparse
import collections
import gzip
import hashlib
import json
import re
import subprocess
import sys
import unicodedata
import urllib.parse
from concurrent.futures import ProcessPoolExecutor, ThreadPoolExecutor
from pathlib import Path

from verb_accents import analyse

ROOT = Path(__file__).resolve().parents[2]
TABLES = [ROOT / "src/common/languages" / code / "tables/stress.txt" for code in ("hr", "sr", "bs")]
OPEN = "kaikki-SerboCroatian.jsonl"
SPEECH = {"RS": "ParlaSpeech-RS.v3.0.vert.gz", "HR": "ParlaSpeech-HR.v3.0.vert.gz"}
LEXICONS = ("hrLex_v1.3.gz", "srLex_v1.3.gz")
COUNTS, FORMS = "stress_counts.tsv", "stress_forms.tsv"
PORTAL = Path.home() / ".cache/laprdus-hjp"  # the answers verb_accents.py keeps
WRITTEN = 100  # a word used fewer times in the two web corpora is left out
WORD = re.compile(r"[a-zčćđšž]{2,}")
JAT = re.compile("ije(?=[bcčćdđfghjklmnprsštvzž])|(?<=[bcčdfgklmnprstvz])je(?=[bcčćdđfghjklmnprsštvzž])")


def count_country(path):
    """(form, part of speech) -> {stressed syllable from 1: [tokens, speakers]}"""
    counts, speakers, speaker = {}, {}, None
    with gzip.open(path, "rt", encoding="utf-8") as lines:
        for line in lines:
            if line[0] == "<":
                if line.startswith("<speech"):
                    name = re.search(r'speaker_id="([^"]*)"', line)
                    speaker = speakers.setdefault(name[1] if name else "", len(speakers))
                continue
            row = line.rstrip("\n").split("\t")
            if len(row) < 9 or not row[8].isdigit():
                continue
            form = row[0].lower()
            if not WORD.fullmatch(form):
                continue
            seen = counts.setdefault((form, row[4]), {}).setdefault(int(row[8]), [0, set()])
            seen[0] += 1
            seen[1].add(speaker)
    return {key: {at: (n, len(who)) for at, (n, who) in heard.items()} for key, heard in counts.items()}


def forms_of(path):
    """(lemma, class) -> {(form, case): uses}, of the words that have any use.
    The class is N, A, P (pronoun), M (numeral), R (adverb), V, Ap (participle), Ac
    (comparative) or O (any other), the case number and case of a noun (sn, pg)"""
    lemmas = {}
    with gzip.open(path, "rt", encoding="utf-8") as lines:
        for line in lines:
            form, lemma, tag, _, _, _, uses, _ = line.split("\t")
            if not int(uses) or not WORD.fullmatch(form) or not WORD.fullmatch(lemma) or tag.startswith("Np"):
                continue
            kind = tag[0] if tag[0] in "NAPMRV" else "O"
            if tag.startswith("Ap"):
                kind = "Ap"
            elif tag.startswith("Ac") or tag[:3] in ("Agc", "Asc"):
                kind = "Ac"
            elif tag[:3] in ("Ags", "Ass"):
                continue  # the superlative is a rule
            case = tag[3:5] if kind == "N" else ""
            seen = lemmas.setdefault((lemma, kind), collections.Counter())
            seen[form, case] += int(uses)
    return lemmas


def count(sources):
    """Writes the counts of both countries: form, part of speech, then for each
    country syllable:tokens:speakers; no speaker is named. And the forms of the
    words of both lexicons: lemma, class, form:case:uses"""
    with ProcessPoolExecutor(4) as pool:
        heard = pool.map(count_country, [sources / name for name in SPEECH.values()])
        written = pool.map(forms_of, [sources / name for name in LEXICONS])
        heard = dict(zip(SPEECH, heard))
        lemmas = collections.defaultdict(collections.Counter)
        for lexicon in written:
            for lemma, forms in lexicon.items():
                lemmas[lemma].update(forms)
    with open(sources / FORMS, "w", encoding="utf-8", newline="\n") as out:
        for (lemma, kind), forms in sorted(lemmas.items()):
            if sum(forms.values()) >= WRITTEN:
                cells = [f"{form}:{case}:{uses}" for (form, case), uses in sorted(forms.items())]
                out.write("\t".join([lemma, kind, *cells]) + "\n")
    rows = collections.defaultdict(dict)
    for country, counts in heard.items():
        for key, places in counts.items():
            rows[key][country] = " ".join(f"{at}:{n}:{who}" for at, (n, who) in sorted(places.items()))
    with open(sources / COUNTS, "w", encoding="utf-8", newline="\n") as out:
        for (form, part), row in sorted(rows.items()):
            out.write("\t".join([form, part, *(row.get(country, "") for country in SPEECH)]) + "\n")
    print(f"{len(rows)} forms")


def nuclei(word, letters):
    """The nuclei as written, of which the engine takes ije for one: the letters
    of the engine's nuclei, and for each written one the engine's number"""
    written = []
    for k, at in enumerate(letters):
        if word[at - 2 : at + 1] == "ije" and at - 2 not in letters:
            written.append(k)
        written.append(k)
    return written


class Speech:
    """What the recordings have for a form, in the engine's syllables"""

    def __init__(self, sources, engine, twins, countries=("RS", "HR")):
        self.counts = collections.defaultdict(dict)
        with open(sources / COUNTS, encoding="utf-8") as lines:
            for line in lines:
                form, part, *cells = line.rstrip("\n").split("\t")
                row = {}
                for country, cell in zip(SPEECH, cells):
                    if cell and country in countries:
                        row[country] = [tuple(map(int, place.split(":"))) for place in cell.split()]
                if row:
                    self.counts[form][part] = row
        self.engine, self.twins = engine, twins

    def heard(self, form, parts=None):
        """country -> {syllable: [tokens, speakers]} of the form and its ekavian spelling"""
        heard = {}
        for spelled in (form, *self.twins.get(form, ())):
            rows = self.counts.get(spelled, {})
            if spelled not in self.engine or not rows:
                continue
            written = nuclei(spelled, self.engine[spelled].letters)
            for part, row in rows.items():
                if parts and part not in parts:
                    continue
                for country, places in row.items():
                    for at, tokens, speakers in places:
                        if at <= len(written):
                            seen = heard.setdefault(country, {}).setdefault(written[at - 1], [0, 0])
                            seen[0] += tokens
                            seen[1] += speakers
        return heard

    def verdict(self, form, parts=None):
        """The syllable, and how sure: 3 nearly every speaker of both countries,
        or of the only one that uses the word, twenty and more; 2 of one, and many
        of the other; 1 of one, the other being silent; -1 they differ; 0 unknown"""
        clear, share = {}, {}
        heard = self.heard(form, parts)
        speakers = {country: sum(who for _, who in places.values()) for country, places in heard.items()}
        most = max(speakers.values(), default=0)
        for country, places in heard.items():
            tokens = sum(n for n, _ in places.values())
            # A word only the other country uses (poslanik) is not judged by a
            # few who quote it
            if speakers[country] < 3 or (most >= 20 and speakers[country] < min(10, 0.1 * most)):
                continue
            at = max(places, key=lambda k: places[k][0])
            share[country] = {k: n / tokens for k, (n, _) in places.items()}
            if share[country][at] >= 0.8:
                clear[country] = at
        if len(clear) == 2:
            at, other = clear.values()
            return (at, 3) if at == other else (None, -1)
        if not clear:
            return None, 0
        ((country, at),) = clear.items()
        rest = [s for c, s in share.items() if c != country]
        if not rest:
            return at, 3 if speakers[country] >= 20 and share[country][at] >= 0.9 else 1
        return (at, 2) if rest[0].get(at, 0) >= 0.4 else (None, -1)


Reading = collections.namedtuple("Reading", "letters accent source")
Accent = collections.namedtuple("Accent", "at tone long")


def ask(words, helper):
    """How the engine reads the words: {word: Reading}"""
    words = sorted(words)

    def part(some):
        done = subprocess.run([str(helper)], input="\n".join(some).encode() + b"\n", stdout=subprocess.PIPE, check=True)
        return done.stdout.decode().splitlines()

    readings, size = {}, len(words) // 8 + 1
    with ThreadPoolExecutor(8) as pool:
        for lines in pool.map(part, [words[at : at + size] for at in range(0, len(words), size)]):
            for line in lines:
                word, letters, accent, source = line.split("\t")
                m = re.fullmatch(r"(\d+)([\^/'])(:?)", accent)
                readings[word] = Reading(
                    [int(at) for at in letters.split(",") if at],
                    Accent(int(m[1]) - 1, m[2], bool(m[3])) if m else None,
                    source,
                )
    return readings


def read_twins():
    """ijekavian form -> its ekavian spellings, and the other way, of tables/jat.txt"""
    ijekavian = {"Y": "ije", "E": "je", "O": "io", "J": "ij"}
    ekavian = {"Y": "e", "E": "e", "O": "eo", "J": "ej"}
    twins, back = collections.defaultdict(list), {}
    for row in (TABLES[0].parent / "jat.txt").read_text(encoding="utf-8").splitlines():
        kind, words = row.split(" ")
        if kind == "i":
            continue
        stem, *endings = words.split("|")
        for marked in [stem + ending for ending in endings] or [stem]:
            full = "".join(ijekavian.get(c, c) for c in marked)
            short = "".join(ekavian.get(c, c) for c in marked)
            twins[full].append(short)
            back[short] = full
    return twins, back


def accent_of(written, word, letters, ending=True):
    """The accent of a dictionary's form in the engine's syllables, None without
    one; ending False: of a form with another ending, after the accent"""
    try:
        plain, at, long, _ = analyse(written)
    except (IndexError, ValueError):
        return None
    if at is None or (plain.lower() != word if ending else plain[: at + 1] != word[: at + 1]):
        return None
    jat = False
    if at not in letters and word[at : at + 3] == "ije" and at + 2 in letters:
        at += 2
    if at not in letters:
        return None
    if word[at - 2 : at + 1] == "ije" and at - 2 not in letters:
        jat = True
    falling = any(c in "\u030f\u0311\u0302" for c in unicodedata.normalize("NFD", written))
    k = letters.index(at)
    if len(letters) == 1:
        return Accent(0, "^", long or jat)
    return Accent(k, "/" if not falling else "^", long or jat) if k == 0 or not falling else None


def read_open_dictionary(sources):
    """word -> [(class, headword as accented, {form: as accented}, genitive plural)]"""
    kinds = {"noun": "N", "adj": "A", "adv": "R", "pron": "P", "det": "P", "num": "M"}
    skipped = {"vocative", "alternative", "relational", "diminutive", "augmentative", "feminine", "Cyrillic"}
    entries = collections.defaultdict(list)
    with open(sources / OPEN, encoding="utf-8") as lines:
        for line in lines:
            entry = json.loads(line)
            word = entry["word"]
            if not WORD.fullmatch(word) or entry["pos"] not in kinds:
                continue
            head, forms, plural = None, {}, None
            for form in entry.get("forms", []):
                tags = set(form.get("tags", []))
                plain = analyse(form["form"])[0] if WORD.fullmatch(plain_of(form["form"])) else None
                if plain is None or plain == form["form"]:
                    continue
                if "canonical" in tags:
                    head = head or form["form"]
                elif "genitive" in tags and "plural" in tags:
                    plural = form["form"]
                elif not tags & skipped:
                    forms.setdefault(plain, form["form"])
            if head:
                entries[word].append((kinds[entry["pos"]], head, forms, plural))
    return entries


def plain_of(written):
    return analyse(written)[0]


def school_page(word, folder):
    """What Školski rječnik answers for a word, from the pages kept"""
    page = folder / (urllib.parse.quote(word) + ".txt")
    if not page.exists():
        return ""
    text = page.read_text(encoding="utf-8").replace("\u3008", "\u2329").replace("\u3009", "\u232a")
    return text.rpartition("Rezultati pretraživanja za: " + word)[2]


# The fields of a verb in Školski rječnik, and the forms each gives: the endings
# in place of its own
VERB_FIELDS = {
    "infinitive": ("", {"ti": "ti t", "ći": "ći"}),
    "present": (r"prez\. 1\. l\. jd\. ([^,;]+)", {"m": "m š - mo te"}),
    "third plural": (r"3\. l\. mn\. ([^,;]+)", {"": "-"}),
    "imperative": (r"imp\. ([^,;]+)", {"i": "i imo ite", "j": "j jmo jte"}),
    "aorist": (r"aor\. ([^,;]+)", {"h": "h smo ste še"}),
    "participle": (r"prid\. r\. (?:m\. )?([^,;]+)", {"ao": "ao ala alo ali ale", "io": "io ila ilo ili ile",
                                                       "uo": "uo ula ulo uli ule", "o": "o"}),
    "feminine": (r"ž\. ([^,;]+)", {"la": "la lo li le"}),
    "passive": (r"prid\. t\. ([^,;]+)", {"": "- a o e i u og oga om ome oj ih im ima"}),
}  # fmt: skip


def school_verb(word, folder):
    """{form: [as accented, of the same length up to its ending]} of a verb"""
    forms = collections.defaultdict(list)
    for m in re.finditer(r"((?:\S+ ){1,6}?)gl\.[^\u2329]{0,60}\u2329([^\u232a]*)\u232a", school_page(word, folder)):
        tokens = m[1].split()
        while tokens and tokens[-1] in ("se", "(se)", "si"):
            tokens.pop()
        heads = [re.sub(r"[¹²³⁴\d]", "", "".join(tokens[at:])) for at in range(len(tokens))]
        head = next((h for h in heads if plain_of(h) == word and h != word), None)
        if head is None:
            continue
        for name, (pattern, endings) in VERB_FIELDS.items():
            field = re.search(pattern, m[2]) if pattern else None
            given = re.sub(r"\([^)]*\)|\s+", "", field[1]).split("/") if field else [head] * (not pattern)
            for accented in given:
                plain = plain_of(accented)
                own = next((e for e in endings if plain.endswith(e)), None)
                if own is None or not WORD.fullmatch(plain):
                    continue
                if name == "participle" and re.search(VERB_FIELDS["feminine"][0], m[2]):
                    endings = {own: own}
                for ending in endings[own].split():
                    forms[plain[: len(plain) - len(own)] + ending.strip("-")].append(accented)
    return forms


# The prefixes of a verb whose root is one syllable: its participle has the accent
# on the prefix (pȍzvao) and is taken from no infinitive
PREFIXED = re.compile("(do|iz|is|na|nad|o|ob|od|po|pod|pre|pri|pro|ra[sz]|s|sa|u|uz|us|za)[^aeiou]+[aeiu]ti$")


def portal_verb(word):
    """The same from what Hrvatski jezični portal answered verb_accents.py, which
    keeps the answers: the infinitive, the present and the forms that follow them"""
    page = PORTAL / (hashlib.md5(word.encode()).hexdigest() + ".txt")
    forms = collections.defaultdict(list)
    text = page.read_text(encoding="utf-8") if page.exists() else ""
    m = re.match(r"[^:]*: (\S+)", text)
    accented = re.sub(r"\d", "", m[1]) if m else ""
    if plain_of(accented) != word or accented == word or not re.search("[ai]ti$|nuti$", word):
        return forms
    root = word[:-2]

    def add(stem, endings, given):
        for ending in endings.split():
            forms[stem + ending.strip("-")].append(given)

    add(root, "ti t", accented)
    if not PREFIXED.match(word):
        add(root, "la lo li le h smo ste še", accented)
        add(root, "o", accented)
    present = re.search(r"prez\.? (\S+?)[,\u232a\u3009 ]", text)
    if present:
        given = re.sub(r"\([^)]*\)", "", present[1]).split("/")[0]
        ending = plain_of(given).lstrip("-")
        whole = not given.startswith("-")
        third = {"am": "aju", "im": "e", "em": "u"}.get(ending[-2:])
        if third and (whole or ending in ("am", "im", "em")):
            stem = ending[:-2] if whole else word[:-3]
            for form in ("m", "š", "", "mo", "te"):
                add(stem + ending[-2], form or "-", given if whole else accented)
            # òtvaram, but otváraju like the infinitive
            add(stem, third, given if whole and third != "aju" else accented)
            if ending[-2:] != "em" and stem == word[:-3]:  # the command keeps the infinitive's syllable
                add(stem, "aj ajmo ajte" if ending[-2:] == "am" else "i imo ite", accented)
    passive = re.search(r"prid\. trp\.? (\S+?)[,\u232a\u3009 ]", text)
    if passive:
        given = re.sub(r"\([^)]*\)", "", passive[1]).split("/")[0]
        add(plain_of(given), "- a o e i u og oga om ome oj ih im ima", given)
    return forms


def school_entries(word, folder):
    """The entries of Školski rječnik for a word, from the pages kept: [(class,
    headword, {"G": genitive, "NP": plural, "GP": its genitive, "F": feminine})]"""
    text = school_page(word, folder)
    kinds = {"im": "N", "prid": "A", "pril": "R", "zam": "P", "br": "M", "čest": "O"}
    entries = []
    for m in re.finditer(r"((?:\S+ ){1,9}?)(im|prid|pril|zam|br|čest)\.[^\u2329]{0,40}(?:\u2329([^\u232a]*)\u232a)?", text):
        tokens = m[1].split()
        ends = [len(tokens)]
        while ends[-1] > 1 and re.fullmatch(r"[a-zčćđšž.-]+\.|\(|\)", tokens[ends[-1] - 1]):
            ends.append(ends[-1] - 1)  # pok. zam., zb. im.
        heads = ["".join(tokens[at:end]) for end in ends for at in range(end)]
        head = next((h for h in heads if plain_of(h) == word and plain_of(h) != h), None)
        if head is None:
            continue
        forms = {}
        names = (("G", r"^ ?G ([^;,/]+)"), ("NP", r"mn\. N ([^;,/]+)"), ("GP", r"mn\. N [^;,]+, G ([^;,/]+)"), ("F", r"ž\. ([^;,/]+)"))
        for name, pattern in names:
            form = re.search(pattern, m[3] or "")
            if form:
                form = re.sub(r"\([^)]*\)|\s+", "", form[1])
                if WORD.fullmatch(plain_of(form)) and plain_of(form) != form:
                    forms[name] = form
        entries.append((kinds[m[2]], head, forms))
    return entries


# The parts of speech of the recordings for a class: an adverb in -o or -ski and
# the adjective are one accent
# Persons and things in -ent, -ist and -olog, which most Croatian speakers stress
# a syllable later than every dictionary (konkurènta, konkùrenta): only what the
# speakers of both countries say is taken for them
LOANS = re.compile("([ae]nt|ist|ist[ao]|olog)$")
PARTICIPLE_EN = re.compile("en(a|o|e|i|u|og|oga|om|ome|oj|ih|im|ima)?$")
COMPARED = re.compile("ij(i|a|e|u|eg|ega|em|emu|im|ima|ih|oj|om)$")
PARTS = {"N": ("NOUN",), "Ap": ("ADJ", "VERB"), "P": ("DET", "PRON"), **dict.fromkeys(("A", "Ac", "R"), ("ADJ", "ADV", "DET"))}


class Evidence:
    """The accent of every form of a word: what nearly every speaker of both
    countries says, else what Školski rječnik has, else the open dictionary, and
    last the speakers of one country: where they and the open dictionary differ,
    Školski rječnik agrees with the dictionary four times of five"""

    def __init__(self, engine, speech, school, verbs, wiki):
        self.engine, self.speech, self.school, self.verbs, self.wiki = engine, speech, school, verbs, wiki
        self.quantity = self.rhymes()

    def rhymes(self):
        """How the dictionaries have the length of an accent that is not on the
        first syllable, by the letters from it on: -enta short, -eta long"""
        seen = collections.defaultdict(collections.Counter)
        for word, entries in self.wiki.items():
            for _, head, forms, _ in entries:
                for form, written in {**forms, word: head}.items():
                    if form in self.engine:
                        accent = accent_of(written, form, self.engine[form].letters)
                        if accent and accent.at:
                            seen[form[self.engine[form].letters[accent.at] :]][accent.long] += 1
        return seen

    def dictionaries(self, lemma, kind):
        """[(source, {group: {accent}}, {form: {accent}})] of the lemma"""
        found = []
        for name, entries in (("SK", self.school(lemma)), ("OD", self.wiki.get(lemma, []))):
            groups, exact = collections.defaultdict(set), collections.defaultdict(set)
            for entry in entries:
                if entry[0] != kind[0] and not (kind == "R" and entry[0] == "A"):
                    continue
                if name == "SK":
                    _, head, forms = entry
                    written = [(lemma, head, "")] + [(plain_of(f), f, "") for key, f in forms.items() if key != "GP"]
                    plural = forms.get("GP")
                else:
                    _, head, forms, plural = entry
                    written = [(lemma, head, ""), *((form, accented, "") for form, accented in forms.items())]
                if plural:
                    written.append((plain_of(plural), plural, "pg"))
                for form, accented, case in written:
                    if form in self.engine:
                        accent = accent_of(accented, form, self.engine[form].letters)
                        if accent:
                            prefix = form[: self.engine[form].letters[accent.at] + 1]
                            group = self.group(form, case, kind, lemma)
                            if kind == "Ac" and not COMPARED.search(form):
                                group = "positive"
                            groups[group].add((prefix, accent))
                            if not case or form not in exact:
                                exact[form].add(accent)
            # domòvima of dȍmovi is in the open dictionary alone: speakers keep
            # the syllable of the other forms
            for form in [f for f in exact if kind == "N" and f.endswith("ima")]:
                rest = {accent.at for f, accents in exact.items() if not f.endswith("ima") for accent in accents}
                if any(accent.at not in rest for accent in exact[form]):
                    for accents in groups.values():
                        accents -= {pair for pair in accents if pair[1] in exact[form] and pair[1].at not in rest}
                    del exact[form]
            found.append((name, groups, exact))
        return found

    @staticmethod
    def group(form, case, kind, lemma):
        """The forms that have one accent: without an ending, the genitive
        plural, the longer plural (cȉljevi of cȋlj), the comparative (popùlārnijī
        of pȍpulāran), all others"""
        if kind == "Ac" or (kind == "R" and re.search("[ij]e$", form) and form != lemma):
            return "more"
        if kind in ("N", "A", "P") and form[-1] not in "aeiou" and case not in ("pg", "si", "pd", "pi", "pl"):
            if kind == "N" or not re.search("(og|ih|im|oj|om)$", form):
                return "bare"
        if case == "pg":
            return "plural"
        return "longer" if kind == "N" and re.fullmatch(f"{lemma}[oe]v(i|e|ima)", form) else "rest"

    def decide(self, lemma, kind, forms):
        """{form: (Accent, whether a dictionary has its length, source)} for the
        forms {form: case}"""
        parts = PARTS.get(kind)
        own = {f: self.speech.verdict(f, parts) for f in forms}
        for f, (_, sure) in own.items():
            if sure == 0 and parts:
                own[f] = self.speech.verdict(f)
        votes = collections.defaultdict(lambda: collections.defaultdict(set))
        for f, (at, sure) in own.items():
            # The last syllable is stressed in loanwords alone, and by the
            # speakers of one country in more words than those (građevinár)
            last = len(self.engine[f].letters) - 1
            if sure == 3 and at <= last or sure > 0 and at < last:
                votes[self.group(f, forms[f], kind, lemma)][sure].add((f[: self.engine[f].letters[at] + 1], at))
        books = self.dictionaries(lemma, kind)
        decided = {}
        for f, case in forms.items():
            group = self.group(f, case, kind, lemma)
            at = source = None
            for step in ("S3", "SK", "OD", "S2", "S1"):
                if step in ("S1", "S2") and LOANS.search(lemma):
                    continue
                if step[0] == "S" and step[1].isdigit():
                    sure = int(step[1])
                    last = len(self.engine[f].letters) - 1
                    if own[f][1] == sure and (sure == 3 or own[f][0] < last or not last):
                        at = own[f][0]
                    else:
                        at = self.common(f, votes[group][sure])
                        if sure < 3 and last and at == last:
                            at = None
                else:
                    at = self.given(f, group, books[step == "OD"])
                    other = self.given(f, group, books[1]) if step == "SK" else None
                    if None not in (at, other) and at != other:
                        same = [form for form in forms if self.group(form, forms[form], kind, lemma) == group]
                        at = self.tie(same, at, other)
                if at is not None:
                    source = step
                    break
            if at is None or at >= len(self.engine[f].letters):
                continue
            accent, known = self.full(f, at, group, books)
            if accent and kind == "A" and lemma[-1] != "i" and accent.tone == "/" and not at and DEFINITE.search(f):
                # The dictionaries give the indefinite forms: vážan, vážna, but vȃžnī
                now = self.engine[f].accent
                accent = accent._replace(tone="^" if accent.long else now.tone if now and not now.at else "'")
            if accent:
                decided[f] = (accent, known, source)
        return decided

    def given(self, form, group, book):
        """The syllable a dictionary gives a form"""
        _, groups, exact = book
        if len(exact.get(form, ())) == 1:
            return next(iter(exact[form])).at
        if form in exact:
            return None
        return self.common(form, {(prefix, accent.at) for prefix, accent in groups.get(group, ())})

    def tie(self, forms, first, second):
        """Which of two dictionaries the speakers are with: the second where
        seven of ten are, and no country is clearly against it (međùsoban and
        mȅđusoban)"""
        shares = []
        for country in SPEECH:
            who = collections.Counter()
            for form in forms:
                for at, (_, speakers) in self.speech.heard(form).get(country, {}).items():
                    who[at] += speakers
            if who[first] + who[second] >= 5:
                shares.append(who[second] / (who[first] + who[second]))
        return second if shares and min(shares) >= 0.4 and sum(shares) >= 0.7 * len(shares) else first

    def decide_verb(self, lemma, forms):
        """The same for a verb: Školski rječnik has its paradigm, or Hrvatski
        jezični portal, else what nearly every speaker of both countries says of
        the form itself"""
        decided = {}
        paradigm, source = self.verbs(lemma), "SK"
        if not paradigm:
            paradigm, source = portal_verb(lemma), "HJ"
        for form in forms:
            letters = self.engine[form].letters
            accents = {accent_of(accented, form, letters, False) for accented in paradigm.get(form, ())}
            if len(accents) == 1 and None not in accents:
                decided[form] = (accents.pop(), True, source)
            elif not accents - {None}:
                at, sure = self.speech.verdict(form, ("VERB", "AUX"))
                if sure == 3 and at < len(letters):
                    accent, _ = self.full(form, at, "", [])
                    if accent:
                        decided[form] = (accent, False, "S3")
        return decided

    @staticmethod
    def common(form, votes):
        """The syllable all votes give that share the letters up to the accent"""
        places = {at for prefix, at in votes if form.startswith(prefix)}
        return places.pop() if len(places) == 1 else None

    def full(self, form, at, group, books):
        """The accent on a syllable, with the length and the tone of the
        dictionaries, or of words that end alike; and whether a dictionary has it"""
        letters = self.engine[form].letters
        for _, groups, exact in books:
            same = [a for a in exact.get(form, ()) if a.at == at]
            same = same or [a for prefix, a in groups.get(group, ()) if a.at == at and form.startswith(prefix)]
            if len(set(same)) == 1:
                return same[0], True
        if len(letters) == 1:
            return None, False
        if at:
            seen = self.quantity.get(form[letters[at] :], {})
            total = sum(seen.values())
            for long in (True, False):
                if total >= 3 and seen[long] >= 0.8 * total:
                    return Accent(at, "/", long), False
            now = self.engine[form].accent
            return Accent(at, "/", bool(now and now.at == at and now.long)), False
        now = self.engine[form].accent
        return Accent(at, now.tone if now and now.at == 0 else "'", bool(now and now.at == 0 and now.long)), False


def read_lemmas(sources):
    """[(lemma, class, {form: case}, uses of each form)], the commonest first"""
    lemmas = []
    with open(sources / FORMS, encoding="utf-8") as lines:
        for line in lines:
            lemma, kind, *cells = line.rstrip("\n").split("\t")
            cases, uses = {}, collections.Counter()
            for form, case, count in sorted((cell.split(":") for cell in cells), key=lambda cell: int(cell[2])):
                cases[form] = case  # the commonest case is the last
                uses[form] += int(count)
            lemmas.append((lemma, kind, cases, uses))
    return sorted(lemmas, key=lambda row: -sum(row[3].values()))


Row = collections.namedtuple("Row", "accent known source lemma kind uses rank")


def readings_of(evidence, lemmas, ijekavian):
    """{form: Row} of every form the evidence knows, and the forms that are two
    words with accents of their own"""
    rows, twice, verbs, total = {}, {}, collections.Counter(), collections.Counter()
    for _, kind, _, uses in lemmas:
        total.update(uses)
        if kind == "V":
            verbs.update(uses)
    # An ekavian spelling of one word that is another word (leta: ljeta, and of
    # let; video: vidio)
    ekavian = collections.Counter()
    for form, count in total.items():
        spelled = JAT.sub("e", form[:-2] + "eo" if form.endswith("io") else form)
        if spelled != form:
            ekavian[spelled] += count
    ranks = collections.Counter()
    for lemma, kind, cases, uses in lemmas:
        ranks[kind == "V"] += kind in ("N", "A", "V")
        cases = {form: case for form, case in cases.items() if form not in ijekavian and evidence.engine[form].letters}
        decided = evidence.decide_verb(lemma, cases) if kind == "V" else evidence.decide(lemma, kind, cases)
        for form, (accent, known, source) in decided.items():
            # A form of a verb that is another word too is left to the rules
            if (verbs[form] < 0.9 * total[form]) if kind == "V" else (verbs[form] >= 0.1 * total[form]):
                continue
            row = Row(accent, known, source, lemma, kind, uses[form], ranks[kind == "V"])
            if ekavian[form] >= 0.1 * total[form]:
                twice.setdefault(form, (row, row))
            other = rows.get(form)
            if other is None:
                rows[form] = row
                continue
            first, second = (other, row) if other.uses >= row.uses else (row, other)
            same = first.accent.at == second.accent.at
            if same and first.known != second.known:
                rows[form] = first if first.known else second
                continue
            rows[form] = first
            if second.uses >= 0.1 * first.uses and (not same or (first.known and first.accent.long != second.accent.long)):
                twice[form] = (first, second)
    return rows, twice


DEFINITE = re.compile("(i|og|oga|om|ome|omu|oj|ih|im|ima)$")  # endings of vȃžnī, vȃžnoga


MELODY = 2000  # the commonest nouns and adjectives, and the commonest verbs, whose tone is written too


def differs(row, now):
    """Whether the engine has a word otherwise in what the evidence is sure of:
    the syllable, a length and (of common words) a tone a dictionary has"""
    if now is None:
        return False  # no stress of its own (a preposition, a clitic)
    if now.at != row.accent.at:
        return True
    if not row.known or row.kind in ("P", "M", "O"):
        return False  # a pronoun's length was never asked for: tȏ, svȏj
    if now.long != row.accent.long:
        return True
    return row.accent.at == 0 and row.rank <= MELODY and now.tone != row.accent.tone and row.accent.tone != "'"


def confirmed():
    """The words of tests/accents/confirmed.txt: {word: (syllable from 0, long)}"""
    lines = (ROOT / "tests/accents/confirmed.txt").read_text(encoding="utf-8").splitlines()
    rows = (line.split(" ") for line in lines if not line.startswith("#"))
    return {word: (int(re.match(r"\d+", accent)[0]) - 1, accent.endswith(":")) for word, accent in rows}


def usable(form, row, now):
    """Whether the evidence stands above the rule the engine has: the rules for
    verbs are the dictionaries' (26 December 2026) and give way to a noun
    (očuvánje) and to what a dictionary says of an adjective"""
    if row.kind == "V":
        return now.source == "R"
    if row.kind == "Ap" and row.source not in ("SK", "OD"):
        # Where the dictionaries draw the accent back (izràčunāt, dizàjnīrān) many
        # speakers do not: theirs counts for -en and where it is the earlier one
        return now.source != "V" and (PARTICIPLE_EN.search(form) is not None or row.accent.at < now.accent.at)
    if now.source == "V":
        return row.kind == "N" or row.source in ("SK", "OD") or (row.source == "S3" and row.kind == "A")
    return True


def written(form, letters, accent):
    """A form in the notation of the lexicon"""
    at = letters[accent.at]
    start = at - 2 if form[at - 2 : at + 1] == "ije" and at - 2 not in letters else at
    return form[:start] + accent.tone + form[start : at + 1] + (":" if accent.long else ""), form[at + 1 :]


def load(sources, helper):
    """The evidence and the readings of the engine as it is"""
    twins, back = read_twins()
    lemmas = read_lemmas(sources)
    wiki = read_open_dictionary(sources)
    words = set(back) | set(twins) | set(wiki)
    for lemma, _, cases, _ in lemmas:
        words |= {lemma, *cases}
    for entries in wiki.values():
        for _, _, forms, _ in entries:
            words |= set(forms)
    with open(sources / COUNTS, encoding="utf-8") as lines:
        words |= {line.split("\t", 1)[0] for line in lines}
    engine = ask(words, helper)
    school = sources / "skolski"
    evidence = Evidence(
        engine,
        Speech(sources, engine, twins),
        lambda word: school_entries(word, school),
        lambda word: school_verb(word, school),
        wiki,
    )
    return engine, *readings_of(evidence, lemmas, back)


def build():
    """The helper examples/native_stress.rs with the tables as they are"""
    subprocess.run(["cargo", "build", "--release", "--example", "native_stress"], cwd=ROOT, check=True)
    done = subprocess.run(
        ["cargo", "metadata", "--format-version", "1", "--no-deps"], cwd=ROOT, check=True, stdout=subprocess.PIPE
    )
    folder = Path(json.loads(done.stdout)["target_directory"]) / "release/examples"
    return next(path for path in (folder / "native_stress.exe", folder / "native_stress") if path.exists())


def write_table(engine, rows, twice):
    """tables/stress.txt of the three languages: the forms the rules have wrong"""
    lock = confirmed()
    # A word with a form the maintainer or a tester has confirmed otherwise stays
    # as it is in all its forms
    kept = {
        (row.lemma, row.kind[0])
        for form, row in rows.items()
        if form in lock and lock[form] != (row.accent.at, row.accent.long)
    }
    stems = collections.defaultdict(list)
    for form, row in rows.items():
        now = engine[form]
        if form in twice or now.source not in "VR" or not differs(row, now.accent):
            continue
        if (row.lemma, row.kind[0]) in kept or not usable(form, row, now):
            continue
        stem, ending = written(form, now.letters, row.accent)
        # As much of the ending as all forms of the word share goes to the stem
        stems[stem, row.lemma, row.kind].append(ending)
    lines = []
    for (stem, _, _), endings in stems.items():
        shared = endings[0]
        while not all(ending.startswith(shared) for ending in endings):
            shared = shared[:-1]
        cut = sorted(ending[len(shared) :] for ending in endings)
        lines.append(stem + shared + ("" if cut == [""] else "|" + "|".join(cut)))
    text = "".join(line + "\n" for line in sorted(lines))
    for table in TABLES:
        table.write_text(text, encoding="utf-8", newline="\n")
    print(f"{len(lines)} words, {sum(map(len, stems.values()))} forms, {len(text.encode()) // 1024} KB")


def check(engine, rows, twice, most):
    """The commonest words the engine has otherwise, by where its accent is from"""
    names = {"L": "by hand", "S": "by a stem written by hand", "T": "from the table", "V": "by the rules for verbs", "R": "by another rule or none"}
    seen = collections.defaultdict(dict)
    for form, row in sorted(rows.items(), key=lambda item: -item[1].uses):
        now = engine[form]
        if form not in twice and now.source in names and differs(row, now.accent) and usable(form, row, now):
            what = "syllable" if now.accent.at != row.accent.at else "length" if now.accent.long != row.accent.long else "tone"
            seen[now.source, what].setdefault(row.lemma, (form, now.accent, row))
    for (source, what), words in sorted(seen.items()):
        print(f"\n{what}, {names[source]}: {len(words)} words")
        for form, now, row in list(words.values())[:most]:
            has, wants = (f"{a.at + 1}{a.tone}{':' * a.long}" for a in (now, row.accent))
            print(f"  {form}\t{has}\t{wants}\t{row.source}")


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("step", choices=["count", "write", "check"])
    parser.add_argument("sources", type=Path, help="the folder with the downloaded sources")
    parser.add_argument("--helper", type=Path, help="native_stress, built already (check)")
    parser.add_argument("--most", type=int, default=100, help="words listed of each kind (check)")
    options = parser.parse_args()
    sys.stdout.reconfigure(encoding="utf-8")
    if options.step == "count":
        count(options.sources)
        return
    if options.step == "write":
        for table in TABLES:
            table.write_text("", encoding="utf-8")
        write_table(*load(options.sources, build()))
    check(*load(options.sources, options.helper or build()), options.most)


if __name__ == "__main__":
    main()

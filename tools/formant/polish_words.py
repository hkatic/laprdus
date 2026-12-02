#!/usr/bin/env python3
"""Tables of the Polish front end (src/common/languages/pl/tables/) from the
grammatical dictionary of Polish, SGJP (Słownik gramatyczny języka polskiego,
Z. Saloni, W. Gruszczyński, M. Woliński, R. Wołosz, D. Skowrońska, Z. Bronk,
W. Kieraś; the dictionary dump distributed with the morphological analyser
Morfeusz 2 at http://download.sgjp.pl/morfeusz/, 2-clause BSD licence), and
the Polish word frequencies of the wordfreq package (R. Speer et al.;
pip install wordfreq).

    python -X utf8 tools/formant/polish_words.py capitals <sgjp.tab> [<out dir>]
    python -X utf8 tools/formant/polish_words.py stress <sgjp.tab> [<out dir>]
    python -X utf8 tools/formant/polish_words.py crosscheck <pol_latn_broad.tsv> [<min zipf>] [<report>]
    python -X utf8 tools/formant/polish_words.py numbers <sgjp.tab> [<out dir>]
    python -X utf8 tools/formant/polish_words.py emoji <cldr common dir> [<out file>]
    python -X utf8 tools/formant/polish_words.py wsjp <lookup.tsv> <sgjp.tab> [<report>]

capitals: what the front end needs to tell a word written in capitals from an
acronym read by the names of its letters (`spells_out()` in
src/common/languages/pl/frontend.rs):

- onsets.txt and codas.txt: the consonants that begin and end the Polish
  words, as SGJP's words begin and end, the digraphs ch, cz, dz, dź, dż, rz,
  sz counted as one consonant and the letters of loans read as Polish ones
  (v as w, q as k, x as k s). A word in capitals that begins with a
  consonant is a word when it begins and ends as a Polish word can, and an
  acronym when it does not (PKO, PZU, NVDA, HDMI: no Polish word begins with
  pk, pz, nv, hd). A cluster counts when a form that has it is in use: a form
  of Zipf frequency MIN_ZIPF or more in wordfreq. szkło is the only word that
  begins with szkł (3.9), and SZKŁO in capitals is a word.
- short.txt: the words of two letters, which SGJP has as prepositions,
  conjunctions, particles, pronouns, adverbs, predicatives or verb forms
  (NA, ŻE, JA, TU, MA, SĄ: not the names of letters and notes, PE, SI, nor
  the rare nouns wordfreq counts high for the English words spelled like
  them), and the words that begin with a vowel, of three to five letters, in
  use (MIN_SHORT_ZIPF; ICH, AKT, OKO, ALE, EWA): in capitals these are words
  only when they are words of SGJP, since the clusters cannot tell them from
  acronyms (USA, AGD, ATM, SA, SI).

Forms of abbreviations (brev), of nouns without a vowel (nr, mgr, sms) and
interjections (phi, pst) are left out: their clusters are not those of words.
Proper names count, lowercased (Ewa, Adam); a lemma written in capitals (an
acronym: USA, PKP) does not.

stress: what the stress rules of src/common/languages/pl/stress.rs need:

- mobile_guard.txt: the words that end as a past or conditional form with a
  mobile ending does (-liśmy, -łyście; -łby, -łaby, -liby, -łoby ... with
  -m, -ś, -śmy, -ście) and are none, where the stress of the form would be
  wrong for them: nouns, adjectives and adverbs of SGJP (żałoby,
  specjaliście, soliście, koliście) are stressed on their second syllable
  from the end, not on the host's. The conjunctions with -by (jeśliby) are
  such forms and are not listed.

numbers: what the agreement of a number with its noun needs
(src/common/languages/pl/numerals.rs, nouns.rs):

- numerals.txt: the forms of the numerals by case and gender, as SGJP
  declines them: `lemma:case:class:kind<TAB>form`, case one of nom gen dat
  acc inst loc, class v (masculine personal), m (the other masculines and
  the neuters, which the numerals do not tell apart), f, c (the nouns that
  take a collective numeral, dzieci, drzwi), kind r where the numeral
  governs a genitive (pięć domów, dwóch studentów) and a where it agrees
  (dwa domy, dwaj studenci, pięciu domom); `jeden:case:class:a` from the
  adjective jeden, with the classes v, a (animate, m2), m (m3), n, f
  (jednego psa, jeden dom, jedno okno, jedną); `tysiąc:number:case` from the
  noun (tysiąca, tysiącom), and so for milion, miliard, bilion, biliard,
  trylion, tryliard, kwadrylion. Of two forms SGJP gives for one key, the
  one its entry gives for fewer cases and genders is taken (dwiema for the
  feminine, not dwoma, which serves every gender; dwóch, not dwu), then the
  more frequent in wordfreq; forms SGJP marks as rare, old, regional or
  dialectal (rzad., daw., przest., reg., gw.) are left out.
- nouns.txt: the noun forms of Zipf frequency MIN_NOUN_ZIPF or more, each
  with its analyses: `form<TAB>class number cases[,...]`, class v, a, m, n,
  f or c as above, number s or p, cases a string of n g d a i l.
- prepositions.txt: the prepositions with the cases they take, as SGJP tags
  them (`do<TAB>g`, `w<TAB>al`, `z<TAB>gi`).
- ordinals.txt: the forms of the ordinals (ORDINAL_LEMMAS: pierwszy to
  dziewięćdziesiąty, setny to dziewięćsetny, tysięczny, dwutysięczny), as
  SGJP declines the adjectives: `lemma:number:case:class<TAB>form`, class
  v, a, m, n, f in the singular and v, o (the others) in the plural; and
  the months in the nominative and genitive: `month:N:case<TAB>form`.
- units.txt: the nouns of the units, currencies and scale words a number is
  written with (UNIT_LEMMAS: złoty, grosz, euro, cent, dolar, funt, pens,
  procent, promil, stopień, the units of length, weight, volume, area and
  time) and of the abbreviations of src/common/languages/pl/abbreviations.rs
  (ABBREVIATION_LEMMAS: ulica, profesor, ksiądz ...):
  `lemma:number:case<TAB>form`, and `lemma<TAB>class` with the class as in
  nouns.txt. The adjectives of the abbreviations (zwany of tzw., święty of
  św.) go into ordinals.txt as the ordinals do.

emoji: data/pl/emoji.json, the Polish names of the emoji of
data/hr/emoji.json (the set the engine names), from the Unicode CLDR's
Polish annotations, the names written to be spoken (type="tts" of
common/annotations/pl.xml, else of common/annotationsDerived/pl.xml; Unicode
licence), in the format of data/sl/emoji.json.

crosscheck: the phones the engine gives the words of WikiPron's broad
Polish transcriptions (K. Gorman et al., github.com/CUNY-CL/wikipron, from
Wiktionary; data/scrape/tsv/pol_latn_broad.tsv) of Zipf frequency min zipf
(3.0) or more, against every transcription WikiPron has for each word,
through `cargo run --release --example polish_phones -- --ipa`. It prints
how many are the same and the commonest differences with examples; the
report, when named, gets every word that differs. WikiPron is a check, not a
source: a difference is a question for the norm (Dunaj 2006, WSJP), and many
are variants the norm gives as equal (ń or [j̃] before s, ŋ or n in -nk-,
-zm with s or z).

wsjp: the pronunciations WSJP gives (the output of tools/formant/polish_wsjp.py
lookup), where the rules read a word otherwise, as tables of the lexicon
(src/common/languages/pl/lexicon.rs, stress.rs):

- ika_stems.txt: the loans in -ika/-yka and the persons in -ik/-yk (by the
  genitive WSJP gives them, "D lp") that WSJP stresses on the third syllable
  from the end: their stems, for the rule that stresses every form as long
  as the nominative so (krytyka, krytyki, krytyką; not krytykami);
- wsjp.txt: the other words, in every form SGJP has: a respelling for every
  form that begins with the respelled letters (weekend=łikend, weekendu=
  łikendu; keyboardu=kibordu), a hyphen for every form that has the letters
  around it (z-ignoruję), a stress mark for the forms as long as the word
  (Dunaj § 19.6), each line `form<TAB>entry<TAB>WSJP <entry number>`.

Of a word's pronunciations the first is taken, as the lexicon takes it, and
one marked colloquial (pot.) never; a word whose entries give none is read by
the rules. WSJP writes the stressed vowel (or syllable) in bold, which the
lookup keeps as capitals: the entry's ' goes before the first vowel of the
first capitalized run. Of its hyphens only those the lexicon needs are kept,
between letters the rules would join (d-żwi, s-ity, na-uka, pod-ziemie); its
other hyphens are syllable boundaries, but a boundary right after au, eu
marks a diphthong (neutron [nEu-tron]), whose u is written ł, so that the
rules do not make two vowels of it. Its ŋ is written n and its u̯ as u
after a vowel, ł elsewhere; the final devoicing it writes (keyboard [kibort],
feudalizm [fe-udalism]) is undone, since the rules make it and the longer
forms need the voiced letter, and so is its sz for rz after a voiceless
consonant (przymarzły [pszymar-zły]). Left to the rules: the numerals and
the words whose ą, ę WSJP writes as the sounds they stand for (dziesięć
[dziesieńć]), which the rules make already, readings that are no single
word, the words of WSJP_LEFT_OUT, those with a letter of RHVOICE_DECIDES
and those of an entry of RHVOICE_DECIDES_ENTRIES, each with its reason.

A word goes into a table only where its entry changes how the front end
reads it: each is read without and with its entry (examples/polish_phones.rs
--lexicon; the tables are emptied first, so the rules are the rules alone),
and the words that read differently are listed in the report:

    word <TAB> entry <TAB> rules <TAB> WSJP

The tables are sorted lines (src/common/text/table.rs), one entry a line; a
cluster is written as its consonants with a space between them.
"""
import collections
import pathlib
import re
import subprocess
import sys

from wordfreq import zipf_frequency

ROOT = pathlib.Path(__file__).resolve().parents[2]
TABLES = ROOT / "src/common/languages/pl/tables"

VOWELS = set("aąeęioóuy")
LETTERS = set("aąbcćdeęfghijklłmnńoóprsśtuwyzźżqvx")
DIGRAPHS = ("ch", "cz", "dz", "dź", "dż", "rz", "sz")
# The letters of loans read as Polish letters
LOAN_LETTERS = {"v": ["w"], "q": ["k"], "x": ["k", "s"]}
# A cluster counts when a form that has it is at least this frequent
MIN_ZIPF = 1.5
# A short word counts when it is at least this frequent
MIN_SHORT_ZIPF = 2.0
MAX_SHORT = 5
# The parts of speech of SGJP whose two-letter forms are words in capitals
SHORT_CLASSES = {"prep", "conj", "comp", "part", "ppron12", "ppron3", "adv", "pred", "fin"}


def units(word):
    """The letters of a word with the digraphs as one consonant and the
    letters of loans as the Polish ones."""
    out = []
    i = 0
    while i < len(word):
        pair = word[i:i + 2]
        if pair in DIGRAPHS:
            out.append(pair)
            i += 2
        else:
            out.extend(LOAN_LETTERS.get(word[i], [word[i]]))
            i += 1
    return out


def edges(word):
    """The consonants before the first vowel and after the last one."""
    parts = units(word)
    vowel_at = [k for k, part in enumerate(parts) if part in VOWELS]
    if not vowel_at:
        return None
    return tuple(parts[:vowel_at[0]]), tuple(parts[vowel_at[-1] + 1:])


def capitals(dump, out_dir):
    # The frequency of the most frequent form of each cluster
    onsets = collections.defaultdict(float)
    codas = collections.defaultdict(float)
    short = set()
    # The frequency of each form, looked up once
    frequencies = {}
    with open(dump, encoding="utf-8") as lines:
        for line in lines:
            if line.startswith("#"):
                continue
            columns = line.rstrip("\r\n").split("\t")
            if len(columns) < 3:
                continue
            written, lemma, tag = columns[0], columns[1].split(":")[0], columns[2]
            # Common words in small letters and proper names with a capital,
            # not lemmas in capitals (acronyms), abbreviations, fragments,
            # interjections or nouns without a vowel (nr, mgr, sms; the
            # prepositions w and z have the forms we and ze)
            if not written or tag.startswith(("brev", "frag", "interj")):
                continue
            if not (written.islower() or written[:1].isupper() and written[1:].islower()):
                continue
            if (tag.startswith(("subst", "depr")) and not set(lemma.lower()) & VOWELS) or lemma.isupper():
                continue
            form = written.lower()
            if not set(form) <= LETTERS:
                continue
            found = edges(form)
            if found is None:
                continue
            # Every analysis of a form counts for the words of two letters,
            # its frequency once
            first = form not in frequencies
            if first:
                frequencies[form] = zipf_frequency(form, "pl")
            frequency = frequencies[form]
            if len(form) == 2 and tag.split(":")[0] in SHORT_CLASSES:
                short.add(form)
            if not first:
                continue
            onset, coda = found
            onsets[onset] = max(onsets[onset], frequency)
            codas[coda] = max(codas[coda], frequency)
            if 3 <= len(form) <= MAX_SHORT and form[0] in VOWELS and frequency >= MIN_SHORT_ZIPF:
                short.add(form)
    out = pathlib.Path(out_dir)
    out.mkdir(parents=True, exist_ok=True)
    for name, table in (("onsets", onsets), ("codas", codas)):
        kept = sorted(" ".join(cluster) for cluster, frequency in table.items() if cluster and frequency >= MIN_ZIPF)
        write(out / f"{name}.txt", kept)
        print(f"{name}: {len(kept)} clusters of {len(table)} with a form of Zipf frequency {MIN_ZIPF} or more")
    write(out / "short.txt", sorted(short))
    print(f"short: {len(short)} words of two letters or beginning with a vowel")


# A form with a mobile ending: the host, which takes the stress of a word of
# its own (pi-SA-liśmy, ZRO-biłby, zro-BI-libyśmy: Dunaj 2006, § 19)
CONDITIONAL = re.compile(r"^(.*(ł|ła|ło|li|ły))(by|bym|byś|byśmy|byście)$")
PAST = re.compile(r"^(.*(li|ły))(śmy|ście)$")


def syllables(word):
    """The vowels of a word, an i before a vowel not counted."""
    return len(re.findall(r"[aąeęioóuy]+", re.sub(r"i(?=[aąeęoóuy])", "", word)))


def stress(dump, out_dir):
    tags = collections.defaultdict(set)
    with open(dump, encoding="utf-8") as lines:
        for line in lines:
            if line.startswith("#"):
                continue
            columns = line.rstrip("\r\n").split("\t")
            if len(columns) < 3 or not columns[0].islower():
                continue
            if CONDITIONAL.match(columns[0]) or PAST.match(columns[0]):
                tags[columns[0]].add(columns[2].split(":")[0])
    guard = []
    for form, parts in tags.items():
        # The verb forms, and the conjunctions with -by
        if parts & {"praet", "cond", "comp"}:
            continue
        host = (CONDITIONAL.match(form) or PAST.match(form)).group(1)
        whole, of_host = syllables(form), syllables(host)
        if max(of_host - 2, 0) != whole - 2:
            guard.append(form)
    write(pathlib.Path(out_dir) / "mobile_guard.txt", sorted(guard))
    print(f"mobile_guard: {len(guard)} forms")


# The labels of SGJP that keep a form out of the tables
OFF_NORM = {"rzad.", "daw.", "przest.", "reg.", "gw."}
# A noun form counts when it is at least this frequent
MIN_NOUN_ZIPF = 2.0
CASES = {"nom": "n", "gen": "g", "dat": "d", "acc": "a", "inst": "i", "loc": "l"}
NUMERAL_LEMMAS = {
    "dwa", "trzy", "cztery", "pięć", "sześć", "siedem", "osiem", "dziewięć", "dziesięć", "jedenaście",
    "dwanaście", "trzynaście", "czternaście", "piętnaście", "szesnaście", "siedemnaście", "osiemnaście",
    "dziewiętnaście", "dwadzieścia", "trzydzieści", "czterdzieści", "pięćdziesiąt", "sześćdziesiąt",
    "siedemdziesiąt", "osiemdziesiąt", "dziewięćdziesiąt", "sto", "dwieście", "trzysta", "czterysta", "pięćset",
    "sześćset", "siedemset", "osiemset", "dziewięćset",
}
SCALE_NOUNS = {"tysiąc", "milion", "miliard", "bilion", "biliard", "trylion", "tryliard", "kwadrylion"}
ORDINAL_LEMMAS = {
    "pierwszy", "drugi", "trzeci", "czwarty", "piąty", "szósty", "siódmy", "ósmy", "dziewiąty", "dziesiąty",
    "jedenasty", "dwunasty", "trzynasty", "czternasty", "piętnasty", "szesnasty", "siedemnasty", "osiemnasty",
    "dziewiętnasty", "dwudziesty", "trzydziesty", "czterdziesty", "pięćdziesiąty", "sześćdziesiąty",
    "siedemdziesiąty", "osiemdziesiąty", "dziewięćdziesiąty", "setny", "dwusetny", "trzechsetny", "czterechsetny",
    "pięćsetny", "sześćsetny", "siedemsetny", "osiemsetny", "dziewięćsetny", "tysięczny", "dwutysięczny",
}
MONTHS = ["styczeń", "luty", "marzec", "kwiecień", "maj", "czerwiec", "lipiec", "sierpień", "wrzesień",
          "październik", "listopad", "grudzień"]
ABBREVIATION_LEMMAS = {
    "ulica", "aleja", "plac", "osiedle", "godzina", "strona", "telefon", "profesor", "doktor", "magister", "ksiądz",
    "biskup", "generał", "major", "podpułkownik", "kapral", "dyrektor", "numer", "rysunek", "rycina", "tom",
    "inżynier", "imię",
}
ABBREVIATION_ADJECTIVES = {"zwany", "święty"}
UNIT_LEMMAS = {
    "złoty", "grosz", "euro", "cent", "dolar", "funt", "pens", "procent", "promil", "stopień", "ar", "hektar",
    "milimetr", "centymetr", "metr", "kilometr", "miligram", "gram", "dekagram", "kilogram", "tona", "mililitr",
    "litr", "sekunda", "minuta", "godzina", "bajt", "kilobajt", "megabajt", "gigabajt", "terabajt",
}


def noun_class(gender, extra):
    """The class of a noun's gender for the agreement."""
    if extra in ("col", "pt"):
        return "c"
    return {"m1": "v", "m2": "a", "m3": "m", "f": "f", "n": "n"}.get(gender)


def numeral_class(gender):
    """The class of a numeral's gender: the numerals do not tell m2, m3 and n
    apart."""
    return {"m1": "v", "m2": "m", "m3": "m", "f": "f", "n": "m"}.get(gender)


def numbers(dump, out_dir):
    numerals = collections.defaultdict(set)
    nouns = collections.defaultdict(set)
    prepositions = collections.defaultdict(set)
    units = collections.defaultdict(set)
    unit_classes = collections.defaultdict(set)
    ordinals = collections.defaultdict(set)
    months = collections.defaultdict(set)
    with open(dump, encoding="utf-8") as lines:
        for line in lines:
            if line.startswith("#"):
                continue
            columns = line.rstrip("\r\n").split("\t")
            # Not the forms SGJP marks as rare, old, regional or dialectal;
            # its labels of a domain (monet., komp.) count
            if len(columns) < 3 or (len(columns) > 4 and set(columns[4].split(",")) & OFF_NORM):
                continue
            form, lemma, tag = columns[0], columns[1].split(":")[0], columns[2].split(":")
            kind = columns[1].split(":")[1] if ":" in columns[1] else ""
            # How many slots of case and gender the entry covers: the fewer,
            # the more its own the form is
            slots = (len(tag[2].split(".")) if len(tag) > 2 else 1) * (len(tag[3].split(".")) if len(tag) > 3 else 1)
            if tag[0] == "num" and lemma in NUMERAL_LEMMAS and len(tag) >= 5:
                collective = len(tag) > 5 and tag[5] == "col"
                for case in tag[2].split("."):
                    if case not in CASES:
                        continue
                    for gender in tag[3].split("."):
                        klass = "c" if collective else numeral_class(gender)
                        if klass is None or (collective and gender not in ("m1", "n")):
                            continue
                        for agreement in tag[4].split("."):
                            numerals[f"{lemma}:{case}:{klass}:{'r' if agreement == 'rec' else 'a'}"].add((form, slots))
            elif tag[0] == "adj" and lemma == "jeden" and kind == "A" and tag[1] == "sg":
                for case in tag[2].split("."):
                    for gender in tag[3].split("."):
                        klass = noun_class(gender, "")
                        if case in CASES and klass:
                            numerals[f"jeden:{case}:{klass}:a"].add((form, slots))
            elif tag[0] == "subst" and lemma in SCALE_NOUNS and len(tag) > 3 and tag[3] == "m3":
                for case in tag[2].split("."):
                    if case in CASES:
                        numerals[f"{lemma}:{tag[1]}:{case}"].add((form, slots))
            # zwany of tzw. is the passive participle of zwać
            if tag[0] == "ppas" and lemma == "zwać" and tag[-1] == "aff":
                tag, lemma, kind = ["adj"] + tag[1:4] + ["pos"], "zwany", ""
            if tag[0] == "adj" and (lemma in ORDINAL_LEMMAS or lemma in ABBREVIATION_ADJECTIVES) and kind in (
                    "", "A") and len(tag) > 3 and (len(tag) < 5 or tag[4] == "pos"):
                for case in tag[2].split("."):
                    if case not in CASES:
                        continue
                    for gender in tag[3].split("."):
                        if tag[1] == "sg":
                            klass = noun_class(gender, "")
                        else:
                            klass = "v" if gender == "m1" else "o"
                        if klass:
                            ordinals[f"{lemma}:{tag[1]}:{case}:{klass}"].add((form, slots))
            # The month, not the insect (czerwiec:Sm3, not :Sm2)
            if tag[0] == "subst" and lemma in MONTHS and tag[1] == "sg" and kind in ("", "S", "Sm3"):
                for case in tag[2].split("."):
                    if case in ("nom", "gen"):
                        months[f"month:{MONTHS.index(lemma) + 1}:{case}"].add((form, slots))
            # The nouns of the units (złoty the noun, not the adjective)
            nouns_of = UNIT_LEMMAS | ABBREVIATION_LEMMAS
            if tag[0] == "subst" and lemma in nouns_of and kind in ("", "S") or (
                    tag[0] == "subst" and lemma in nouns_of and kind.startswith("S")):
                klass = noun_class(tag[3], tag[4] if len(tag) > 4 else "") if len(tag) > 3 else None
                if klass and form.islower():
                    unit_classes[lemma].add(klass)
                    for number in tag[1].split("."):
                        for case in tag[2].split("."):
                            if case in CASES:
                                units[f"{lemma}:{number}:{case}"].add((form, slots))
            if tag[0] == "prep" and form.islower() and len(tag) > 1 and tag[1] in CASES:
                prepositions[form].add(CASES[tag[1]])
            if tag[0] in ("subst", "depr") and form.islower() and len(tag) >= 4:
                klass = noun_class(tag[3], tag[4] if len(tag) > 4 else "")
                if klass:
                    for number in tag[1].split("."):
                        cases = "".join(CASES[c] for c in tag[2].split(".") if c in CASES)
                        if cases:
                            nouns[form].add((klass, number[0], cases))
    out = pathlib.Path(out_dir)
    def best(forms):
        fewest = {}
        for form, slots in forms:
            fewest[form] = min(slots, fewest.get(form, slots))
        return min(fewest, key=lambda form: (fewest[form], -zipf_frequency(form, "pl"), form))

    rows = sorted(f"{key}\t{best(forms)}" for key, forms in numerals.items())
    write(out / "numerals.txt", rows)
    print(f"numerals: {len(rows)} forms")
    kept = []
    for form, analyses in nouns.items():
        if zipf_frequency(form, "pl") < MIN_NOUN_ZIPF:
            continue
        # The cases of one class and number together
        merged = collections.defaultdict(set)
        for klass, number, cases in analyses:
            merged[(klass, number)].update(cases)
        text = ",".join(f"{k}{n}{''.join(c for c in 'ngdail' if c in cases)}"
                        for (k, n), cases in sorted(merged.items()))
        kept.append(f"{form}\t{text}")
    write(out / "nouns.txt", sorted(kept))
    print(f"nouns: {len(kept)} forms of Zipf {MIN_NOUN_ZIPF} or more")
    rows = sorted(f"{form}\t{''.join(c for c in 'ngdail' if c in cases)}" for form, cases in prepositions.items())
    write(out / "prepositions.txt", rows)
    print(f"prepositions: {len(rows)}")
    rows = [f"{key}\t{best(forms)}" for key, forms in list(ordinals.items()) + list(months.items())]
    write(out / "ordinals.txt", sorted(rows))
    print(f"ordinals: {len(rows)} forms")
    rows = [f"{key}\t{best(forms)}" for key, forms in units.items()]
    rows += [f"{lemma}\t{min(classes)}" for lemma, classes in unit_classes.items()]
    write(out / "units.txt", sorted(rows))
    print(f"units: {len(unit_classes)} nouns, missing: {sorted(UNIT_LEMMAS - set(unit_classes))}")


def emoji(cldr, out_file):
    import json
    import xml.etree.ElementTree as tree

    names = {}
    for name in ("annotationsDerived", "annotations"):
        root = tree.parse(pathlib.Path(cldr) / name / "pl.xml").getroot()
        for annotation in root.iter("annotation"):
            if annotation.get("type") == "tts" and annotation.text:
                names[annotation.get("cp")] = annotation.text.strip()
    base = json.loads((ROOT / "data/hr/emoji.json").read_text(encoding="utf-8"))
    entries, missing = [], []
    for entry in base["entries"]:
        # CLDR writes the emoji without the variation selector
        text = names.get(entry["emoji"]) or names.get(entry["emoji"].replace("\ufe0f", ""))
        if text:
            entries.append((entry["emoji"], text))
        else:
            missing.append(entry["emoji"])
    lines = ",\n".join(
        f'        {{ "emoji": {json.dumps(e, ensure_ascii=False)}, "text": {json.dumps(t, ensure_ascii=False)} }}'
        for e, t in entries
    )
    text = (
        '{\n    "version": "1.0",\n'
        '    "description": "Emoji to Polish text dictionary for TTS (Unicode CLDR pl.xml annotations, type tts)",\n'
        f'    "entries": [\n{lines}\n    ]\n}}\n'
    )
    out = pathlib.Path(out_file) if out_file else ROOT / "data/pl/emoji.json"
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text(text, encoding="utf-8", newline="\n")
    print(f"emoji: {len(entries)} of {len(base['entries'])} named, missing: {' '.join(missing[:20])}")


def crosscheck(wikipron, min_zipf, report):
    # ʲ is folded on both sides: the engine marks the softened l, t, d, s, z
    # (I-25), which WikiPron's broad transcriptions mostly leave out, and the
    # count stays comparable with the rounds before
    def phones(ipa):
        return ipa.replace("\u0361", "").replace("ɘ", "ɨ").replace("g", "ɡ").replace("ʲ", "").split()

    references = collections.defaultdict(list)
    for line in open(wikipron, encoding="utf-8"):
        word, ipa = line.rstrip("\n").split("\t")
        if re.fullmatch(r"[a-ząćęłńóśźż]+", word):
            references[word].append(phones(ipa))
    words = [word for word in references if zipf_frequency(word, "pl") >= min_zipf]
    run = subprocess.run(
        ["cargo", "run", "--release", "--quiet", "--example", "polish_phones", "--", "--ipa"],
        cwd=ROOT, input="".join(f"{word}\n" for word in words), capture_output=True, text=True, encoding="utf-8",
        check=True,
    )
    differences = collections.Counter()
    examples = collections.defaultdict(list)
    differing = []
    same = 0
    for row in run.stdout.splitlines():
        word, ours = row.split("\t")
        ours = ours.replace("ʲ", "").split()
        if any(ours == reference for reference in references[word]):
            same += 1
            continue
        reference = min(references[word], key=lambda r: abs(len(r) - len(ours)))
        k = next((k for k in range(min(len(ours), len(reference))) if ours[k] != reference[k]),
                 min(len(ours), len(reference)))
        key = (" ".join(ours[k:k + 2]), " ".join(reference[k:k + 2]))
        differences[key] += 1
        if len(examples[key]) < 3:
            examples[key].append(word)
        differing.append(f"{word}\t{' '.join(ours)}\t{' / '.join(' '.join(r) for r in references[word])}")
    print(f"{same} of {same + len(differing)} words the same")
    for (ours, theirs), count in differences.most_common(40):
        print(f"{count:6}  [{ours}] for WikiPron's [{theirs}]: {', '.join(examples[(ours, theirs)])}")
    if report:
        write(pathlib.Path(report), differing)


WSJP_VOWELS = "aąeęioóuy"
# WSJP's signs for sounds the lexicon writes with letters: the non-syllabic
# u (u̯, ṷ) is ł, the velar n is n (the rules make it before k and g)
WSJP_SIGNS = {"u̯": "ł", "U̯": "Ł", "ṷ": "ł", "Ṷ": "Ł", "ŋ": "n", "Ŋ": "N"}
# A voiced letter at the end of a word and the voiceless one WSJP writes for
# it (keyboard [kibort]): the rules devoice it themselves, and the forms that
# go on after it need the voiced one (keyboardu)
DEVOICED = [("rz", "sz"), ("dż", "cz"), ("dź", "ć"), ("dz", "c"), ("ż", "sz"), ("ź", "ś"), ("ng", "nk"),
            ("b", "p"), ("d", "t"), ("g", "k"), ("w", "f"), ("z", "s")]


# The words whose WSJP reading is left out, each with the reason
WSJP_LEFT_OUT = {
    "audiometria": "WSJP 58536 [au-djomerja] has no t, which the word writes and says: a slip",
}

# Words whose readings RHVoice's Polish rules decide, by the maintainer's
# answer of 2026-12-02 to the Polish tester's questions ("for now, apply the
# rules from RHVoice"): every word with a q, which RHVoice reads as ku
# (quad k-u-u-a-d; its kf words are hand entries of lexicon.rs)
RHVOICE_DECIDES = "q"

# ... and the WSJP entries (by number) whose reading RHVoice's rules give
# otherwise, by the same answer
RHVOICE_DECIDES_ENTRIES = {
    "39300": "statua: RHVoice's u a at the end of a word, statuwa",
    "100954": "zimitować: RHVoice's soft zim before i",
}


def restore_rz(word, marked):
    """A marked reading with the rz of the word where WSJP writes sz after a
    voiceless consonant (przymarzły [pszymar-zły]): the rules make it so, and
    with the word's letters the entry is no respelling."""
    plain = marked.replace("'", "").replace("-", "")
    if len(plain) != len(word):
        return marked
    out = list(marked)
    j = 0
    for k, c in enumerate(marked):
        if c in "'-":
            continue
        if c != word[j]:
            if not (c == "s" and word[j] == "r" and word[j + 1:j + 2] == "z"):
                return marked
            out[k] = "r"
        j += 1
    return "".join(out)


def restore_voicing(word, letters):
    """`letters` (a reading) with the voiced letters of the word's final
    consonants where WSJP writes them devoiced (keyboard [kibort],
    feudalizm [fe-udalism]): the letters of the final cluster are compared
    from the end, and the comparison stops at a vowel or a difference that
    is not one of voicing."""
    w, r = len(word), len(letters)
    out = letters
    while w > 0 and r > 0:
        if letters[r - 1] == "-":
            r -= 1
            continue
        if word[w - 1] in WSJP_VOWELS or letters[r - 1] in WSJP_VOWELS:
            break
        for voiced, voiceless in DEVOICED:
            if word[:w].endswith(voiced) and letters[:r].endswith(voiceless):
                out = out[:r - len(voiceless)] + voiced + out[r:]
                w, r = w - len(voiced), r - len(voiceless)
                break
        else:
            if word[w - 1] != letters[r - 1]:
                break
            w, r = w - 1, r - 1
    return out


def wsjp_reading(pronunciation):
    """(label, reading) of the first variant WSJP gives: the reading with the
    stressed vowel or syllable in capitals and WSJP's hyphens, the label of a
    form ("D lp" for the genitive singular) or None; reading None when it is
    no single word in letters."""
    text = pronunciation.strip().strip("[]").strip()
    text = text.split(" lub ")[0].strip()
    label = None
    if text.startswith("D lp "):
        label, text = "D lp", text[5:].strip()
    # The non-syllabic u after a vowel is the u of a diphthong (eugenika
    # [eu̯-gEnika]), written u as the word writes it; elsewhere it is ł
    text = re.sub("(?<=[aeiouyąęóAEIOUYĄĘÓ])([uU])̯", r"\1", text)
    text = re.sub("(?<=[aeiouyąęóAEIOUYĄĘÓ])ṷ", "u", text)
    text = re.sub("(?<=[aeiouyąęóAEIOUYĄĘÓ])Ṷ", "U", text)
    for sign, letter in WSJP_SIGNS.items():
        text = text.replace(sign, letter)
    if not text or not re.fullmatch(r"[A-Za-zĄĆĘŁŃÓŚŹŻąćęłńóśźż]+(-[A-Za-zĄĆĘŁŃÓŚŹŻąćęłńóśźż]+)*", text):
        return label, None
    return label, text


def joining_hyphens(marked):
    """A marked reading with only the hyphens the lexicon needs: those between
    two letters the rules would read as one sound or join (the digraphs ch,
    cz, dz, dź, dż, rz, sz; a letter before i, which the i softens or which
    gets a j; two vowels, which the rules may read as a diphthong). WSJP's
    other hyphens are syllable boundaries the rules make anyway
    (au-torytet, eu-genika, inter-wju)."""
    out = []
    for k, c in enumerate(marked):
        if c == "-":
            left = marked[k - 1]
            right = marked[k + 2] if marked[k + 1] == "'" else marked[k + 1]
            if left + right not in DIGRAPHS and right != "i" and not (left in WSJP_VOWELS and right in WSJP_VOWELS):
                continue
        out.append(c)
    return "".join(out)


def wsjp_marked(reading):
    """The reading in small letters with ' before its stressed vowel: the
    first vowel of the first run of capitals."""
    for match in re.finditer(r"[A-ZĄĆĘŁŃÓŚŹŻ]+", reading):
        vowel = next((match.start() + k for k, c in enumerate(match.group().lower()) if c in WSJP_VOWELS), None)
        if vowel is not None:
            return reading[:vowel].lower() + "'" + reading[vowel:].lower()
    return reading.lower()


def nuclei(letters):
    """The positions of the syllable nuclei of a reading: its vowels but an i
    before a vowel and the u of au, eu (a hyphen between keeps both)."""
    found = []
    for k, c in enumerate(letters):
        if c not in WSJP_VOWELS:
            continue
        after = letters[k + 1] if k + 1 < len(letters) else ""
        before = letters[k - 1] if k > 0 else ""
        if c == "i" and after in WSJP_VOWELS and after:
            continue
        if c == "u" and before in ("a", "e") and before:
            continue
        found.append(k)
    return found


def with_mark(letters, from_end):
    """`letters` (with hyphens, no mark) with ' before the nucleus `from_end`
    places from the end (0 the last), or unmarked when there is none."""
    places = nuclei(letters)
    if from_end >= len(places):
        return letters
    at = places[len(places) - 1 - from_end]
    return letters[:at] + "'" + letters[at:]


def mark_from_end(marked):
    """Which nucleus from the end the ' of a marked reading stands before;
    None without one."""
    if "'" not in marked:
        return None
    at = marked.index("'")
    letters = marked.replace("'", "")
    places = nuclei(letters)
    return len(places) - 1 - places.index(at) if at in places else None


def sgjp_forms(dump, lemmas):
    """The forms of each lemma in SGJP (small letters, Polish letters only)."""
    forms = collections.defaultdict(set)
    with open(dump, encoding="utf-8") as lines:
        for line in lines:
            columns = line.rstrip("\r\n").split("\t")
            if len(columns) < 3:
                continue
            lemma = columns[1].split(":")[0]
            if lemma in lemmas:
                form = columns[0].lower()
                if set(form) <= LETTERS:
                    forms[lemma].add(form)
    return forms


def wsjp(lookup, dump, report):
    """See the module's documentation: the WSJP readings as tables."""
    import json
    import tempfile

    classes = {}
    candidates = ROOT.parent / "laprdus-sources/polish/wsjp/candidates.tsv"
    if candidates.exists():
        for line in open(candidates, encoding="utf-8"):
            fields = line.rstrip("\n").split("\t")
            classes[fields[0]] = fields[1]
    chosen = {}
    for line in open(lookup, encoding="utf-8"):
        fields = line.rstrip("\n").split("\t")
        if len(fields) < 4:
            continue
        word, entry, _, pronunciation = fields[:4]
        qualifier = fields[4] if len(fields) > 4 else ""
        if word in chosen or not pronunciation or "pot" in qualifier or not set(word) <= LETTERS:
            continue
        chosen[word] = (entry, pronunciation)

    ika_stems = {}
    entries = {}
    left = []
    for word, (entry, pronunciation) in chosen.items():
        label, reading = wsjp_reading(pronunciation)
        if reading is None:
            left.append(f"{word} {pronunciation}")
            continue
        if word in WSJP_LEFT_OUT:
            left.append(f"{word} {pronunciation} ({WSJP_LEFT_OUT[word]})")
            continue
        if set(word) & set(RHVOICE_DECIDES):
            left.append(f"{word} {pronunciation} (RHVoice's rules decide it)")
            continue
        if entry in RHVOICE_DECIDES_ENTRIES:
            left.append(f"{word} {pronunciation} ({RHVOICE_DECIDES_ENTRIES[entry]})")
            continue
        raw = wsjp_marked(reading)
        marked = joining_hyphens(raw)
        letters = marked.replace("'", "")
        plain = letters.replace("-", "")
        # The loans in -ika/-yka and the persons in -ik/-yk (by the form of
        # their genitive) on the third syllable from the end: a stem of the
        # rule of stress.rs, which takes every form as long
        form = word + "a" if label == "D lp" else word
        softened = re.sub(r"(?<=[bcdfghklmnprstwz])j(?=[aeęoóuy])", "i", plain)
        if form in (plain, softened) and form.endswith(("ika", "yka")) and mark_from_end(marked) == 2:
            ika_stems[form[:-2]] = entry
            continue
        if label is not None:
            left.append(f"{word} {pronunciation}")
            continue
        # The numerals and the words whose ą, ę WSJP writes as the sounds
        # they stand for (dziesięć [dziesieńć]): the rules say those already
        if classes.get(word) == "numeral" or (set(word) & set("ąę") and not set(plain) & set("ąę")):
            left.append(f"{word} {pronunciation}")
            continue
        # A diphthong WSJP marks by the syllable boundary after it (neutron
        # [nEu-tron]) is written with ł, which the rules read as its second
        # half whatever they would make of the two vowels
        marked = restore_rz(word, joining_hyphens(re.sub(r"(?<=[ae])u(?=-)", "ł", raw)))
        letters = marked.replace("'", "")
        restored = restore_voicing(word, letters)
        if restored != letters:
            marked = with_mark(restored, mark_from_end(marked)) if "'" in marked else restored
        entries[word] = marked

    # Which of the entries read the word otherwise than the rules: the rules
    # without the tables this writes
    write(TABLES / "ika_stems.txt", [])
    write(TABLES / "wsjp.txt", [])
    words = list(entries) + [stem + "ka" for stem in ika_stems]
    lexicon = {word: (marked if marked.replace("'", "").replace("-", "") == word else f"{word}={marked}")
               for word, marked in entries.items()}
    for stem in ika_stems:
        lexicon[stem + "ka"] = with_mark(stem + "ka", 2)
    with tempfile.TemporaryDirectory() as folder:
        accents = pathlib.Path(folder) / "accents.json"
        accents.write_text(json.dumps({"version": "1.0", "entries": [
            {"word": lexicon[word], "language": "pl"} for word in words]}, ensure_ascii=False), encoding="utf-8")

        def read(*extra):
            run = subprocess.run(
                ["cargo", "run", "--release", "--quiet", "--example", "polish_phones", "--", *extra],
                cwd=ROOT, input="".join(f"{word}\n" for word in words), capture_output=True, text=True,
                encoding="utf-8", check=True,
            )
            if run.stderr.strip():
                print(run.stderr.strip())
            return dict(row.split("\t") for row in run.stdout.splitlines())

        rules, dictionary = read(), read("--lexicon", str(accents))
    differing = [word for word in words if rules[word] != dictionary[word]]
    lines = [f"{word}\t{lexicon[word]}\t{rules[word]}\t{dictionary[word]}" for word in differing]
    ika_kept = {stem: entry for stem, entry in ika_stems.items() if stem + "ka" in differing}
    kept = {word: marked for word, marked in entries.items() if word in differing}

    # Every form of a kept word: the respelled beginning before the letters
    # the form goes on with, the stress where the form is as long as the word
    forms = sgjp_forms(dump, set(kept))
    table = {}
    for word, marked in kept.items():
        reading = marked.replace("'", "")
        plain = reading.replace("-", "")
        from_end = mark_from_end(marked)
        if plain == word:
            # The same letters: a hyphen at the same letter, while the form
            # has the word's letters that far
            cuts = [k - n for n, k in enumerate(i for i, c in enumerate(reading) if c == "-")]
            for form in forms.get(word, set()) | {word}:
                if not all(form[:cut + 1] == word[:cut + 1] for cut in cuts):
                    continue
                letters = form
                for cut in reversed(cuts):
                    letters = letters[:cut] + "-" + letters[cut:]
                same = len(nuclei(letters)) == len(nuclei(reading))
                if from_end is not None and same:
                    letters = with_mark(letters, from_end)
                elif "-" not in letters:
                    continue
                table[form] = (letters, chosen[word][0])
        else:
            # Other letters: the word's beginning P read as R, where the
            # word ends as its reading does
            common = 0
            while common < min(len(word), len(plain)) and word[-1 - common] == plain[-1 - common]:
                common += 1
            begin = word[:len(word) - common]
            k, taken = len(reading), 0
            while taken < common:
                k -= 1
                taken += reading[k] != "-"
            read_as = reading[:k]
            # The hyphens of the part the form shares (przymar-zły,
            # przymar-zła), while the form has the word's letters that far
            tail_word = word[len(begin):]
            cuts = [i - n for n, i in enumerate(i for i, c in enumerate(reading[k:]) if c == "-")]
            for form in forms.get(word, set()) | {word}:
                if not form.startswith(begin):
                    continue
                rest = form[len(begin):]
                for cut in reversed(cuts):
                    if rest[:cut + 1] == tail_word[:cut + 1]:
                        rest = rest[:cut] + "-" + rest[cut:]
                letters = read_as + rest
                if from_end is not None and len(nuclei(letters)) == len(nuclei(reading)):
                    letters = with_mark(letters, from_end)
                table[form] = (f"{form}={letters}", chosen[word][0])

    write(TABLES / "ika_stems.txt", [f"{stem}\tWSJP {entry}" for stem, entry in sorted(ika_kept.items())])
    write(TABLES / "wsjp.txt", [f"{form}\t{entry}\tWSJP {source}" for form, (entry, source) in sorted(table.items())])
    print(f"{len(chosen)} words with a pronunciation: {len(ika_kept)} stems in -ika/-yka and {len(kept)} words "
          f"({len(table)} forms) read otherwise than the rules; {len(ika_stems) - len(ika_kept)} stems and "
          f"{len(entries) - len(kept)} words as the rules read them; {len(left)} left to the rules: {', '.join(left[:12])}")
    if report:
        write(pathlib.Path(report), lines)


def write(path, lines):
    path.write_text("".join(f"{line}\n" for line in lines), encoding="utf-8", newline="\n")


def main():
    if len(sys.argv) >= 3 and sys.argv[1] == "capitals":
        capitals(sys.argv[2], sys.argv[3] if len(sys.argv) > 3 else TABLES)
    elif len(sys.argv) >= 3 and sys.argv[1] == "stress":
        stress(sys.argv[2], sys.argv[3] if len(sys.argv) > 3 else TABLES)
    elif len(sys.argv) >= 3 and sys.argv[1] == "numbers":
        numbers(sys.argv[2], sys.argv[3] if len(sys.argv) > 3 else TABLES)
    elif len(sys.argv) >= 3 and sys.argv[1] == "emoji":
        emoji(sys.argv[2], sys.argv[3] if len(sys.argv) > 3 else None)
    elif len(sys.argv) >= 4 and sys.argv[1] == "wsjp":
        wsjp(sys.argv[2], sys.argv[3], sys.argv[4] if len(sys.argv) > 4 else None)
    elif len(sys.argv) >= 3 and sys.argv[1] == "crosscheck":
        crosscheck(sys.argv[2], float(sys.argv[3]) if len(sys.argv) > 3 else 3.0,
                   sys.argv[4] if len(sys.argv) > 4 else None)
    else:
        sys.exit(__doc__)


if __name__ == "__main__":
    main()

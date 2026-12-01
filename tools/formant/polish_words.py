#!/usr/bin/env python3
"""Tables of the Polish front end (src/common/languages/pl/tables/) from the
grammatical dictionary of Polish, SGJP (Słownik gramatyczny języka polskiego,
Z. Saloni, W. Gruszczyński, M. Woliński, R. Wołosz, D. Skowrońska, Z. Bronk,
W. Kieraś; the dictionary dump distributed with the morphological analyser
Morfeusz 2 at http://download.sgjp.pl/morfeusz/, 2-clause BSD licence), and
the Polish word frequencies of the wordfreq package (R. Speer et al.;
pip install wordfreq).

    python -X utf8 tools/formant/polish_words.py capitals <sgjp.tab> [<out dir>]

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

The tables are sorted lines (src/common/text/table.rs), one entry a line; a
cluster is written as its consonants with a space between them.
"""
import collections
import pathlib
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


def write(path, lines):
    path.write_text("".join(f"{line}\n" for line in lines), encoding="utf-8", newline="\n")


def main():
    if len(sys.argv) >= 3 and sys.argv[1] == "capitals":
        capitals(sys.argv[2], sys.argv[3] if len(sys.argv) > 3 else TABLES)
    else:
        sys.exit(__doc__)


if __name__ == "__main__":
    main()

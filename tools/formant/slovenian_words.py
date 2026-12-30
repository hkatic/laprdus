#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""Generate the tables of the Slovenian front end,
src/common/languages/sl/tables/*.txt: the pronunciation lexicon and the word
lists its rules of context read, from the Sloleks morphological lexicon.

Source: Sloleks 3.1 (Čibej, Gantar, Dobrovoljc, Krek, Holozan, Erjavec,
Romih, Arhar Holdt, Krsnik, Robnik-Šikonja; CJVT, University of Ljubljana;
CLARIN.SI, http://hdl.handle.net/11356/2080), licensed CC BY-SA 4.0. Every
word form of its entries carries the orthography, the Gigafida 2.0
frequency, the accented form in the notation of Slovenian dictionaries
(á é ê è ó ô ò ...) and an IPA transcription. The accents of the 100,000
entries inherited from Sloleks 2.0 were corrected by hand (status MANUAL);
the rest were set by a neural network (status AUTOMATIC, 91% correct in
Krsnik 2017). The IPA comes from an automatic grapheme-to-phoneme system
and is used here only for what the accented form does not show: which e is
a schwa and which l is [w].

Usage (the tables in the repository are made with these values):
    python3 tools/formant/slovenian_words.py extract SLOLEKS_DIR forms.tsv 0
    python3 tools/formant/slovenian_optilex.py extract OPTILEX.pdf optilex.tsv
    python3 tools/formant/slovenian_optilex.py merge optilex.tsv forms.tsv merged.tsv
    python3 tools/formant/slovenian_words.py generate merged.tsv \\
        --manual-min 0 --auto-min 100 --form-min 1 [--names-report FILE]

The merge puts the stress of OptiLEX (Slovar izgovarjav OptiLEX, ZRC SAZU
2022, DOI 10.3986/9789610506720, CC BY-SA 4.0) into the network-accented
forms of the extract and marks them OPTILEX, which generate takes like the
hand-accented ones (see merge() of slovenian_optilex.py).

`extract` streams the XML once into a TSV of word forms (13 GB of XML,
about four minutes; the last argument is the lowest lemma frequency kept);
`generate` writes the sixteen tables into src/common/languages/sl/tables (or
into the folder named after forms.tsv), reading HAND_ENTRIES from
src/common/languages/sl/lexicon.rs of this repository so that every form is
checked as the engine will look it up (lexicon_reading() of
sl/phonemize.rs, Lexicon::find_exact() and find_stem() of sl/lexicon.rs:
the Reader below does the same; change them together), and the lists
slovenian_places.tsv, slovenian_persons.tsv, slovenian_given_names.tsv,
slovenian_final_w.tsv, slovenian_commands.tsv, slovenian_food.tsv,
slovenian_sounds.tsv (the schwa, and the l before a consonant, of the dictionaries) and
slovenian_names_common.tsv (the spellings of the tables of names that
OptiLEX, Slovar izgovarjav OptiLEX, ZRC SAZU 2022, CC BY-SA 4.0, lists as
common words; written by slovenian_optilex.py) next to this script. Entries are in the notation of the Slovenian lexicon (the
header of sl/lexicon.rs): the accented letters of the dictionaries, ə for
the schwa written e, w for an l pronounced [w]; a stem covers its forms
whose ending the rules of unstressed endings read correctly. The formats of
the files are those of tools/formant/slovenian_tables.py, which writes
them.
"""
import glob
import os
import re
import sys
import unicodedata
import xml.etree.ElementTree as ET
from collections import defaultdict

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import slovenian_tables

# ---------------------------------------------------------------------------
# extract
# ---------------------------------------------------------------------------

def extract(src, out_path, min_freq=200):
    out = open(out_path, 'w', encoding='utf-8')
    files = sorted(glob.glob(os.path.join(src, 'sloleks_3.1_*.xml')))
    seen = kept = 0
    for path in files:
        for _event, elem in ET.iterparse(path, events=('end',)):
            if elem.tag != 'entry':
                continue
            seen += 1
            head = elem.find('head')
            status = head.findtext('status') or ''
            lemma = head.findtext('headword/lemma') or ''
            cat = head.findtext('grammar/category') or ''
            ptype = ''
            for sub in head.findall('grammar/subcategory'):
                if sub.get('type') == 'pronunciation':
                    ptype = sub.text or ''
            feats = ';'.join('%s=%s' % (g.get('name'), g.text)
                             for g in head.findall('grammar/grammarFeature'))
            freq = 0
            for m in head.findall('measureList/measure'):
                if m.get('type') == 'frequency':
                    try:
                        freq = int(m.text)
                    except (TypeError, ValueError):
                        pass
            keep = freq >= min_freq or (status == 'MANUAL' and freq >= min_freq // 4)
            if keep and ptype not in ('Acronym', 'Abbreviation', 'Numeral', 'Symbol'):
                for wf in elem.findall('body/wordFormList/wordForm'):
                    msd = wf.findtext('msd') or ''
                    fr = wf.find('formRepresentations')
                    if fr is None:
                        continue
                    orths = []
                    for o in fr.findall('orthographyList/orthography'):
                        f = o.findtext('form') or ''
                        ff = 0
                        for m in o.findall('measureList/measure'):
                            if m.get('type') == 'frequency':
                                try:
                                    ff = int(m.text)
                                except (TypeError, ValueError):
                                    pass
                        orths.append((f, ff))
                    accs = [a.findtext('form') or '' for a in fr.findall('accentuationList/accentuation')]
                    ipas = []
                    for p in fr.findall('pronunciationList/pronunciation'):
                        for f in p.findall('form'):
                            if f.get('script') == 'IPA':
                                ipas.append(f.text or '')
                    for f, ff in orths:
                        out.write('\t'.join([lemma, cat, status, str(freq), feats, msd, f,
                                             str(ff), '|'.join(accs), '|'.join(ipas)]) + '\n')
                kept += 1
            elem.clear()
        print(path, seen, kept, file=sys.stderr, flush=True)
    out.close()


# ---------------------------------------------------------------------------
# generate: notation
# ---------------------------------------------------------------------------

# ć and đ: the letters of names from Croatian, Serbian and Bosnian (Petrović,
# Đorđević), which Slovenian writes as in the source language
LETTERS = set('abcčćdđefghijklmnoprsštuvzž')
ACCENTED = {
    'á': ('a', 'long'), 'à': ('a', 'short'),
    'é': ('e', 'close'), 'ê': ('e', 'open'), 'è': ('e', 'short'),
    'í': ('i', 'long'), 'ì': ('i', 'short'),
    'ó': ('o', 'close'), 'ô': ('o', 'open'), 'ò': ('o', 'short'),
    'ú': ('u', 'long'), 'ù': ('u', 'short'),
    'ŕ': ('r', 'long'),
}
SCHWA = 'ə'
GRAVE = '̀'

# IPA simplification for the alignment: consonants to classes, vowels kept
IPA_MAP = {
    'a': 'a', 'i': 'i', 'u': 'u', 'ɛ': 'E', 'e': 'e', 'ɔ': 'O', 'o': 'o', 'ə': '@',
    'l': 'L', 'w': 'W', 'ʍ': 'W', 'ʋ': 'V', 'v': 'V', 'j': 'J', 'ɪ': 'J', 'ɾ': 'R', 'r': 'R',
    'm': 'M', 'ɱ': 'M', 'n': 'N', 'ŋ': 'N',
}
RELEASE = set('ⁿˡʷʲ')


def simplify_ipa(ipa):
    """IPA to (reduced string, stress index, long set) where stress and
    length refer to vowel positions in the reduced string."""
    out = []
    stress = -1
    longs = set()
    pending_stress = False
    prev_u = False
    for ch in ipa:
        if ch == 'ˈ':
            pending_stress = True
            continue
        if ch == 'ː':
            if out:
                longs.add(len(out) - 1)
            continue
        if ch in RELEASE or ch in '.ˌ':
            continue
        if ch == '̯':      # combining inverted breve below: u̯
            if out and out[-1] == 'u':
                out[-1] = 'W'
                if len(out) - 1 in longs:
                    longs.discard(len(out) - 1)
            continue
        if ch in IPA_MAP:
            sym = IPA_MAP[ch]
        elif ch in 'ptkbdɡgszʃʒfxɣʦʣʧʤcʒhɕʑ':
            sym = 'C'
        else:
            return None
        if pending_stress and sym in 'aiuEeOo@':
            stress = len(out)
            pending_stress = False
        out.append(sym)
    return ''.join(out), stress, longs


def align(letters, reduced):
    """Align the letters of a word with the reduced IPA. Returns a list
    with, for each letter, the reduced symbols it produced (a string), or
    None when the two cannot be aligned.

    Allowed productions:
      a i u -> itself; e -> E e @; o -> O o
      i -> 'iJ' (pacient), 'J' (diphthong offglide, rare)
      r -> R, or '@R' (syllabic)
      l -> L, W; lj -> 'LJ', 'L'; nj -> 'NJ', 'N'
      j -> J, or nothing after l/n (lʲ), J
      v -> V, W, u
      m -> M; n -> N (also M before b/p)
      dž -> C; other consonant -> C
    """
    n = len(letters)
    m = len(reduced)
    # dynamic programming over (letter index, ipa index) with a small set
    # of productions; cost = number of non-default productions
    INF = 10 ** 9
    best = {(0, 0): (0, None)}
    frontier = [(0, 0)]
    prods = {}
    def options(i):
        c = letters[i]
        nxt = letters[i + 1] if i + 1 < n else ''
        o = []
        if c == 'a':
            o = [('a', 0)]
        elif c == 'i':
            o = [('i', 0), ('iJ', 1), ('J', 2)]
        elif c == 'u':
            o = [('u', 0), ('W', 2)]
        elif c == 'e':
            o = [('E', 0), ('e', 0), ('@', 1)]
        elif c == 'o':
            o = [('O', 0), ('o', 0)]
        elif c == 'r':
            o = [('R', 0), ('@R', 1)]
        elif c == 'l':
            o = [('L', 0), ('W', 1)]
            if nxt == 'j':
                o += [('LJ', 0, 2), ('L', 1, 2)]
        elif c == 'n':
            o = [('N', 0), ('M', 1)]
            if nxt == 'j':
                o += [('NJ', 0, 2), ('N', 1, 2)]
        elif c == 'j':
            o = [('J', 0), ('', 2)]
        elif c == 'v':
            o = [('V', 0), ('W', 0), ('u', 1)]
        elif c == 'm':
            o = [('M', 0)]
        elif c == 'd' and nxt == 'ž':
            o = [('C', 0, 2), ('CC', 0, 2)]
        elif c in 'ćđ':
            o = [('C', 0), ('CC', 0)]      # [ʧ] or [tɕ]
        elif c in 'td' and nxt in 'sšzž':
            # t + s is the affricate [ʦ] in the transcription (abonentski)
            o = [('C', 0), ('C', 0, 2)]
        elif c in LETTERS:
            o = [('C', 0)]
        else:
            return []
        return [(p[0], p[1], p[2] if len(p) > 2 else 1) for p in o]
    # DP
    dp = [[(INF, None)] * (m + 1) for _ in range(n + 1)]
    dp[0][0] = (0, None)
    for i in range(n):
        for j in range(m + 1):
            cost, _ = dp[i][j]
            if cost >= INF:
                continue
            for prod, pc, used in options(i):
                k = len(prod)
                if j + k <= m and reduced[j:j + k] == prod and i + used <= n:
                    nc = cost + pc
                    if nc < dp[i + used][j + k][0]:
                        dp[i + used][j + k] = (nc, (i, j, prod, used))
    if dp[n][m][0] >= INF:
        return None
    # backtrack
    result = [''] * n
    i, j = n, m
    while i > 0 or j > 0:
        _cost, back = dp[i][j]
        if back is None:
            return None
        pi, pj, prod, used = back
        result[pi] = prod
        for k in range(1, used):
            result[pi + k] = ''
        i, j = pi, pj
    return result


def notation(orth, accented, ipa, trust_accent=False):
    """The lexicon notation of one form, or None when the form cannot be
    turned into it (foreign letters, inconsistent data). With trust_accent
    (an accentuation corrected by hand) a transcription that cannot be
    aligned with the spelling, or that puts its stress elsewhere, does not
    lose the form: the accent alone gives the notation, without the schwa
    and the [w] that only the transcription shows (Afganistan, whose
    transcription begins [aʋɡ], is Afgánistan), except a final [w], which
    its end still shows (oddal [ɔˈdːau̯], whose dd is one sound, is oddàw)."""
    orth = orth.lower()
    accented = accented.lower()
    if not orth or any(c not in LETTERS for c in orth):
        return None
    # the accented form must spell the same word
    plain = []
    marks = []
    for ch in unicodedata.normalize('NFC', accented):
        if ch in ACCENTED:
            base, kind = ACCENTED[ch]
            plain.append(base)
            marks.append(kind)
        elif ch in LETTERS:
            plain.append(ch)
            marks.append('')
        else:
            return None
    if ''.join(plain) != orth:
        return None
    stressed = [i for i, k in enumerate(marks) if k]
    if not stressed or len(stressed) > 2:
        return None       # no stress (an unaccented name), or more than two
    # A compound with two accents (àbiótski, nàjlépši) keeps both marks; the
    # engine takes the last as the main stress
    simp = simplify_ipa(ipa)
    al = align(orth, simp[0]) if simp is not None else None
    if al is None:
        if not trust_accent:
            return None
        al = [''] * len(orth)       # no schwa, every l by the rules
        if orth[-1] == 'l' and ipa.endswith('u\u032f'):
            al[-1] = 'W'            # but the final [w]
        ipa_stress = -1
    else:
        ipa_stress = simp[1]
    # letter -> position of its first reduced symbol
    pos = []
    p = 0
    for prod in al:
        pos.append(p)
        p += len(prod)
    out = []
    for i, ch in enumerate(orth):
        prod = al[i]
        kind = marks[i]
        if ch == 'e':
            schwa = prod == '@'
            if kind == 'close':
                if schwa and not trust_accent:
                    return None
                out.append('é')
            elif kind == 'open':
                out.append('ê')
            elif kind == 'short':
                out.append(SCHWA + GRAVE if schwa else 'è')
            else:
                out.append(SCHWA if schwa else 'e')
        elif ch == 'o':
            out.append({'close': 'ó', 'open': 'ô', 'short': 'ò'}.get(kind, 'o'))
        elif ch in 'aiu':
            out.append({'long': {'a': 'á', 'i': 'í', 'u': 'ú'}[ch],
                        'short': {'a': 'à', 'i': 'ì', 'u': 'ù'}[ch]}.get(kind, ch))
        elif ch == 'r':
            if kind == 'long':
                out.append('ŕ')
            elif kind == 'short':
                return None
            else:
                out.append('r')
        elif ch == 'l':
            out.append('w' if prod == 'W' else 'l')
        else:
            out.append(ch)
    # consistency: the IPA stress should sit on the accented letter's vowel
    # (or on the schwa of a syllabic r). Of two accents the transcription
    # marks the last as its main stress (géofízičen, Bánjalúka) or the
    # first (nàjrésnejših); either agrees.
    if ipa_stress >= 0 and not trust_accent:
        if not any(pos[si] <= ipa_stress < pos[si] + max(1, len(al[si])) for si in stressed):
            return None
    return ''.join(out)


# ---------------------------------------------------------------------------
# generate: the rules of unstressed endings, mirrored from finish_word()
# ---------------------------------------------------------------------------

def strip_key(note):
    """The spelling an entry is for."""
    out = []
    for ch in unicodedata.normalize('NFC', note):
        if ch in ACCENTED:
            out.append(ACCENTED[ch][0])
        elif ch == SCHWA:
            out.append('e')
        elif ch == GRAVE:
            continue
        elif ch in 'wł':
            out.append('l')
        elif ch in '*':
            continue
        else:
            out.append(ch)
    return ''.join(out)


def ending_by_rule(stem_note, ending):
    """What the engine reads for stem + ending, as notation (the ending is
    unstressed: e and o open, the final -eC schwa, the final l [w])."""
    word = strip_key(stem_note) + ending
    out = list(ending)
    n = len(word)
    # schwa of a final -er -el -en -ek -ec after a consonant, of -ev after k
    # or t (cerkev, molitev; not the genitive plural delavcev) and of -em
    # after z or t (absolutizem, algoritem; not the instrumental delavcem)
    if len(ending) >= 2 and ending[-2] == 'e' and n >= 3 \
            and word[-3] not in 'aeiou' and word[-3] != 'j' \
            and (ending[-1] in 'rlnkc' or (ending[-1] == 'v' and word[-3] in 'kt')
                 or (ending[-1] == 'm' and word[-3] in 'zt')):
        out[-2] = SCHWA
    elif len(ending) == 1 and ending == 'l':
        pass
    # final l after a vowel: [w]; the stress is in the stem, or the stem ends
    # in its stressed vowel and -l is the participle's ending (phonemize())
    if ending.endswith('l') and n >= 2 and (word[-2] in 'aeiu' or out[-2:-1] == [SCHWA]):
        out[-1] = 'w'
    return ''.join(out)


def compress(lemma_forms):
    """Entries for one lemma: (stems, exact) lists of notation strings."""
    forms = {}          # key -> notation
    for orth, note in lemma_forms:
        key = strip_key(note)
        if key != orth:
            continue
        forms.setdefault(key, note)
    if not forms:
        return [], []
    keys = sorted(forms)
    if len(keys) == 1:
        return [], [forms[keys[0]]]
    # the longest common prefix of the spellings
    prefix = keys[0]
    for k in keys[1:]:
        i = 0
        while i < len(prefix) and i < len(k) and prefix[i] == k[i]:
            i += 1
        prefix = prefix[:i]
    # try a stem: the notation of the prefix must be the same in every form,
    # carry the stress, and every ending must read by rule
    if len(prefix) >= 4:
        stem_note = None
        ok = True
        for k in keys:
            note = forms[k]
            # the notation prefix covering the first len(prefix) letters
            count = 0
            cut = 0
            for ch in note:
                if ch == GRAVE:
                    cut += 1
                    continue
                if count == len(prefix):
                    break
                count += 1
                cut += 1
            cand = note[:cut]
            rest = note[cut:]
            if stem_note is None:
                stem_note = cand
            if cand != stem_note or len(k) - len(prefix) > 5:
                ok = False
                break
            if rest != ending_by_rule(stem_note, k[len(prefix):]):
                ok = False
                break
        if ok and stem_note and any(ch in ACCENTED or ch == GRAVE for ch in stem_note):
            return [stem_note + '*'], []
    return [], [forms[k] for k in keys]


# Common words written with a capital inside a sentence without being the
# name spelled like them: God and the Holy Spirit ("v Boga", "Svetega
# Duha" are bogá, duhá, not the names Bógo and Dúh)
COMMON_CAPITALIZED = {'bog', 'duh', 'gospod', 'oče', 'sin', 'mati', 'devica', 'stvarnik'}

MAX_ENDING = 5      # Lexicon::MAX_ENDING (sl/lexicon.rs)

# Readings the dictionaries give otherwise than Sloleks (SSKJ² and
# Slovenski pravopis 2001 on Fran.si), per lemma: a spelling's notation for
# one form, or under '*' the notation of the beginning every form of the
# lemma shares (the rest of the form loses its marks).
CORRECTIONS = {
    # The schwa the dictionaries write and Sloleks's transcription misses
    'danes': {'danes': 'dánəs'},                    # SSKJ² dánes [danəs]
    'razen': {'razen': 'rázən'},                    # SSKJ² rázen [razən]
    'konec': {'konec': 'kônəc'},                    # SSKJ² kônec 3 [konəc]
    'sedemdeset': {'*': 'sédəmdeset'},              # SP sédemdeset [də]
    'osemdeset': {'*': 'ósəmdeset'},                # SSKJ² ósemdeset [osəmdeset]
    'sedemsto': {'*': 'sédəmsto'},
    'osemsto': {'*': 'ósəmsto'},
    # seznam: SSKJ² and SP 2001 allow [sə] and [se]; a Slovenian listener asked
    # for the open e (2026-11-02), so the accent stays and the schwa goes
    'seznam': {'*': 'seznám', 'seznam': 'seznàm'},  # SSKJ² seznàm -áma [səznam in seznam]
    # posodobiti on the i in every form of the verb, as a Slovenian listener
    # asked (2026-11-02 and later), against SSKJ² and SP 2001 posodôbiti -im;
    # the passive participle posodôbljen, which has no i to carry it, stays
    # the dictionaries'
    'posodobiti': {'posodobiti': 'posodobíti', 'posodobit': 'posodobít', 'posodobim': 'posodobím',
                   'posodobiš': 'posodobíš', 'posodobi': 'posodobí', 'posodobiva': 'posodobíva',
                   'posodobita': 'posodobíta', 'posodobimo': 'posodobímo', 'posodobite': 'posodobíte',
                   'posodobijo': 'posodobíjo', 'posodobil': 'posodobíw', 'posodobila': 'posodobíla',
                   'posodobilo': 'posodobílo', 'posodobili': 'posodobíli', 'posodobile': 'posodobíle'},
    # dvopičje, podpičje, tropičje: from 2026-12-09 to 2026-12-30 on the first
    # part alone, as the tester asked then; no longer sure, the tester and the
    # maintainer asked for what the sources say (I-345). SSKJ², SP 2001, Sloleks and
    # OptiLEX: dvópíčje, pòdpíčje, trópíčje, whose main stress the engine
    # puts on the last like that of every word with two; eSSKJ dvópíčje in
    # dvopíčje, but podpíčje alone. None has the first syllable alone, so
    # nothing is corrected.
    # vprašati on its first syllable in every form, as a Slovenian listener
    # asked (2026-11-03): SP 2001 vprášati tudi vprašáti, vprášal -ála tudi
    # vprášala, SSKJ² "tudi vprášala"; Sloleks puts vprašála first for this
    # verb alone and vprášala first for povprašati, izprašati, prašati
    'vprašati': {'vprašala': 'vprášala', 'vprašali': 'vprášali', 'vprašale': 'vprášale',
                 'vprašalo': 'vprášalo'},
    # The teens on their first syllable, the first variant of SSKJ²
    # (dvánajst in dvanájst, pétnajst in petnájst) and the reading users
    # accepted; SP 2001 and Sloleks put the second first
    'dvanajst': {'*': 'dvánajst'},
    'trinajst': {'*': 'trínajst'},
    'štirinajst': {'*': 'štírinajst'},
    'petnajst': {'*': 'pétnajst'},
    'šestnajst': {'*': 'šéstnajst'},
    'sedemnajst': {'*': 'sédəmnajst'},
    'osemnajst': {'*': 'ósəmnajst'},
    'devetnajst': {'*': 'devétnajst'},
    'sedemnajsti': {'*': 'sédəmnajst'},
    'osemnajsti': {'*': 'ósəmnajst'},
}

# The same, for the forms of these words alone: the words that take their stem
# (krepati, Krepša) keep what Sloleks's gives them. The five whose stressed e
# or o neither SSKJ² nor SP 2001 allows as Sloleks has it, and OptiLEX has as
# they do (I-344): gnôjen -jna, snežén -a, brodolómec, krép, polnomóčje.
CORRECTIONS_OF_FORMS = {
    'gnojen': {'*': 'gnôjn'},
    'snežen': {'*': 'snežén'},
    'brodolomec': {'brodolomec': 'brodolóməc', '*': 'brodolómc'},
    'krep': {'*': 'krép'},
    'polnomočje': {'*': 'pownomóč'},
}

# Lemmas whose forms are the reading of their spellings whatever the corpus
# counts of Sloleks say. peti: the ordinal pêti -a -o (SSKJ², SP 2001) shares
# petega, petemu, petima with the participle pét -a -o of péti "to sing" (SP:
# péti -a -o, ~a maša), and Sloleks counts petega 8,496 times for the
# participle and 2,682 times for the ordinal, which cannot be (petega maja,
# do petega leta): the lexicon read pétega, pétemu, pétima next to pêti,
# pêtem, pêtih. A listener's report of 2026-11-17: do petega enajstega with
# both e open.
PREFERRED = {('peti', 'numeral')}

# A passive participle and an adjective in a fleeting -en share the masculine
# nominative: poročèn -êna "married" and poróčen -čna "of a wedding", dolóčen
# -a "determined" and dolóčen -čna "definite" (SP 2001 has both kinds as two
# entries). The participle's e is no schwa, so the two are two lemmas here,
# and the spelling is read as the one more frequent in the corpus. Until
# 2026-12-30 they were one, whose other forms (poročna) made the
# participle's e a schwa too, stressed: [pɔrɔˈtʃən] (I-343). Where the counts
# go against what the word is in a text: the adjectives below say what
# something is like (Točen čas, Kraj je odročen), and the participles stand
# beside an adjective that has only a definite form (napadni, stepni).
ADJECTIVE_IN_EN = {'viden', 'točen', 'močen', 'sovražen', 'mučen', 'dolžen', 'pobožen', 'korajžen',
                   'odročen', 'snažen'}
PARTICIPLE_IN_EN = {'obseden', 'dovršen', 'napaden', 'stepen'}

# The numerals seven and eight inside a word: sédemdeset, ósemlétnik [sedəm],
# [osəm] (SSKJ²), and osemeniti "inseminate" is no numeral
SEVEN_EIGHT = re.compile(r'(?:.*in|deset|sto|tisoč)?(?:sed|os)em(?!e)')

PLAIN_OF = {'á': 'a', 'à': 'a', 'é': 'e', 'ê': 'e', 'è': 'e', 'í': 'i', 'ì': 'i',
            'ó': 'o', 'ô': 'o', 'ò': 'o', 'ú': 'u', 'ù': 'u', 'ŕ': 'r'}


def letter_spans(note):
    """The characters of a notation grouped per letter of the spelling (a
    letter and the grave that may follow it)."""
    spans = []
    for ch in note:
        if ch == GRAVE and spans:
            spans[-1] += ch
        else:
            spans.append(ch)
    return spans


def correct(lemma, orth, note, corrections=CORRECTIONS):
    """A form's notation with CORRECTIONS applied, or CORRECTIONS_OF_FORMS."""
    fix = corrections.get(lemma.lower())
    if not fix:
        return note
    if orth in fix:
        return fix[orth]
    if '*' in fix:
        head = fix['*']
        plain = strip_key(head)
        if orth.startswith(plain):
            rest = letter_spans(note)[len(plain):]
            return head + ''.join(PLAIN_OF.get(sp[0], sp[0]) for sp in rest)
    return note


def read_sounds(path):
    """slovenian_sounds.tsv: lemma -> its spelling with ə for the schwa Sloleks
    writes as a full e, and w or ł for an l before a consonant."""
    words = {}
    with open(path, encoding='utf-8') as f:
        for line in f:
            if line.strip() and not line.startswith('#'):
                lemma, spelled, _source = line.rstrip('\n').split('\t')
                if len(spelled) != len(lemma) or any(s != c and (s, c) not in ((SCHWA, 'e'), ('w', 'l'), ('ł', 'l'))
                                                     for s, c in zip(spelled, lemma)):
                    sys.exit('slovenian_sounds.tsv: ' + spelled + ' does not spell ' + lemma)
                words[lemma] = spelled
    return words


SOUNDS = read_sounds(os.path.join(os.path.dirname(os.path.abspath(__file__)), 'slovenian_sounds.tsv'))


def mark_sounds(lemma, orth, note):
    """A form's notation with the schwas and the l of its lemma (SOUNDS, and the
    second e of the numerals sedem and osem), at the same letters of every
    form that begins like the lemma: tèmen [təmən], temnêjši [təmnejši],
    najtemnejši. An e with an accent of its own that is no schwa's (déžen
    "hogweed" beside dèžen "of rain") stays, and so does an l before a vowel
    (bôwna, bolán; brálec, brawca)."""
    lemma = lemma.lower()
    spelled = SOUNDS.get(lemma, lemma)
    m = SEVEN_EIGHT.match(lemma)
    if m:       # sedemstopenjski has two
        spelled = spelled[:m.end() - 2] + SCHWA + spelled[m.end() - 1:]
    if spelled == lemma:
        return note
    skip = 3 if orth.startswith('naj') and not lemma.startswith('naj') else 0
    spans = letter_spans(note)
    if len(spans) != len(orth):
        return note
    for at, ch in enumerate(spelled):
        i = skip + at
        if ch == lemma[at] or orth[skip:i + 1] != lemma[:at + 1]:
            continue
        if ch in 'wł':
            if i + 1 < len(orth) and orth[i + 1] not in 'aeiouj':
                spans[i] = ch
        elif spans[i] == 'e':
            spans[i] = SCHWA
        elif spans[i] in ('è', 'e' + GRAVE):
            spans[i] = SCHWA + GRAVE
    return ''.join(spans)


def mark_fleeting_e(orth, note, orths, cat):
    """The e of a last syllable that the other forms of the word (orths)
    drop (rékel rêkla, začétek začétka, hláden hládna, septêmber
    septêmbra, cérkev cérkve, vès vsà) is the schwa (SP 2001, § 1061);
    Sloleks's transcription writes it only for some words. Of a verb only
    the participle in -el has one (črkujem is not črkujmo's). Returns the
    notation with that e as ə."""
    n = len(orth)
    if cat == 'verb' and not orth.endswith('el'):
        return note
    if n >= 3 and orth[-2] == 'e' and orth[-1] not in 'aeiouj' and orth[-3] not in 'aeiou':
        dropped = orth[:-2] + orth[-1]
        if any(o.startswith(dropped) and len(o) > len(dropped) and o[len(dropped)] in 'aeiou'
               for o in orths):
            spans = letter_spans(note)
            e = spans[n - 2]
            if e == 'e':
                spans[n - 2] = SCHWA
            elif e in ('è', 'e' + GRAVE):
                spans[n - 2] = SCHWA + GRAVE
            note = ''.join(spans)
    return note


def norm(note):
    """A notation as compared by the check below: an l that the rules read
    as [w] anyway is not a difference."""
    return note.replace('w', 'l').replace('ł', 'l')


def loses_inner_l(got, note):
    """A form of SOUNDS whose l before a consonant the lookup leaves to the rule."""
    got, note = letter_spans(got), letter_spans(note)
    return len(got) == len(note) and any(n in ('w', 'ł') and g != n for g, n in list(zip(got, note))[:-1])


def loses_final_w(got, note):
    """A form whose transcription ends in [w] while the lookup gives a notation
    l after a stress on the last vowel of a word of two or more syllables,
    which finish_word() of sl/phonemize.rs reads as [l], as in the loanwords (hotél, kanál): the
    stem of the participle's other forms, sledíl* of sledíla, reads sledil so.
    The form must be listed, with its w. norm() would hide the difference."""
    if not note.endswith('w') or not got.endswith('l') or len(got) < 2:
        return False
    before = got[:-1]
    stressed = before[-1] == GRAVE or (before[-1] in ACCENTED and before[-1] not in 'aeiou')
    # the syllables, the syllabic r among them (trdíl has two, zavŕl two)
    plain = [PLAIN_OF.get(ch, ch) for ch in before if ch != GRAVE]
    vowels = 'aeiouə'
    nuclei = sum(1 for k, ch in enumerate(plain)
                 if ch in vowels or (ch in 'rŕ' and (k == 0 or plain[k - 1] not in vowels)
                                     and (k + 1 == len(plain) or plain[k + 1] not in vowels)))
    return stressed and nuclei >= 2


def hand_entries(source_path):
    """The hand-written entries of sl/lexicon.rs (HAND_ENTRIES), as
    Lexicon::add() reads them: (exact, stems), spelling -> notation."""
    src = open(source_path, encoding='utf-8').read()
    body = src[src.index('const HAND_ENTRIES: &[&str] = &['):]
    body = re.sub(r'//[^\n]*', '', body[:body.index('\n];')])
    if '\\' in body:
        sys.exit('HAND_ENTRIES: an escape in a string; this script reads the strings as they are written')
    exact, stems = {}, {}
    for entry in re.findall(r'"([^"]*)"', body):
        entry = unicodedata.normalize('NFC', entry)
        if '|' in entry:
            parts = entry.split('|')
            if '=' in parts[0]:
                # spelling=pronunciation|ending: the ending on both sides
                spelling, pron = parts[0].split('=', 1)
                forms = [spelling + p.rstrip('*') + '=' + pron + p for p in parts[1:]]
            else:
                forms = [parts[0] + p for p in parts[1:]]
        else:
            forms = [entry]
        for form in forms:
            stem = form.endswith('*')
            if stem:
                form = form[:-1]
            if '=' in form:
                spelling, form = form.split('=', 1)
                key = strip_key(spelling)
            else:
                key = strip_key(form)
            (stems if stem else exact)[key] = form
    return exact, stems


# The surnames in -ović, -ević (-ovič, -evič, -ovic, -evic): Petrović,
# Petroviča, Petrovićem, Petrovićeva. The front end stresses them on the
# syllable before the suffix (Pétrović, Stojánović, Milóšević: the first
# syllable when there are three), whatever stem of the lexicon they begin
# with: vic_surname() of sl/phonemize.rs mirrors this.
VIC_SUFFIXES = ('ović', 'ovič', 'ovic', 'ević', 'evič', 'evic')
VIC_ENDINGS = sorted(('', 'a', 'u', 'em', 'om', 'i', 'e', 'ev', 'ih', 'ema', 'ama', 'eva', 'evo',
                      'evi', 'eve', 'evega', 'evemu', 'evem', 'evih', 'evim', 'evimi'),
                     key=len, reverse=True)


def vic_surname(word):
    """Where the -ović of such a surname begins in the word, or -1."""
    for ending in VIC_ENDINGS:
        if not word.endswith(ending):
            continue
        core = word[:len(word) - len(ending)]
        if len(core) >= 5 and core.endswith(VIC_SUFFIXES):
            return len(core) - 4
    return -1


# ---------------------------------------------------------------------------
# generate: the names of places of Slovenski pravopis 2001
# ---------------------------------------------------------------------------

PLACE_INFLECTIONS = {'a', 'e', 'i', 'u', 'o', 'ov', 'ev', 'ega', 'ih', 'em', 'om'}
SOFT_ENDS = ('c', 'č', 'ć', 'j', 'š', 'ž')


def plain_word(word):
    """An accented word's letters without the marks, lowercase; of a
    notation the spelling it is for (ə as e, ł as l)."""
    return ''.join(ACCENTED[ch][0] if ch in ACCENTED else {SCHWA: 'e', 'ł': 'l'}.get(ch, ch)
                   for ch in unicodedata.normalize('NFC', word.lower()) if ch != GRAVE)


def unaccented(word):
    return ''.join(ACCENTED[ch][0] if ch in ACCENTED else ch
                   for ch in unicodedata.normalize('NFC', word) if ch != GRAVE)


def place_genitive(word, token):
    """The genitive of an accented nominative as SP 2001 writes it: '~' the
    same, a whole form, or an ending that is appended (Kránj -a), replaces
    the final vowel (Ljubljána -e, Kŕško -ega) or replaces the end of the
    word from the last occurrence of its first letter (Kóper -pra, Trbôvlje
    -velj, Grádec -dca); an accented ending takes the accent (Bôhinj -hínja
    Bohínja, Domžále -ál). A genitive without an ending (of a plural name
    in -e, -a, -i) replaces the end of the stem, the word without its last
    vowel: the tail the ending repeats (Ráteče -eč Ráteč, Hrpélje -élj
    Hrpélj), or that tail with the ending's fleeting vowel put in (Répnje
    -enj Répenj, Žáblje -elj Žábelj, Podbrézje -ij Podbrézij)."""
    if token == '~':
        return word
    if token.startswith('~') and len(token) > 1:
        token = '-' + token[1:]             # Stári Tŕg: ~ega ~a for -ega -a
    if not token.startswith('-'):
        # A whole form (Pámeče Pámeč); one that does not begin as the
        # nominative does is no genitive of it (Dédek Mràz)
        return token if plain_word(token)[:2] == plain_word(word)[:2] else None
    ending = token[1:]
    pe, pw = plain_word(ending), plain_word(word)
    if not pe or not pw or not pe.isalpha():
        return None                         # an indeclinable name (Mêri --)
    word = unicodedata.normalize('NFC', word)
    ending = unicodedata.normalize('NFC', ending)
    bare = False
    if pe in PLACE_INFLECTIONS:
        k = len(word) - 1 if pw[-1] in 'aeiou' else len(word)
    elif pe[0] in 'jt' and pe[1:] in PLACE_INFLECTIONS:
        k = len(word)                       # Kozár -ja, Švájncer -ja, Jóže -ta
    else:
        # The last occurrence of the ending's first letter is the wrong
        # place where the nominative's own ending is that letter (Ráteče -eč
        # gave "rátečeč") and there is none where the ending opens with a
        # fleeting vowel the nominative lacks (Podbrézje -ij gave
        # "podbrézjeij"): 15 genitives were not words until 2026-11-18
        stem = pw[:-1] if pw[-1] in 'aeiou' else pw
        bare = pw[-1] in 'aeiou' and pe[-1] not in 'aeiou'
        if bare and stem.endswith(pe):
            k = len(stem) - len(pe)
        elif bare and pe[0] in 'aeiou' and len(pe) > 1 and stem.endswith(pe[1:]):
            k = len(stem) - len(pe) + 1
        else:
            k = pw.rfind(pe[0])
            k = k if k > 0 else len(word)
    base = word[:k]
    if any(ch in ACCENTED for ch in ending):
        genitive = unaccented(base) + ending
    else:
        # The accent in the replaced part moves to the same letter of the
        # ending (Škofíje -ij: Škofíj)
        for o, ch in enumerate(word[k:]):
            if ch in ACCENTED and o < len(ending) and ending[o] == ACCENTED[ch][0]:
                ending = ending[:o] + ch + ending[o + 1:]
        genitive = base + ending
    return bare_genitive_sounds(genitive, stem) if bare else genitive


def bare_genitive_sounds(genitive, stem):
    """The sounds of a genitive without an ending that the spelling does not
    show, in the lexicon's notation. The vowel put between the last
    consonants of the stem is fleeting: an unaccented e is a schwa. SP
    2001 says so in the entry, in brackets the file of names does not
    carry (Répnje -enj [pə], Žáblje -elj [bə], Kôtlje -telj [tə], Pékre
    -ker [kə], Trbôvlje -velj [və]), and the hand-accented Sloleks has the
    same (Trbôvelj [təɾˈbɔːʋəlʲ], Cérkelj [ˈʦeːɾkəlʲ], the common čéšenj
    [ˈʧeːʃənʲ], ôken, písem); Kôtelj, Péker, Móšenj had the full e of the
    spelling. An i is an i (Gôrij, Podbrézij: no bracket in SP), an
    accented one a full vowel (Cerkèlj). An l after that schwa stays [l],
    as in every genitive plural (SP Déskle -kel [kə], with no [u̯];
    Sloleks ígel [ˈiːɡəl], škátel [ˈʃkaːtəl]; FINAL_L): the word only
    looks like a participle (Déskel had been read with [w])."""
    plain = plain_word(genitive)
    if len(plain) == len(genitive) == len(stem) + 1:
        at = next((j for j in range(len(stem)) if plain[j] != stem[j]), len(stem))
        if genitive[at] == 'e':
            genitive = genitive[:at] + SCHWA + genitive[at + 1:]
            if genitive.endswith(SCHWA + 'l'):
                genitive = genitive[:-1] + 'ł'
    return genitive


def place_forms(head, genitive, gender, extra, ambiguous):
    """The case forms of one name of SP 2001 (the singular, or the plural
    of a plural name; the accusative is the nominative or a form already
    listed), per word: (spelling, notation, the nominative's spelling,
    whether it is a word after the first). The oblique cases keep the
    accent of the genitive (masculine and neuter) or the nominative
    (feminine). A word of a plural name with the genitive in -ih is an
    adjective and declined as one (Vélike Lášče -ih: Vélikim, Vélikimi; it
    had the noun's -am, -ah, -ami until 2026-11-18, "vélikah", "bélami")."""
    words = head.split()
    tokens = genitive.split()
    plural = 'mn.' in gender
    kind = gender[:1]
    skip = set(ambiguous.split())
    out = []
    for i, word in enumerate(words):
        if word in skip:
            continue
        accents = sum(1 for ch in unicodedata.normalize('NFC', word.lower()) if ch in ACCENTED)
        if accents == 0 or accents > 2:
            continue                # a preposition (ob, pri, na) or a malformed word
        nom = unicodedata.normalize('NFC', word.lower())
        token = tokens[i] if i < len(tokens) else '~'
        forms = [nom]
        gen = place_genitive(nom, token.lower())
        if token != '~' and gen:
            pn, pg = plain_word(nom), plain_word(gen)
            # A genitive has the consonants of its nominative, and after
            # them at most the one of -ja, -ta, -ih, -ega, -ev: anything
            # else is an ending put in the wrong place ("rátečeč")
            cn, cg = (''.join(ch for ch in p if ch not in 'aeiou') for p in (pn, pg))
            if cg != cn and not (cg[:-1] == cn and cg[-1] in 'jthgv'):
                sys.exit('a name of Slovenski pravopis: %s %s gives the genitive "%s"' % (word, token, gen))
            forms.append(gen)
            if pg.endswith('ega'):                      # Nôvo -ega, Kŕško -ega, Zgórnji -ega
                stem = gen[:-3]
                forms += [stem + 'emu', stem + 'em', stem + 'im']
            elif plural and pg.endswith('ih'):          # Vélike -ih, Górnji -ih: an adjective
                stem = gen[:-2]
                forms += [stem + 'im', stem + 'imi']
                if kind == 'm':
                    forms.append(stem + 'e')            # v Górnje Petróvce
            elif plural and kind == 'ž':                # Trbôvlje -velj, Domžále -ál
                stem = nom[:-1] if pn.endswith(('e', 'i')) else nom
                if nom[-1] in ACCENTED:                 # Lescè Lèsc, v Lescáh
                    forms += [stem + 'ám', stem + 'áh', stem + 'ámi']
                else:
                    forms += [stem + 'am', stem + 'ah', stem + 'ami']
            elif plural and kind == 'm':                # Hotíči -ev
                stem = nom[:-1] if pn.endswith('i') else nom
                soft = plain_word(stem).endswith(SOFT_ENDS)
                forms += [stem + ('em' if soft else 'om'), stem + 'e', stem + 'ih']
            elif plural and kind == 's':                # Brda -ŕd
                stem = nom[:-1] if pn.endswith(('a', 'e')) else nom
                forms += [stem + 'om', stem + 'ih', stem + 'i']
            elif pn.endswith('a') and pg.endswith('e'):  # Ljubljána -e, Magájna -e (m)
                stem = nom[:-1]
                forms += [stem + 'i', stem + 'o']
                if any(plain_word(e) == plain_word(stem + 'em') for e in extra.split()):
                    forms.append(stem + 'em')           # na Gorénjskem
            elif kind == 'ž' and pn.endswith('ev') and pg.endswith('ve'):
                stem = gen[:-1]                         # Lókev -kve: Lókvi, Lókvijo
                forms += [stem + 'i', stem + 'ijo']
            elif kind == 'ž' and pn[-1] not in 'aeiou' and pg.endswith('i'):
                if gen[-1] in ACCENTED:                 # Vás -í: vasjó
                    forms += [unaccented(nom) + 'jó']
                else:                                   # a feminine of the i-declension
                    forms += [nom + 'jo']
            elif kind in 'ms' and pg.endswith('a'):     # Kránj -a, Cêlje -a, Grádec -dca
                stem = gen[:-1]
                soft = plain_word(stem).endswith(SOFT_ENDS)
                forms += [stem + 'u', stem + ('em' if soft else 'om')]
            elif kind == 'm' and pg.endswith('u') and gen[-1] in ACCENTED:
                soft = pn.endswith(SOFT_ENDS)           # Grád -ú: grádu, grádom
                forms += [nom + 'u', nom + ('em' if soft else 'om')]
        for form in forms:
            accents = sum(1 for ch in form if ch in ACCENTED)
            if 1 <= accents <= 2 and all(ch in LETTERS or ch in ACCENTED or ch in (SCHWA, 'ł') for ch in form):
                out.append((plain_word(form), form, plain_word(nom), i > 0))
    return out


def read_places(paths):
    """spelling -> (notation, the nominatives of the words it is a form of)
    of the names of places and persons of SP 2001, without the spellings
    two names read differently; the spellings of the words after the first
    of a name (Sóbota of Múrska Sóbota); and the nominatives of the words
    that stand before another accented word of their name, its adjective
    (Vélika of Vélika planína; not Zagórje of Zagórje ob Sávi, whose next
    word is a preposition, and not a name of one word, Kózje, Jezêrsko)."""
    def accented(word):
        return 1 <= sum(1 for ch in unicodedata.normalize('NFC', word.lower()) if ch in ACCENTED) <= 2

    readings = defaultdict(set)
    tails = set()
    attributes = set()
    lines = []
    for path in paths:
        if os.path.exists(path):
            lines += open(path, encoding='utf-8').readlines()
    for line in lines:
        if line.startswith('#') or not line.strip():
            continue
        parts = line.rstrip('\n').split('\t')
        parts += [''] * (6 - len(parts))
        _name, head, genitive, gender, extra, ambiguous = parts[:6]
        for spelling, note, nominative, tail in place_forms(head, genitive, gender, extra, ambiguous):
            readings[spelling].add((note, nominative))
            if tail:
                tails.add(spelling)
        words = head.split()
        attributes |= {plain_word(word) for word, after in zip(words, words[1:]) if accented(word) and accented(after)}
    return {sp: (next(iter(notes))[0], frozenset(n for _note, n in notes))
            for sp, notes in readings.items() if len({note for note, _n in notes}) == 1}, tails, attributes


# The endings of the declension of nouns and adjectives and of the
# possessive adjectives of names:
# a capitalized word inside a clause takes a stem of the lexicon only with
# one of them (NAME_ENDINGS and declension_ending() of sl/phonemize.rs, the
# same list)
NAME_ENDINGS = {'evimi', 'ovimi', 'inimi', 'evega', 'ovega', 'inega', 'evemu', 'ovemu', 'inemu',
                'evem', 'ovem', 'inem', 'evih', 'ovih', 'inih', 'evim', 'ovim', 'inim',
                'eva', 'evo', 'evi', 'eve', 'ova', 'ovo', 'ovi', 'ove', 'ina', 'ino', 'ini', 'ine',
                'ega', 'emu', 'imi', 'ima',
                'ama', 'ami', 'ema', 'oma', 'ah', 'am', 'em', 'om', 'ih', 'im', 'ov', 'ev', 'in',
                'ijo', 'jo', 'a', 'e', 'i', 'o', 'u', ''}


LONG_CLOSE = {'a': 'á', 'e': 'é', 'i': 'í', 'o': 'ó', 'u': 'ú'}


def l_suffix(stem_note, ending):
    """stress_derived_l_suffix() of sl/phonemize.rs: a stem ending in
    a vowel before -lc, -lk, -ln, -ls, -lt (bralec, napajalnik) carries the
    stress on that vowel, long (and close), wherever its own was; before
    -lišč on the i (gledalíšče), also after a stem that ends in the l
    (mirovál + išče). Returns the stem's notation and the ending's (None:
    by the rules)."""
    spans = letter_spans(unicodedata.normalize('NFC', stem_note))
    plain = [PLAIN_OF.get(sp[0], sp[0]) + sp[1:].replace(GRAVE, '') for sp in spans]
    # read_notation() of the engine reads ə as e and w, ł as l
    letters = [{'ə': 'e', 'w': 'l', 'ł': 'l'}.get(x, x) for x in plain]
    if ending.startswith('išč') and len(letters) >= 2 and letters[-1] == 'l' and letters[-2] in LONG_CLOSE:
        return ''.join(plain), 'í' + ending[1:]
    if len(ending) < 2 or ending[0] != 'l':
        return stem_note, None
    if not plain or plain[-1] not in LONG_CLOSE:
        return stem_note, None
    if ending.startswith('lišč'):
        return ''.join(plain), 'lí' + ending[2:]
    if ending[1] not in 'cknst':
        return stem_note, None
    plain[-1] = LONG_CLOSE[plain[-1]]
    return ''.join(plain), None


def ir_suffix(stem_note, ending):
    """stress_derived_ir_suffix() of sl/phonemize.rs: a stem ending in a
    consonant before the suffix of a verb in -írati (resèt + iraj) gives its
    stress to that í. Returns the stem's notation with the í, or None."""
    if len(ending) < 3 or not ending.startswith('ir') or ending[2] not in 'aeuoj':
        return None
    spans = letter_spans(unicodedata.normalize('NFC', stem_note))
    plain = [PLAIN_OF.get(sp[0], sp[0]) + sp[1:].replace(GRAVE, '') for sp in spans]
    if not plain or plain[-1] in LONG_CLOSE:
        return None
    return ''.join(plain) + 'í'


def declension_ending(ending):
    """An ending of NAME_ENDINGS, also after one consonant: the j or t of
    names in -r and -e (Cánkarjev, Jóžetov), the consonant after a fleeting
    e (Koróšca, Júpitrov, Štúkljem)."""
    if ending in NAME_ENDINGS:
        return True
    consonants = 2 if ending.startswith(('lj', 'nj')) else 1
    return len(ending) > consonants and ending[0] not in 'aeiou' \
        and ending[consonants:] in NAME_ENDINGS


class Reader:
    """The built-in lexicon as lexicon_reading() of sl/phonemize.rs looks a
    word up, through Lexicon::find_exact() and find_stem() of sl/lexicon.rs:
    the hand entries, then the table; for stems the longest one the word
    starts with, the hand's first at each length, followed by an ending of
    up to five letters read by the rules of unstressed endings. Simpler
    than the engine in three places, each of which only lists a form whole
    that the engine would have read anyway: a word in -ović takes no stem
    here whatever its letters (the engine: only a capitalized word or one
    with ć or đ), a stem that ends in a schwa is not restressed before -lc,
    -lnik (l_suffix() below), and a compound numeral is not read from its
    parts (split_compound_numeral())."""
    def __init__(self, hand_exact, hand_stems, exact, stems):
        self.hand_exact = hand_exact
        self.hand_stems = hand_stems
        self.exact = exact
        self.stems = stems

    def read(self, word, name=False):
        """(notation, decided by a hand entry) or (None, False). `name`: a
        word with a capital inside a clause, which takes a stem only with
        an ending of NAME_ENDINGS."""
        if word in self.hand_exact:
            return self.hand_exact[word], True
        if word in self.exact:
            return self.exact[word], False
        if vic_surname(word) >= 0:
            return None, False      # the front end's rule, not the stems
        n = len(word)
        shortest = max(n - MAX_ENDING if n > MAX_ENDING else 1, 2)
        for length in range(n, shortest - 1, -1):
            for table, hand in ((self.hand_stems, True), (self.stems, False)):
                if name and not declension_ending(word[length:]):
                    continue
                stem = table.get(word[:length])
                if stem is not None:
                    moved = ir_suffix(stem, word[length:])
                    if moved is not None:
                        return moved + ending_by_rule(moved, word[length + 1:]), hand
                    stem, ending = l_suffix(stem, word[length:])
                    return stem + (ending or ending_by_rule(stem, word[length:])), hand
        return None, False


def build(forms_path, manual_min, auto_min, form_min):
    """The reading of every spelling (by its most frequent form) and the
    stems, from the Sloleks forms: (lemma count, truth, stems)."""
    genitive_plural = defaultdict(int)      # spelling -> ff of its nouns' genitive plurals
    masculine_plural = defaultdict(int)     # ... of masculine nouns' plurals in -i (naglasi)
    nominal_forms = defaultdict(int)        # ... of its nouns', adjectives' and adverbs' forms
    written_small = defaultdict(int)        # ... of the forms of lemmas written small (every one)
    lemmas = {}         # (lemma, cat) -> dict(freq, forms{orth: [note, ff, graded, proper]})
    skipped = 0
    with open(forms_path, encoding='utf-8') as f:
        for line in f:
            parts = line.rstrip('\n').split('\t')
            if len(parts) < 10:
                continue
            lemma, cat, status, freq, _feats, msd, orth, ff, accs, ipas = parts[:10]
            freq = int(freq)
            ff = int(ff)
            # A common word, whatever its frequency: not a name, nor a word
            # made of one and written with a capital (the possessive Krístin,
            # Krístina "Krista's", beside the name Kristína)
            if lemma[:1].islower() and 'type=proper' not in _feats:
                written_small[orth.lower()] += ff
            # A form whose stress OptiLEX gives or confirms (OPTILEX, written
            # by slovenian_optilex.py merge) is taken like a hand-accented one
            if status in ('MANUAL', 'OPTILEX'):
                if freq < manual_min:
                    continue
            elif freq < auto_min:
                continue
            if not accs or not ipas:
                continue
            orth = orth.lower()
            proper = msd.startswith('Sl')
            # The neural network's accents of the surnames in -ović are
            # mostly wrong (Akrapóvič, Laškevíč): the front end's rule reads
            # them as the hand-corrected ones are (Pétrovič, Stojánović)
            if proper and status != 'MANUAL' and vic_surname(lemma.lower()) >= 0:
                continue
            # A form with two spellings (mesca, meseca) lists the accents
            # and transcriptions of both: take the first that spells this
            # one. Of two accentuations (dežjù, dèžju) the one its
            # transcription agrees with; a hand-corrected accent whose
            # transcription agrees with none still gives the form.
            note = None
            ipa_list = ipas.split('|')
            for trust in ((False, True) if status == 'MANUAL' else (False,)):
                for k, acc in enumerate(accs.split('|')):
                    note = notation(orth, acc, ipa_list[min(k, len(ipa_list) - 1)], trust)
                    if note is not None and strip_key(note) == orth:
                        break
                    note = None
                if note is not None:
                    break
            if note is None:
                skipped += 1
                continue
            # A participle is a lemma of its own beside the adjective spelled
            # like it (ADJECTIVE_IN_EN)
            kind = 'participle' if cat == 'adjective' and msd.startswith('Pd') else cat
            entry = lemmas.setdefault((lemma, kind), {'freq': freq, 'forms': {}})
            # Comparatives and superlatives (lepši, najlepši, nàjpopôlnejši)
            # are not part of the adjective's stem: listed on their own when
            # frequent. The degree is the third letter of the JOS tag (Ppn...
            # positive, Ppp... comparative, Pps... superlative); the second is
            # the type, and until 2026-10-30 this tested it, so possessive
            # adjectives (Psnm...) were taken for graded ones and superlatives
            # were not
            graded = cat == 'adjective' and len(msd) > 2 and msd[2] in 'ps'
            # One spelling may be two forms of the word read differently
            # (lásti the dative, lastí the genitive of lást). The word class
            # of the form: V a verb's form other than the participle, P the
            # l-participle, N a noun, an adjective or an adverb, '' the rest
            if msd.startswith('Gg'):
                word_class = 'P' if msd[3:4] == 'd' else 'V'
            elif msd.startswith(('S', 'P', 'R')) and not msd.startswith('Sl'):
                word_class = 'N'
                # A noun's genitive plural in -l (obvestíl, vozíl, sêdel)
                if msd.startswith('So') and msd[3:5] == 'mr':
                    genitive_plural[orth] += ff
                # A masculine noun's nominative or instrumental plural
                # (naglási, z naglási)
                if msd.startswith('Somm') and msd[4:5] in ('i', 'o'):
                    masculine_plural[orth] += ff
                nominal_forms[orth] += ff
            else:
                word_class = ''
            form = entry['forms'].setdefault(orth, {}).setdefault(
                (note, word_class), [0, graded, proper, False])
            form[0] += ff
            if status == 'MANUAL':
                form[3] = True
    print('lemmas', len(lemmas), 'forms skipped', skipped, file=sys.stderr)

    # The readings of every spelling, weighted by the corpus frequency of
    # the form (Gigafida 2.0, given by Sloleks for every form): a spelling
    # shared by two words is read as its more frequent form, not as the
    # form of the more frequent lemma. The adjective vesél is more frequent
    # than the verb veselíti, but veselím "I look forward" is eight times
    # as frequent as the adjective's vesélim. A proper name is read only
    # where no common word is spelled like it: the lexicon is looked up
    # without the capital, and the common word (sobóta, jeléna) is the one
    # spelled small; a capital gets the name from the tables of names
    # (Múrska Sóbota, Jêlena), names_w below.
    weight = defaultdict(dict)      # spelling -> notation -> [weight, lemma freq]
    proper_weight = defaultdict(dict)
    names_w = defaultdict(lambda: defaultdict(int))     # spelling -> notation -> hand-accented name's ff
    names_lemma = {}                                    # (spelling, notation) -> a name; spelling -> all
    note_lemma = {}                                     # (spelling, notation) -> the commonest lemma
    common_w = defaultdict(int)                         # spelling -> ff of the common words' forms
    adjective_w = defaultdict(int)                      # ... of the adjectives' among them
    inner_l = set()                                     # the forms of SOUNDS with an l before a consonant
    unnamed = set()                                     # spellings of COMMON_CAPITALIZED
    by_class = defaultdict(lambda: defaultdict(lambda: defaultdict(int)))
    listed = []                     # per lemma: (freq, [(orth, note)]) for the stems
    together = {}                   # the lemmas with the participles back at their adjectives
    for (lemma, cat), entry in lemmas.items():
        orths = entry['forms'].keys()
        word = together.setdefault((lemma, 'adjective' if cat == 'participle' else cat),
                                   {'freq': entry['freq'], 'forms': {}, 'orths': set()})
        word['orths'].update(orths)
        for orth, readings in entry['forms'].items():
            for (note, word_class), (ff, graded, proper, manual) in readings.items():
                # The rare forms (the dual, the rarer cases) are left to the
                # stems and the rules, but for the words of SOUNDS, which the
                # stems do not have
                preferred = (lemma, cat) in PREFERRED or (orth == lemma and (
                    (cat == 'adjective' and lemma in ADJECTIVE_IN_EN)
                    or (cat == 'participle' and lemma in PARTICIPLE_IN_EN)))
                rare = ff < form_min and orth != lemma.lower() and not preferred
                if (rare and lemma.lower() not in SOUNDS) or (graded and ff < 20):
                    continue
                if not graded and not rare:
                    counts = word['forms'].setdefault(orth, {})
                    counts[(note, word_class)] = counts.get((note, word_class), 0) + ff
                note = mark_sounds(lemma, orth, correct(lemma, orth, mark_fleeting_e(orth, note, orths, cat)))
                note = correct(lemma, orth, note, CORRECTIONS_OF_FORMS)
                if any(ch in 'wł' for ch in SOUNDS.get(lemma.lower(), '')):
                    inner_l.add(orth)
                w = (proper_weight if proper else weight)[orth].setdefault(note, [0, 0])
                w[0] += ff + (10 ** 9 if preferred else 0)
                if entry['freq'] >= w[1]:
                    note_lemma[(orth, note)] = lemma.lower()
                w[1] = max(w[1], entry['freq'])
                if proper:
                    if manual:
                        names_w[orth][note] += ff
                        names_lemma.setdefault(orth, set()).add(lemma.lower())
                        names_lemma.setdefault((orth, note), lemma)
                else:
                    common_w[orth] += ff
                    if cat in ('adjective', 'participle'):
                        adjective_w[orth] += ff
                    if lemma in COMMON_CAPITALIZED:
                        unnamed.add(orth)
                if word_class and not proper:
                    by_class[orth][word_class][note] += ff
    # The stems are Sloleks's own, without the marks of SOUNDS, the split
    # participles and CORRECTIONS_OF_FORMS: a form that then reads otherwise is
    # listed, and a word no table has (Menkov, Krepša, poučujoč) is read by the
    # stem it had. With the schwa in the stem of menek Menkov had one.
    for (lemma, cat), word in together.items():
        forms = []
        for orth, readings in word['forms'].items():
            note = max(readings.items(), key=lambda kv: kv[1])[0][0]
            forms.append((orth, correct(lemma, orth, mark_fleeting_e(orth, note, word['orths'], cat))))
        listed.append((word['freq'], forms))
    for orth, rs in proper_weight.items():
        if orth not in weight:
            weight[orth] = rs
    truth = {orth: max(rs.items(), key=lambda kv: (kv[1][0], kv[1][1]))[0]
             for orth, rs in weight.items()}

    stems = {}          # key -> (lemma freq, notation without the '*')
    for freq, forms in listed:
        s, _e = compress(forms)
        for note in s:
            key = strip_key(note)
            if key not in stems or stems[key][0] < freq:
                stems[key] = (freq, note[:-1])
    stems = {key: note for key, (_freq, note) in stems.items()}

    # The spellings that are a verb's form in one reading and a noun's, an
    # adjective's or an adverb's in another, read differently (veselí and
    # veséli, letí and léti, vôzil and vozíl), both readings at least 20
    # times in the corpus: the front end picks one by the words around it.
    # An l-participle and a noun read differently also when only the final
    # l differs: [w] in the participle, [l] in the noun (predáw and predál;
    # a listener's obvéstiw and obvestíl), so those are listed too.
    # spelling -> (verb's notation, other notation, participle, the share of
    # the genitive plural in percent of this spelling's uses, or -1 if the
    # other reading is not a genitive plural, whether the other reading is
    # mostly a masculine noun's plural: naglási beside the verb's naglasí)
    verb_noun = {}
    for orth, classes in by_class.items():
        if 'N' not in classes:
            continue
        nominal, n_weight = max(classes['N'].items(), key=lambda kv: kv[1])
        best = None
        for word_class in ('V', 'P'):
            if word_class not in classes:
                continue
            verb, v_weight = max(classes[word_class].items(), key=lambda kv: kv[1])
            total = sum(classes[word_class].values())
            participle = word_class == 'P'
            same = norm(verb) == norm(nominal)
            final_l_differs = participle and orth.endswith('l') and orth[-2:-1] in ('a', 'e', 'i', 'u')
            nominal_total = sum(classes['N'].values())
            if (same and not final_l_differs) or min(total, nominal_total) < 20:
                continue
            # A reading of under 1 % is not worth the risk where nothing but
            # the final l or a rule of context tells them apart: del "part"
            # (681,000) and the participle of deti (1,100), moral the verb
            # (278,000) and the genitive of morala (85)
            if final_l_differs and min(total, nominal_total) * 100 < total + nominal_total:
                continue
            if best is None or total > best[0]:
                best = (total, verb, participle)
        if best:
            total, verb, participle = best
            percent = -1
            if participle and genitive_plural[orth] >= 20:
                percent = 100 * genitive_plural[orth] // (genitive_plural[orth] + total)
            masculine = not participle and 2 * masculine_plural[orth] > nominal_forms[orth]
            verb_noun[orth] = (verb, nominal, participle, percent, masculine)
    names = {'weights': names_w, 'lemma': names_lemma, 'note_lemma': note_lemma, 'common': common_w,
             'written_small': written_small,
             'adjective': adjective_w, 'unnamed': unnamed, 'inner_l': inner_l}
    return len(lemmas), truth, stems, verb_noun, names


def definite_adjectives(forms_path, min_frequency=10):
    """The masculine definite adjectives in -i (msd P..meid: zaprti, odprti,
    najboljši) for the table definite_adjectives.txt, which tells a noun
    after them from a verb or a pronoun of the same spelling (zaprti meni). Only
    those is_adjective_ending() in sl/readings.rs misses (-ni, -ski, -ški,
    -čki, -nji, -oči, -eči), and not where another lemma's verb form is as
    frequent: pravi, the present of praviti (pravi meni), or an infinitive."""
    adjective = defaultdict(int)
    lemma_of = {}
    verb = defaultdict(lambda: defaultdict(int))
    with open(forms_path, encoding='utf-8') as f:
        for line in f:
            parts = line.rstrip('\n').split('\t')
            if len(parts) < 10 or not parts[6].endswith('i') or parts[6] != parts[6].lower():
                continue
            lemma, msd, orth, ff = parts[0], parts[5], parts[6], int(parts[7])
            if msd.startswith('P') and msd[3:7] == 'meid':
                if ff >= adjective[orth]:
                    adjective[orth] = ff
                    lemma_of[orth] = lemma
            elif msd.startswith('G'):
                verb[orth][lemma] += ff
    def ending_known(w):
        return (len(w) >= 5 and w.endswith('ni')) or w.endswith(('ski', 'ški', 'čki', 'nji', 'oči', 'eči'))
    forms = [w for w, ff in adjective.items()
             if ff >= min_frequency and not ending_known(w) and
             sum(verb[w].values()) < ff]
    return sorted(forms, key=lambda k: [ord(c) for c in k])


def noun_gender_tables(forms_path):
    """Two tables for the agreement of the numerals (sl/numerals.rs, through
    sl/nouns.rs), which reads a noun's gender and case off its ending and
    needs help where the ending is shared. neuter_o.txt: the neuter nouns'
    nominative
    and accusative singular in -o (mesto, leto, nadstropje is -e), so that
    "3. nagrado" is the feminine accusative tretjo nagrado (a listener's
    report of 2026-11-03) and "3. mesto" stays tretje mesto; a spelling that
    is a feminine accusative or instrumental more often (kola, of kolo) is
    left out. The feminine -o is 3.6 times the commoner in Gigafida, so it is
    the default and the neuter the table. noun_a.txt: the words in -a
    after 1 that are not a feminine nominative (ena miza): 1 a masculine
    noun's animate accusative or a masculine or neuter noun's genitive
    singular (otroka, brata, leta: videl sem enega otroka, the listener's
    example), 2 a masculine noun's nominative (kolega, vodja is also
    feminine: en kolega). A spelling that is also any noun's nominative
    singular or a feminine adjective's (mlada, sveta) is left out; the
    genitives of frequency 1000 or more, the animate accusatives and the
    masculine nominatives of 10 or more. spelling -> kind."""
    neuter = defaultdict(int)
    feminine_o = defaultdict(int)
    genitive = defaultdict(int)
    animate = defaultdict(int)
    masculine_nominative = defaultdict(int)
    nominative = set()
    feminine_nominative = set()
    with open(forms_path, encoding='utf-8') as f:
        for line in f:
            parts = line.rstrip('\n').split('\t')
            if len(parts) < 8:
                continue
            msd, orth, ff = parts[5], parts[6], int(parts[7])
            if orth != orth.lower() or not orth.endswith(('o', 'a')):
                continue
            if msd.startswith('So') and len(msd) >= 5:
                gender, number, case = msd[2], msd[3], msd[4]
                if number != 'e':
                    continue
                if orth.endswith('o'):
                    if gender == 's' and case in 'it':
                        neuter[orth] += ff
                    elif gender == 'z' and case in 'to':
                        feminine_o[orth] += ff
                elif case == 'i':
                    nominative.add(orth)
                    if gender == 'm':
                        masculine_nominative[orth] += ff
                    elif gender == 'z':
                        feminine_nominative.add(orth)
                elif case == 'r' and gender in 'ms':
                    genitive[orth] += ff
                elif case == 't' and gender == 'm' and msd[5:6] == 'd':
                    animate[orth] += ff
            elif msd.startswith('P') and msd[3:6] == 'zei' and orth.endswith('a'):
                nominative.add(orth)
                feminine_nominative.add(orth)
    key = lambda k: [ord(c) for c in k]
    neuter_o = sorted((w for w, ff in neuter.items() if ff > feminine_o.get(w, 0)), key=key)
    kinds = {}
    for w, ff in animate.items():
        if ff >= 10 and w not in nominative:
            kinds[w] = 1
    for w, ff in genitive.items():
        if ff >= 1000 and w not in nominative:
            kinds[w] = 1
    for w, ff in masculine_nominative.items():
        if ff >= 10 and w not in feminine_nominative and w not in kinds:
            kinds[w] = 2
    return neuter_o, [(w, kinds[w]) for w in sorted(kinds, key=key)]


def finite_verbs(forms_path, min_frequency=100):
    """The verb forms an adverb in -o stands before, for the table
    finite_verbs.txt (sl/clause.rs: lepo, težko, močno and the others are
    the adverb lepó before a verb, Lepo pišeš, and the adjective lépo before
    a noun, Lepo majico nosiš; a listener's report of 2026-11-18): the
    present and the imperative of the main verbs, and the neuter singular of
    the l-participle, whose -lo a noun has too (šolo, obalo, darilo), of
    frequency min_frequency or more. A spelling that is a third as often or
    more the noun or adjective such an adjective agrees with, a feminine
    accusative or instrumental singular or a neuter nominative or accusative
    singular, is left out (prodajo, vozilo, steklo). The other forms the
    engine knows by their endings (-ti, -či, -l, -la, -li, -le), which no
    such noun has."""
    verbs = defaultdict(int)
    agreeing = defaultdict(int)
    with open(forms_path, encoding='utf-8') as f:
        for line in f:
            parts = line.rstrip('\n').split('\t')
            if len(parts) < 8:
                continue
            cat, msd, orth, ff = parts[1], parts[5], parts[6], int(parts[7])
            if orth != orth.lower():
                continue
            if cat == 'verb' and msd.startswith('Gg') and len(msd) >= 4:
                if msd[3] in 'sv' or (msd[3] == 'd' and msd.endswith('-es')):
                    verbs[orth] += ff
            elif cat == 'noun' and len(msd) >= 5:
                gender, number, case = msd[2], msd[3], msd[4]
            elif cat == 'adjective' and len(msd) >= 6:
                gender, number, case = msd[3], msd[4], msd[5]
            else:
                continue
            if cat != 'verb' and number == 'e' and ((gender == 'z' and case in 'to') or (gender == 's' and case in 'it')):
                agreeing[orth] += ff
    return [w for w, ff in verbs.items() if ff >= min_frequency and agreeing.get(w, 0) * 3 <= ff]


def agreeing_participles(forms_path, min_frequency=100):
    """The participles an adverb in -o stands before in a form an adjective
    in -o agrees with too, for the table participles.txt (sl/clause.rs:
    lepo, težko, močno and the others are the adverb lepó before an
    adjective or a participle, Lepo pozdravljeni, lepo urejeno stanovanje,
    tesno povezano; a listener's report of 2026-11-24): the feminine
    accusative and instrumental and the neuter nominative and accusative
    singular of Sloleks's participles (JOS Pd: urejeno, povezano, dišeče),
    whose -o and -e nouns and other adjectives have too (lépo majico, lépo
    vreme, lépo novo hišo), so that the ending cannot tell them. Of
    frequency min_frequency or more, without a spelling that is a third as
    often or more such a form of a noun. The other forms of an adjective or
    a participle (urejena, urejeni, urejen) the engine knows by their
    endings, which no noun lépo agrees with has."""
    participles = defaultdict(int)
    nouns = defaultdict(int)
    with open(forms_path, encoding='utf-8') as f:
        for line in f:
            parts = line.rstrip('\n').split('\t')
            if len(parts) < 8:
                continue
            cat, msd, orth, ff = parts[1], parts[5], parts[6], int(parts[7])
            if orth != orth.lower():
                continue
            if cat == 'adjective' and msd.startswith('Pd') and len(msd) >= 6:
                gender, number, case = msd[3], msd[4], msd[5]
            elif cat == 'noun' and len(msd) >= 5:
                gender, number, case = msd[2], msd[3], msd[4]
            else:
                continue
            if number == 'e' and ((gender == 'z' and case in 'to') or (gender == 's' and case in 'it')):
                (participles if cat == 'adjective' else nouns)[orth] += ff
    return [w for w, ff in participles.items() if ff >= min_frequency and nouns.get(w, 0) * 3 <= ff]


def command_imperatives(forms_path, lemmas, reader):
    return imperatives(forms_path, set(lemmas), reader)


def imperatives(forms_path, wanted, reader):
    """The imperatives of the verbs software commands the user with
    (slovenian_commands.tsv) whose accent is not the one the lexicon gives
    their spelling, for the table head_imperatives.txt: the second
    person singular and plural (JOS Gg?vde, Gg?vdm) of Sloleks, the first
    accentuation, without CORRECTIONS (posodôbi, the dictionaries', where
    the present is posodobí at a listener's wish). A verb of this class
    retracts the stress in the imperative (SP 2001: gradíti grádi -íte,
    vršíti vŕši -íte, namestíti namésti -íte, dovolíti dovôli -íte), so the
    spelling of the present (nadgradí, namestí, dovólite) is read so at the
    head of a clause, where it is a command (Nadgradi, Namesti, Dovolite);
    the first person plural is left out (Prosimo, počakajte is the present
    prósimo). spelling -> notation."""
    # A spelling CORRECTIONS give a reading at a listener's word keeps it,
    # except the one command he named: posodobi alone is posodôbi, but
    # Posodobite as a command is posodobíte (his answers of 2026-11-03).
    # `wanted`: the lemmas, or None for every verb (the table
    # imperatives.txt, which the front end reads only where a sentence
    # says it commands: before or after prosim, see imperative_reading()
    # of sl/readings.rs)
    corrected = {orth for lemma in (CORRECTIONS if wanted is None else wanted)
                 for orth in CORRECTIONS.get(lemma, {}) if orth != 'posodobi'}
    out = {}
    with open(forms_path, encoding='utf-8') as f:
        for line in f:
            parts = line.rstrip('\n').split('\t')
            if len(parts) < 10 or (wanted is not None and parts[0] not in wanted) or parts[1] != 'verb':
                continue
            lemma, _cat, status, _freq, _feats, msd, orth, _ff, accs, ipas = parts[:10]
            if status != 'MANUAL' or not msd.startswith('Gg') or msd[3:5] != 'vd' or msd[5:6] not in 'em':
                continue
            if not accs or not ipas:
                continue
            orth = orth.lower()
            if orth in corrected:
                continue
            note = notation(orth, accs.split('|')[0], ipas.split('|')[0], True)
            if note is None or strip_key(note) != orth or orth in out:
                continue
            # a hand-written form is the hand's decision (vŕnite: SP vŕni -te
            # in -íte, the first variant; Sloleks's imperative is the second)
            got, hand = reader.read(orth)
            if hand and orth in reader.hand_exact:
                continue
            if got is None or norm(got) != norm(note):
                out[orth] = note
    return out


def food_forms(forms_path, lemmas):
    """Every Sloleks form of the food nouns of slovenian_food.tsv with its
    cases, for the table food.txt that je_reading() in sl/clause.rs
    reads: a food noun after je makes it jé "eats"
    (jésti jém, SSKJ²), not the auxiliary je "is". The cases are a bitmask, 1
    nominative, 2 accusative, 4 genitive, over the singular, dual and plural
    and over every lemma spelled so: a form that is the accusative alone
    (juho, hrano, palačinko) is an object wherever it stands, one that is the
    nominative too (krompir, meso, palačinke) needs an eater as the subject,
    and a nominative before je (Kosilo je krompir) is the subject of "is".
    spelling -> bitmask, in code point order."""
    wanted = set(lemmas)
    cases = defaultdict(int)
    seen = set()
    with open(forms_path, encoding='utf-8') as f:
        for line in f:
            parts = line.rstrip('\n').split('\t')
            if len(parts) < 7 or parts[0] not in wanted or parts[1] != 'noun':
                continue
            msd, orth = parts[5], parts[6].lower()
            if not msd.startswith('So') or len(msd) < 5:
                continue
            seen.add(parts[0])
            # not the dual: its accusative is spelled like the genitive
            # singular (krompirja), which after je is the partitive; a dual
            # object stands after dva, an amount
            if msd[3] == 'd':
                continue
            bit = {'i': 1, 't': 2, 'r': 4}.get(msd[4])
            if bit:
                cases[orth] |= bit
    for lemma in sorted(wanted - seen):
        print('food noun not in Sloleks:', lemma, file=sys.stderr)
    return sorted(cases.items(), key=lambda kv: [ord(c) for c in kv[0]])


def final_l_forms(truth, names, marked):
    """The spellings read with a final [l] although the rule of finish_word()
    (sl/phonemize.rs) would say [w], for the table final_l.txt: a word of one syllable, or
    without the stress on its last syllable, or with a schwa before the l, looks
    like a participle. Sloleks's transcription says [l], which it also says of
    words the dictionaries mark [-u̯] (mísel, tôpel, vesél): those lemmas, from
    slovenian_final_w.tsv, stay out. A name only where no common word of that
    spelling has a [w] of its own."""
    def looks_like_participle(note):
        body = note[:-1]
        if body.endswith(SCHWA) or body.endswith(SCHWA + GRAVE):
            return True
        plain = [PLAIN_OF.get(ch, ch) for ch in body if ch != GRAVE]
        nuclei = sum(1 for k, ch in enumerate(plain)
                     if ch in 'aeiouə' or (ch in 'rŕ' and (k == 0 or plain[k - 1] not in 'aeiouə')
                                           and (k + 1 == len(plain) or plain[k + 1] not in 'aeiouə')))
        stressed_last = body[-1] == GRAVE or (body[-1] in ACCENTED and body[-1] not in 'aeiou')
        return nuclei == 1 or not stressed_last

    forms = set()
    lemma_of = names['note_lemma']
    def consider(orth, note):
        if not note.endswith('l') or len(orth) < 3 or orth[-2] not in 'aeiu':
            return
        lemma = lemma_of.get((orth, note), orth)
        if lemma in marked or orth in marked or lemma.endswith(('ti', 'či')):
            return      # a verb's participle is [w] whatever its transcription says
        if looks_like_participle(note):
            forms.add(orth)
    for orth, note in truth.items():
        consider(orth, note)
    for orth, notes in names['weights'].items():
        if truth.get(orth, '').endswith('w'):
            continue
        consider(orth, max(notes.items(), key=lambda kv: (kv[1], kv[0]))[0])
    return sorted(forms, key=lambda k: [ord(c) for c in k])


def read_word_list(path):
    """A word per line, # for comments, lowercase and in the order of their code
    points (slovenian_given_names.tsv, for the binary search of
    surname_reading(); slovenian_final_w.tsv)."""
    if not path or not os.path.exists(path):
        return []
    with open(path, encoding='utf-8') as f:
        names = {line.strip().lower() for line in f if line.strip() and not line.startswith('#')}
    return sorted(names, key=lambda k: [ord(c) for c in k])


def generate(forms_path, out_dir, manual_min=50, auto_min=2000, form_min=3, hand_path=None,
             places_path=None, names_report=None, given_names_path=None, final_w_path=None,
             commands_path=None, food_path=None, names_common_path=None):
    """Writes the tables into out_dir. hand_path: the source with HAND_ENTRIES
    (sl/lexicon.rs)."""
    lemma_count, truth, stems, verb_noun, names = build(forms_path, manual_min, auto_min, form_min)

    # Every form must read as it should. The stem of one word catches the
    # forms of others (postavít*, the stem of postavítev, read postaviti as
    # postavíti), the stem of a homograph the forms of the other word, and a
    # hand-written stem the words derived from it: where the lookup gives a
    # wrong reading or none, the form is listed. A hand-written whole form
    # is the hand's decision and stays.
    hand_exact, hand_stems = hand_entries(hand_path) if hand_path else ({}, {})
    exact = {}
    reader = Reader(hand_exact, hand_stems, exact, stems)
    for orth, note in truth.items():
        # a word with ć or đ takes a stem only with an ending of the
        # declension, as a name does (has_name_letter() of sl/phonemize.rs)
        got, hand = reader.read(orth, name='ć' in orth or 'đ' in orth)
        if (got is None or norm(got) != norm(note) or (not hand and loses_final_w(got, note))
                or (orth in names['inner_l'] and loses_inner_l(got, note))):
            if not (hand and orth in hand_exact):
                exact[orth] = note
    print('spellings', len(truth), 'exact', len(exact), 'stems', len(stems),
          'verb/noun', len(verb_noun), file=sys.stderr)

    # The tables of names, for a word written with a capital: the forms of
    # the hand-accented names of Sloleks (persons, places, regions) whose
    # reading the lexicon does not give, mostly because a common word is
    # spelled like them (Sóbota and sobóta, Jêlena and jeléna, Róman and
    # román). A form of a name at least three times as frequent as the
    # common word is read at the head of a clause too, where any word has
    # its capital (Zóran, Jêlena, Angéla); a less frequent one only inside
    # the clause, and so is the second word of a name of a place of SP
    # 2001, which hardly ever opens a clause (Múrska Sóbota: "Sobota je
    # lep dan" is the day); a name whose
    # clashing forms are together a hundred times rarer than the common
    # word's not at all (Kót and kòt "as"). Not where a common adjective
    # more frequent than the name is spelled like it, since adjectives
    # begin many names of places with their own reading (Stáre Žále, Béla
    # krajína; Starè and Belè are surnames; but Zóran and Déjan, not the
    # participles zorán, deján), and not the words of COMMON_CAPITALIZED.
    names_w, common_w = names['weights'], names['common']
    places, place_tails, place_attributes = read_places(places_path or [])
    clashes = defaultdict(list)     # name -> [(spelling, notation, its weight, the common words')]
    for orth, notes in names_w.items():
        pnote, pw = max(notes.items(), key=lambda kv: (kv[1], kv[0]))
        got, _hand = reader.read(orth, name=True)
        if got is not None and norm(got) == norm(pnote):
            continue
        cw = common_w.get(orth, 0)
        adjective = names['adjective'].get(orth, 0)
        if orth in names['unnamed'] or (adjective * 2 > cw and adjective > pw):
            continue
        clashes[names['lemma'][(orth, pnote)]].append((orth, pnote, pw, cw))
    names_any, names_mid = {}, {}
    for forms in clashes.values():
        if sum(cw for *_r, cw in forms) > 100 * sum(pw for _o, _n, pw, _c in forms):
            continue
        for orth, pnote, pw, cw in forms:
            (names_any if pw >= 3 * cw and orth not in place_tails else names_mid)[orth] = pnote

    # The names of places and persons of Slovenski pravopis 2001
    # (slovenian_places.tsv, slovenian_persons.tsv), the norm, in all their
    # cases: they replace the readings of Sloleks
    # (Bôhinj, Bohínja, not Bohínj) except where SP itself accents the
    # word otherwise in another name (Cerkljè, Cérklje) or a person's name
    # (the surname Léskovec, Leskôvec pri Krškem), which the file leaves out,
    # and where the spelling is a form of another name in Sloleks (Koréna,
    # of the surname Korén; Zgórnja Kórena). A spelling of a common word
    # is read so only inside a clause, an adjective of names (Stáre,
    # Vélike) not at all where it is a frequent common adjective.
    place_count = 0
    def same(a, b):
        """The same reading but for the schwa and the [w], which only the
        lexicon's notation knows (cérkəv, SP Cérkev)."""
        return norm(a).replace(SCHWA, 'e') == norm(b).replace(SCHWA, 'e')

    def frequent_adjective(orth):
        """A spelling that is mostly a frequent common adjective's form."""
        return names['adjective'].get(orth, 0) * 2 > common_w.get(orth, 0) > 200

    # The adjective that begins a name of several words is left to the
    # lexicon word by word, not spelling by spelling: where one form of it
    # is a frequent common adjective (velika of Vélika planína), so are the
    # others, also the one another word outweighs (veliko, mostly the
    # adverb, had stayed in the table alone until 2026-11-18: Velíka
    # Británija but nad Véliko Británijo). SP 2001 has Vélika Británija,
    # Vélika planína with the definite adjective's accent; the lexicon's
    # velíka is kept for every form by the maintainer's decision of that
    # day. Not a name of one word
    # that an adjective is spelled like (Kózje, Jezêrsko, Trnôvo: kôzji,
    # jézerski, tŕnov), whose forms stay the name's.
    adjective_words = set()
    for orth, (note, nominatives) in places.items():
        got, _hand = reader.read(orth, name=True)
        if not (got is not None and same(got, note)) and frequent_adjective(orth):
            adjective_words |= nominatives & place_attributes

    for orth, (note, nominatives) in places.items():
        if any(lemma not in nominatives for lemma in names['lemma'].get(orth, ())):
            continue
        got, _hand = reader.read(orth, name=True)
        if got is not None and same(got, note):
            names_any.pop(orth, None)
            names_mid.pop(orth, None)
            continue
        if nominatives <= adjective_words and orth not in names_any and orth not in names_mid:
            if not frequent_adjective(orth):
                print('left to the lexicon with its adjective:', orth, note, 'lexicon', got, file=sys.stderr)
            continue
        if orth in names_any or orth in names_mid:
            (names_any if orth in names_any else names_mid)[orth] = note
            place_count += 1
            continue
        if orth in place_tails and got is not None:
            names_mid[orth] = note          # Lóška dolína; not at the head
            place_count += 1
            continue
        cw = common_w.get(orth, 0)
        if orth in names['unnamed'] or frequent_adjective(orth):
            continue
        # SP gives no frequencies: a spelling of any common word (Rávnam
        # of Rávne, ravnám "I act") is the name only inside a clause
        (names_mid if cw else names_any)[orth] = note
        place_count += 1
    print('names', len(names_any), 'inside a clause', len(names_mid),
          'from the places of SP', place_count, file=sys.stderr)
    if names_report:
        with open(names_report, 'w', encoding='utf-8') as rep_out:
            for table, where in ((names_any, 'anywhere'), (names_mid, 'inside')):
                for orth in sorted(table, key=lambda o: -common_w.get(o, 0)):
                    got, _hand = reader.read(orth, name=True)
                    pw = max(names_w[orth].values()) if orth in names_w else ''
                    rep_out.write('%s\t%s\t%s\t%s\tname %s\tcommon %s%s\n' % (
                        where, orth, table[orth], got, pw, common_w.get(orth, 0),
                        '\tSP' if orth in places else ''))

    commands = command_imperatives(forms_path, read_word_list(commands_path), reader) if commands_path else {}
    print('command imperatives', len(commands), file=sys.stderr)
    every_imperative = imperatives(forms_path, None, reader)
    print('imperatives', len(every_imperative), file=sys.stderr)
    marked = set(read_word_list(final_w_path))
    final_l = final_l_forms(truth, names, marked)
    print('final [l] forms', len(final_l), file=sys.stderr)
    given = read_word_list(given_names_path)
    adjectives = definite_adjectives(forms_path)
    print('definite adjectives', len(adjectives), file=sys.stderr)
    neuter_o, noun_a = noun_gender_tables(forms_path)
    print('neuter nouns in -o', len(neuter_o), 'nouns in -a after 1', len(noun_a), file=sys.stderr)
    verbs_after_adverb = finite_verbs(forms_path)
    print('finite verb forms', len(verbs_after_adverb), file=sys.stderr)
    participles_after_adverb = agreeing_participles(forms_path)
    print('participles in -o, -e', len(participles_after_adverb), file=sys.stderr)
    food = food_forms(forms_path, read_word_list(food_path)) if food_path else []
    print('food forms', len(food), file=sys.stderr)
    verb_noun_rows = []
    for key, (verb, nominal, participle, percent, masculine) in verb_noun.items():
        if participle and key.endswith('l'):
            # The participle's final l is [w] and the other word's [l],
            # unless the dictionaries mark [-u\u032f] for that word too
            # (vesél, zrél, tôpel): notation w and notation \u0142
            if verb.endswith('l'):
                verb = verb[:-1] + 'w'
            lemma = names['note_lemma'].get((key, nominal), key)
            if nominal.endswith('l') and lemma not in marked and key not in marked:
                nominal = nominal[:-1] + '\u0142'
        verb_noun_rows.append((key, slovenian_tables.verb_noun_value(verb, nominal, participle, percent, masculine)))

    # The word forms of lemma_count lemmas of Sloleks 3.1 (CJVT, University
    # of Ljubljana; CLARIN.SI, http://hdl.handle.net/11356/2080; CC BY-SA
    # 4.0). The files hold entries only, in the formats slovenian_tables.py
    # describes: the lexicon's tables are sorted by the spelling the entry is
    # for (its letters without the marks, ə as e, w as l), as the search of
    # sl/lexicon.rs compares them, and front-coded in blocks; the stems have
    # no '*'.
    print('lemmas', lemma_count, file=sys.stderr)
    front = slovenian_tables.write_front_coded
    lines = slovenian_tables.write_sorted_lines
    front(out_dir, 'forms.txt', exact.values())
    front(out_dir, 'stems.txt', stems.values())
    # Names (persons, places, regions) read so only when written with a
    # capital: anywhere, and only inside a clause (not at its head)
    front(out_dir, 'names.txt', names_any.values())
    front(out_dir, 'names_inside.txt', names_mid.values())
    # The imperatives of the verbs of commands (slovenian_commands.tsv),
    # read at the head of a clause where their spelling is the present
    # elsewhere (nadgrádi, namésti, posodôbi; nadgradí, namestí, posodobí)
    front(out_dir, 'head_imperatives.txt', commands.values())
    # The imperatives of every verb where the lexicon reads the spelling
    # otherwise, for a clause that says it commands (Izgovori, prosim)
    front(out_dir, 'imperatives.txt', every_imperative.values())
    # Spellings whose final l is [l] though they look like a participle:
    # the transcriptions of Sloleks, without the words SSKJ² and SP mark [-u̯]
    lines(out_dir, 'final_l.txt', final_l)
    # Given names, lowercase (slovenian_given_names.tsv)
    lines(out_dir, 'given_names.txt', given)
    # The spellings of the tables of names that are only names, read as the
    # name in small letters and in capitals too (kristina, KRISTINA; the
    # maintainer's rule of 2026-12-08): no form of a common word of Sloleks
    # in use is spelled so (a form of frequency 0 is not one: péter
    # "fivefold" beside Péter), nor a form of OptiLEX, which lists the forms
    # of SSKJ²'s headwords (slovenian_names_common.tsv, written by
    # slovenian_optilex.py), nor a whole form of HAND_ENTRIES
    # The words in use that neither knows, found on SUK 1.1, where every
    # sentence with one of these spellings was read as written, in small
    # letters and in capitals: cafe the common noun (rock cafe, Somei), des
    # the German article (Nj), kat (Somei)
    in_use = {'cafe', 'des', 'kat'}
    optilex_common = set(read_word_list(names_common_path))
    name_only = [orth for orth in sorted(set(names_any) | set(names_mid), key=lambda k: [ord(c) for c in k])
                 if not names['written_small'].get(orth) and orth not in optilex_common
                 and orth not in hand_exact and orth not in in_use]
    print('name-only spellings', len(name_only), file=sys.stderr)
    lines(out_dir, 'name_only.txt', name_only)
    # Masculine definite adjectives in -i, of frequency 10 or more, without
    # those known by their ending (is_adjective_ending())
    lines(out_dir, 'definite_adjectives.txt', adjectives)
    # Neuter nouns in -o, nominative and accusative singular (mesto, not the
    # feminine accusative nagrado); for the numerals
    lines(out_dir, 'neuter_o.txt', neuter_o)
    # Words in -a after the number 1 that are not a feminine nominative: 1 a
    # masculine noun's animate accusative or a masculine or neuter noun's
    # genitive singular (otroka: enega otroka), 2 a masculine noun's
    # nominative (kolega: en kolega)
    lines(out_dir, 'noun_a.txt', noun_a)
    # The present, the imperative and the neuter l-participle of the verbs,
    # which make lepo, težko ... before them the adverb (lepó pišeš)
    lines(out_dir, 'finite_verbs.txt', verbs_after_adverb)
    # The participles in the forms an adjective in -o agrees with too, which
    # make lepo, težko ... before them the adverb (lepó urejeno)
    lines(out_dir, 'participles.txt', participles_after_adverb)
    # Food nouns (slovenian_food.tsv): every form of Sloleks with its cases,
    # 1 nominative, 2 accusative, 4 genitive (singular and plural)
    lines(out_dir, 'food.txt', food)
    # Spellings read as a verb's form or as another word: the verb's
    # reading, the other, whether the verb's is the l-participle, and the
    # share in percent of a genitive plural in -l
    lines(out_dir, 'verb_noun.txt', verb_noun_rows)


def main(argv):
    root = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
    if len(argv) >= 4 and argv[1] == 'extract':
        extract(argv[2], argv[3], int(argv[4]) if len(argv) > 4 else 200)
    elif len(argv) >= 3 and argv[1] == 'generate':
        manual_min = 50
        auto_min = 2000
        form_min = 3
        names_report = None
        out_dir = slovenian_tables.TABLES
        args = argv[3:]
        if args and not args[0].startswith('--'):
            out_dir = args[0]; args = args[1:]
        while args:
            if args[0] == '--manual-min':
                manual_min = int(args[1]); args = args[2:]
            elif args[0] == '--auto-min':
                auto_min = int(args[1]); args = args[2:]
            elif args[0] == '--form-min':
                form_min = int(args[1]); args = args[2:]
            elif args[0] == '--names-report':
                names_report = args[1]; args = args[2:]
            else:
                print('unknown option', args[0], file=sys.stderr); return 2
        generate(argv[2], out_dir, manual_min, auto_min, form_min,
                 os.path.join(root, 'src', 'common', 'languages', 'sl', 'lexicon.rs'),
                 [os.path.join(root, 'tools', 'formant', 'slovenian_places.tsv'),
                  os.path.join(root, 'tools', 'formant', 'slovenian_persons.tsv')], names_report,
                 os.path.join(root, 'tools', 'formant', 'slovenian_given_names.tsv'),
                 os.path.join(root, 'tools', 'formant', 'slovenian_final_w.tsv'),
                 os.path.join(root, 'tools', 'formant', 'slovenian_commands.tsv'),
                 os.path.join(root, 'tools', 'formant', 'slovenian_food.tsv'),
                 os.path.join(root, 'tools', 'formant', 'slovenian_names_common.tsv'))
    else:
        print(__doc__, file=sys.stderr)
        return 2
    return 0


if __name__ == '__main__':
    sys.exit(main(sys.argv))

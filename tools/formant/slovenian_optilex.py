#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""The Slovenian pronunciation dictionary OptiLEX, read for the lexicon.

Source: Jerneja Žganec Gros, Tanja Mirtič, Miroslav Romih, Kozma Ahačič,
Slovar izgovarjav OptiLEX, ZRC SAZU, Inštitut za slovenski jezik Frana
Ramovša, Ljubljana 2022 (DOI 10.3986/9789610506720; CC BY-SA 4.0): 698,357
inflected forms of the headwords of SSKJ², each with its pronunciation in
MRPA. It is a PDF of 3,514 pages, three columns of "form transcription" a
page; a form with two readings has two transcriptions, separated by a comma.

    python3 tools/formant/slovenian_optilex.py extract OPTILEX.pdf OUT.tsv [--sloleks FORMS.tsv]
    python3 tools/formant/slovenian_optilex.py compare OUT.tsv FORMS.tsv [DISAGREE.tsv]
    python3 tools/formant/slovenian_optilex.py names-common OUT.tsv

`names-common` writes tools/formant/slovenian_names_common.tsv: the
spellings of the tables of names (names.txt, names_inside.txt of
src/common/languages/sl/tables) that OptiLEX lists in small letters, words
of SSKJ², which slovenian_words.py does not read as names in small letters.

`extract` reads the PDF with poppler's pdftotext (-bbox: every word with its place)
and writes one row per form:

    form <TAB> transcription [<TAB> transcription ...]

in the dictionary's order, and checks what it read: the count of forms
(the preface's 698,357), the alphabetical order, a closed set of letters
and of MRPA symbols, one or two stress marks in every transcription, and,
per band of 100 pages, the share of forms that are also forms of Sloleks
(when --sloleks FORMS.tsv names the extract of slovenian_words.py), so
that a page read wrong shows as a dip.

MRPA, as the dictionary's table of phonemes and allophones gives it:
" before a stressed vowel, : after a long one; a e i o u the short or close
vowels, E O the open ones, @ the schwa; ts c, tS č, dz c before a voiced
obstruent, dZ dž, S š, Z ž, x h, G h before a voiced obstruent, U [u̯]
(the l and v of bil, nov), w [w] before a vowel, I [i̯] after a vowel, F m
before f, N n before k g h, n' l' the softened n and l, and the allophones
b_n d_n p_n t_n (nasal release), d_l t_l (lateral release), b_f p_f.
"""
import collections
import html
import re
import subprocess
import sys

LETTERS = set('abcčdefghijklmnoprsštuvzžqwxyäöüéèàáíóúćđ-')
LETTERS |= {c.upper() for c in LETTERS if c != '-'}
# The symbols of MRPA as OptiLEX writes them: every character that may
# appear in a transcription
MRPA_CHARS = set('"abdeEfgGhiIjklmnNoOprsStuUvwxzZ@:_\'F-')


def words_of(pdf):
    """(page, x, y, text) of every word of the PDF, page by page."""
    proc = subprocess.Popen(['pdftotext', '-bbox', pdf, '-'], stdout=subprocess.PIPE)
    page = 0
    word = re.compile(r'<word xMin="([\d.]+)" yMin="([\d.]+)" xMax="[\d.]+" yMax="[\d.]+">(.*)</word>')
    for raw in proc.stdout:
        line = raw.decode('utf-8')
        if line.lstrip().startswith('<page '):
            page += 1
            continue
        m = word.search(line)
        if m:
            yield page, float(m.group(1)), float(m.group(2)), html.unescape(m.group(3))
    proc.wait()


def is_transcription(token):
    return '"' in token


def spelled(mrpa):
    """The letters a transcription spells, roughly: for telling where a form
    glued to its transcription ends."""
    t = mrpa.replace('"', '').replace(':', '').replace("'", '')
    for a, b in (('tS', 'č'), ('dZ', 'dž'), ('ts', 'c'), ('dz', 'c'), ('_n', ''), ('_l', ''), ('_f', ''),
                 ('S', 'š'), ('Z', 'ž'), ('x', 'h'), ('G', 'h'), ('@', 'e'), ('E', 'e'), ('O', 'o'),
                 ('U', 'l'), ('I', 'j'), ('F', 'm'), ('N', 'n'), ('w', 'v')):
        t = t.replace(a, b)
    return t


def similarity(a, b):
    """The share of the letters of a and b in a common subsequence."""
    if not a or not b:
        return 0.0
    prev = [0] * (len(b) + 1)
    for ca in a:
        cur = [0]
        for j, cb in enumerate(b):
            cur.append(prev[j] + 1 if ca == cb else max(prev[j + 1], cur[j]))
        prev = cur
    return 2.0 * prev[-1] / (len(a) + len(b))


def split_glued(token):
    """A form and its transcription printed without a space between them:
    (form, transcription), the split whose form the transcription spells
    best."""
    best = None
    for i in range(1, len(token)):
        form, mrpa = token[:i], token[i:]
        if '"' in form or not set(form) <= LETTERS or not set(mrpa) <= MRPA_CHARS:
            continue
        # ties go to the transcription that begins with the form's first
        # sound (dolgoveznežev dOUgOv..., not dolgovezneže vdOUgOv...)
        letters = spelled(mrpa)
        score = (similarity(form, letters), letters[:1] == form[:1].lower())
        if best is None or score > best[0]:
            best = (score, form, mrpa)
    return (best[1], best[2]) if best and best[0][0] >= 0.6 else None


def columns(page_words):
    """The left edges of the three columns of a page: the commonest left
    edges of the forms."""
    edges = collections.Counter(round(x) for x, _y, t in page_words if not is_transcription(t))
    starts = sorted(x for x, _n in edges.most_common(3))
    return starts


def read(pdf, first_page=9):
    """The rows of the dictionary: [form, transcription, ...], with the
    page each comes from, and the glued tokens split."""
    by_page = collections.defaultdict(list)
    for page, x, y, text in words_of(pdf):
        if page >= first_page:
            by_page[page].append((x, y, text))
    rows = []
    glued = []
    for page in sorted(by_page):
        words = [(x, y, t) for x, y, t in by_page[page] if not t.isdigit()]
        if page == first_page:
            # the heading of the third chapter
            words = [(x, y, t) for x, y, t in words if t not in ('3', 'SLOVAR', 'IZGOVARJAV')]
        starts = columns(words)
        cols = collections.defaultdict(list)
        for x, y, t in words:
            k = max([i for i, s in enumerate(starts) if s <= x + 2] or [0])
            cols[k].append((round(y, 1), x, t))
        for k in sorted(cols):
            pending = None              # a form waiting for its transcription
            form_y = reading_y = -100.0     # where the last form and its reading are
            for y, _x, t in sorted(cols[k]):
                # The end of a long reading wrapped under it, at the left edge
                # of the column (petinsedemdesetletnicama: ...t_nnitsam, a); a
                # reading printed on the line under its form is 7 points lower,
                # the next form 10 points under that
                if (pending is None and rows and len(rows[-1]) > 2 and reading_y - form_y > 3
                        and 0 < y - reading_y < 8.5 and set(t) <= MRPA_CHARS):
                    rows[-1][-1] += t
                    reading_y = y
                    continue
                if pending is not None and is_transcription(t) or (pending is not None and set(t) <= MRPA_CHARS | {','}):
                    reading_y = y
                if not is_transcription(t) and not (pending is not None and set(t) <= MRPA_CHARS | {','}):
                    if not (pending is None and rows and len(rows[-1]) > 2 and rows[-1][-1].endswith(',')):
                        form_y = y
                # After a transcription that ends with a comma comes the
                # next reading of the same form, on the same line or the
                # next, stressed or not (b"o:di, b"O:di, bodi); the token
                # after a form is its transcription, also one without a
                # stress mark (the clitics: ali, bi, bodo)
                if pending is None and rows and len(rows[-1]) > 2 and rows[-1][-1].endswith(','):
                    rows[-1][-1] += ' ' + t
                elif pending is not None and set(t) <= MRPA_CHARS | {','}:
                    rows.append([page, pending, t])
                    pending = None
                elif not is_transcription(t):
                    if pending is not None:
                        rows.append([page, pending])
                    pending = t
                elif pending is not None:
                    rows.append([page, pending, t])
                    pending = None
                else:
                    split = split_glued(t) if t[0] in LETTERS else None
                    if split:
                        glued.append(t)
                        rows.append([page, split[0], split[1]])
                    elif rows and len(rows[-1]) > 2:
                        # a reading of several words, spelled abbreviations
                        # and letters (bo b"@ "o:, ddr. p"i:ka dv"o:jn@m ...)
                        rows[-1][-1] += ' ' + t
                    else:
                        rows.append([page, None, t])
            if pending is not None:
                rows.append([page, pending])
    return rows, glued


def transcriptions(cell):
    return [t.strip() for t in cell.split(',') if t.strip()]


def check(rows, sloleks_path=None):
    """Prints the checks of the extract; returns whether they hold."""
    ok = True
    forms = [r for r in rows if r[1] is not None and len(r) > 2]
    broken = [r for r in rows if r[1] is None or len(r) < 3]
    print('forms', len(forms), 'rows without a form or a transcription', len(broken))
    for r in broken[:20]:
        print('  BROKEN', r)
    ok &= not broken
    letters = collections.Counter(c for r in forms for c in r[1])
    odd_letters = {c: n for c, n in letters.items() if c not in LETTERS}
    symbols = collections.Counter(c for r in forms for t in r[2:] for c in t if c not in ', ')
    odd_symbols = {c: n for c, n in symbols.items() if c not in MRPA_CHARS}
    print('letters outside the alphabet', odd_letters)
    print('symbols outside MRPA', odd_symbols)
    ok &= not odd_letters and not odd_symbols
    stress = collections.Counter()
    for r in forms:
        for t in transcriptions(' '.join(r[2:])):
            stress['phrase' if ' ' in t else t.count('"')] += 1
    print('transcriptions by their count of stress marks', dict(stress))
    unstressed = collections.Counter(r[1] for r in forms if any('"' not in t for t in transcriptions(' '.join(r[2:]))))
    print('forms with an unstressed transcription', len(unstressed), sorted(unstressed)[:80])
    alphabet = '-.aäábcčćdđeéèfghiíjklmnoóöpqrsštuúüvwxyzž'
    rank = {c: i for i, c in enumerate(alphabet)}
    def key(w):
        return [rank.get(c, 99) for c in w.lower()]
    disorder = [(a[1], b[1], b[0]) for a, b in zip(forms, forms[1:]) if key(a[1]) > key(b[1])]
    print('forms out of alphabetical order', len(disorder))
    for d in disorder[:20]:
        print('  ORDER', d)
    if sloleks_path:
        known = set()
        with open(sloleks_path, encoding='utf-8') as f:
            for line in f:
                known.add(line.split('\t', 7)[6].lower())
        bands = collections.defaultdict(lambda: [0, 0])
        for r in forms:
            b = bands[r[0] // 100]
            b[0] += 1
            b[1] += r[1] in known
        shares = {band * 100: round(100 * k / n, 1) for band, (n, k) in sorted(bands.items())}
        print('forms also in Sloleks, per 100 pages (%)', shares)
    return ok


# MRPA to the IPA of Sloleks, as simplify_ipa() of slovenian_words.py reads it
MRPA_IPA = [
    ('tS', 'ʧ'), ('dZ', 'ʤ'), ('ts', 'ʦ'), ('dz', 'ʣ'), ("l'", 'lj'), ("n'", 'nj'),
    ('_n', ''), ('_l', ''), ('_f', ''), ('"', 'ˈ'), (':', 'ː'), ('E', 'ɛ'), ('O', 'ɔ'), ('@', 'ə'),
    ('U', 'u̯'), ('I', 'ɪ'), ('S', 'ʃ'), ('Z', 'ʒ'), ('x', 'x'), ('G', 'ɣ'), ('F', 'ɱ'), ('N', 'ŋ'),
    ('r', 'ɾ'), ('v', 'ʋ'), ('g', 'ɡ'), ('-', ''),
]


def mrpa_to_ipa(mrpa):
    out = []
    i = 0
    while i < len(mrpa):
        for a, b in MRPA_IPA:
            if mrpa.startswith(a, i):
                out.append(b)
                i += len(a)
                break
        else:
            out.append(mrpa[i])
            i += 1
    return ''.join(out)


VOWELS = 'aiuEeOo@'


def signature(ipa):
    """What the comparison looks at: how many vowels follow the stressed one,
    that vowel (its quality) and whether it is long; None when
    the transcription has no stress or cannot be read."""
    import slovenian_words
    simp = slovenian_words.simplify_ipa(ipa)
    if simp is None or simp[1] < 0:
        return None
    reduced, stress, longs = simp
    # Sloleks puts the mark before a [u̯] that opens the syllable (predˈu̯sɛm):
    # the stress is the next vowel's
    while reduced[stress] == 'W' and any(c in VOWELS for c in reduced[stress + 1:]):
        stress = next(k for k in range(stress + 1, len(reduced)) if reduced[k] in VOWELS)
    # Counted from the end of the word: OptiLEX writes a v before a consonant
    # at the start as the vowel [u] (vse us"E), Sloleks as [ʍ], [u̯]
    ordinal = sum(1 for c in reduced[stress + 1:] if c in VOWELS)
    return ordinal, reduced[stress], stress in longs


def last_stress(mrpa):
    """A transcription with two accents compared by its last one, which the
    engine reads as the main stress (dvópíčje)."""
    k = mrpa.rfind('"')
    return mrpa[:k].replace('"', '') + mrpa[k:] if k > 0 else mrpa


def compare(optilex_path, forms_path, disagree_path=None):
    """OptiLEX against Sloleks's hand-accented (MANUAL) and network-accented
    (AUTOMATIC) common forms, by type and by Sloleks's form frequency: the
    place of the stress, and where it agrees, the stressed vowel's quality
    and length."""
    import os
    sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
    optilex = {}
    with open(optilex_path, encoding='utf-8') as f:
        for line in f:
            form, *readings = line.rstrip('\n').split('\t')
            sigs = {signature(mrpa_to_ipa(last_stress(r))) for r in readings if ' ' not in r}
            sigs.discard(None)
            if sigs and form.islower():
                optilex.setdefault(form, set()).update(sigs)
    sloleks = {}        # orth -> status -> [ff, signatures]
    with open(forms_path, encoding='utf-8') as f:
        for line in f:
            lemma, cat, status, freq, feats, msd, orth, ff, accs, ipas = line.rstrip('\n').split('\t')
            if 'proper' in feats or orth not in optilex:
                continue
            entry = sloleks.setdefault(orth, {}).setdefault(status, [0, set()])
            entry[0] += int(ff)
            for ipa in ipas.split('|'):
                sig = signature(ipa)
                if sig:
                    entry[1].add(sig)
    out = open(disagree_path, 'w', encoding='utf-8') if disagree_path else None
    for status in ('MANUAL', 'AUTOMATIC'):
        n = w = place = place_w = vowel = length = 0
        for orth, by_status in sloleks.items():
            if status not in by_status or (status == 'AUTOMATIC' and 'MANUAL' in by_status):
                continue
            ff, sigs = by_status[status]
            if not sigs:
                continue
            o = optilex[orth]
            n += 1
            w += ff
            same_place = {(a, b) for a, *_ in o for b, *_ in sigs if a == b}
            if same_place:
                place += 1
                place_w += ff
                vowel += any(x[:2] == y[:2] for x in o for y in sigs)
                length += any(x == y for x in o for y in sigs)
            elif out:
                out.write('\t'.join([status, orth, str(ff), repr(sorted(o)), repr(sorted(sigs))]) + '\n')
        print('%-9s %7d forms: the stress in the same place %.2f %% of the forms, %.2f %% by frequency;'
              ' of those, the same vowel %.2f %%, also its length %.2f %%'
              % (status, n, 100 * place / max(n, 1), 100 * place_w / max(w, 1),
                 100 * vowel / max(place, 1), 100 * length / max(place, 1)))
    only = [orth for orth in optilex if orth not in sloleks]
    print('forms of OptiLEX in no common form of Sloleks', len(only))
    if out:
        out.close()


def names_common(optilex_path):
    import os
    here = os.path.dirname(os.path.abspath(__file__))
    sys.path.insert(0, here)
    import slovenian_tables
    names = set()
    for table in ('names.txt', 'names_inside.txt'):
        with open(os.path.join(slovenian_tables.TABLES, table), 'rb') as f:
            names |= {slovenian_tables.plain_key(e) for e in slovenian_tables.decode_front_coded(f.read())}
    with open(optilex_path, encoding='utf-8') as f:
        common = sorted({line.split('\t', 1)[0] for line in f} & names, key=lambda k: [ord(c) for c in k])
    path = os.path.join(here, 'slovenian_names_common.tsv')
    with open(path, 'w', encoding='utf-8', newline='\n') as out:
        out.write('# The spellings of the tables of names that OptiLEX (Slovar izgovarjav\n'
                  '# OptiLEX, ZRC SAZU 2022, CC BY-SA 4.0) lists in small letters: forms of\n'
                  '# the headwords of SSKJ², so no name alone. Written by\n'
                  '# slovenian_optilex.py names-common; read by slovenian_words.py.\n')
        out.writelines(w + '\n' for w in common)
    print(len(common), 'spellings written to', path)


def main(argv):
    if len(argv) >= 4 and argv[1] == 'extract':
        sloleks = argv[argv.index('--sloleks') + 1] if '--sloleks' in argv else None
        rows, glued = read(argv[2])
        print('glued tokens split', len(glued), glued[:10])
        with open(argv[3], 'w', encoding='utf-8', newline='\n') as f:
            for r in rows:
                if r[1] is not None and len(r) > 2:
                    f.write('\t'.join([r[1]] + transcriptions(' '.join(r[2:]))) + '\n')
        return 0 if check(rows, sloleks) else 1
    if len(argv) >= 3 and argv[1] == 'names-common':
        names_common(argv[2])
        return 0
    if len(argv) >= 4 and argv[1] == 'compare':
        compare(argv[2], argv[3], argv[4] if len(argv) > 4 else None)
        return 0
    print(__doc__)
    return 2


if __name__ == '__main__':
    sys.exit(main(sys.argv))

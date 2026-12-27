#!/usr/bin/env python3
"""The pronunciations Wielki słownik języka polskiego PAN (WSJP, wsjp.pl) gives
for a list of words, for the hand tables of the Polish front end.

    python -X utf8 tools/formant/polish_wsjp.py lookup <words.txt> <out.tsv> [<cache dir>]

WSJP gives a pronunciation only where the reading of a word departs from the
rules of Polish spelling, and always for acronyms (its rules of compilation,
Zasady opracowania WSJP PAN, 9th edition, 2026: 2.5 Wymowa, 5.3): in square
brackets, the stressed vowel in bold, a hyphen between letters that are two
sounds or two syllables, "pot." before a colloquial variant. For each word of
the list (one a line) the search page and the print page of every entry whose
headword is the word are fetched, two seconds apart and kept in the cache
(C:/Users/hrvoj/laprdus-sources/polish/wsjp/cache by default), so that a word
is fetched once whatever runs later. The output has one line per entry and
pronunciation:

    word <TAB> entry id <TAB> part of speech <TAB> pronunciation <TAB> qualifier

where the pronunciation is written as WSJP writes it, with the stressed vowel
in capitals ([matemAtyka]); an entry without a pronunciation has an empty
one, and a word WSJP lacks the id "-". The pages are the dictionary's; only
these facts are kept from them.
"""
import html
import pathlib
import re
import sys
import time
import urllib.error
import urllib.parse
import urllib.request

CACHE = pathlib.Path("C:/Users/hrvoj/laprdus-sources/polish/wsjp/cache")
SITE = "https://wsjp.pl"
PAUSE = 2.0
AGENT = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) dictionary lookup, cached, one request every two seconds"
last_request = 0.0


def fetch(url, path):
    """The page at `url`, from the cache or the site; empty for a page the
    site does not have (kept in the cache as an empty file). A failure of the
    network is tried again three times, a minute apart at most."""
    global last_request
    if path.exists():
        return path.read_text(encoding="utf-8")
    for attempt in range(4):
        wait = last_request + PAUSE * (1 + 10 * attempt) - time.monotonic()
        if wait > 0:
            time.sleep(wait)
        request = urllib.request.Request(url, headers={"User-Agent": AGENT})
        try:
            with urllib.request.urlopen(request, timeout=60) as response:
                text = response.read().decode("utf-8")
            break
        except urllib.error.HTTPError as error:
            last_request = time.monotonic()
            if error.code == 404:
                text = ""
                break
            if attempt == 3:
                raise
        except (urllib.error.URLError, TimeoutError):
            last_request = time.monotonic()
            if attempt == 3:
                raise
    last_request = time.monotonic()
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(text, encoding="utf-8")
    return text


def clean(fragment):
    """Text of an HTML fragment, the stressed (bold) vowels in capitals."""
    fragment = re.sub(r'<b class="wymowa_b">(.*?)</b>', lambda m: m.group(1).upper(), fragment, flags=re.S)
    return re.sub(r"\s+", " ", html.unescape(re.sub(r"<[^>]+>", "", fragment))).strip()


def entries_of(word, cache):
    """The ids of the entries whose headword is the word."""
    safe = re.sub(r'[\\/:*?"<>|]', "_", word)
    page = fetch(f"{SITE}/szukaj/podstawowe/wyniki?szukaj={urllib.parse.quote(word)}", cache / "search" / f"{safe}.html")
    ids = []
    for link, title in re.findall(r'href="/haslo/podglad/(\d+)"[^>]*>(.*?)</a>', page, re.S):
        if clean(title) == word and link not in ids:
            ids.append(link)
    # A search that finds one entry shows it at once
    if not ids:
        heading = re.search(r"<h1>(.*?)</h1>", page, re.S)
        found = re.search(r"/haslo/do_druku/(\d+)", page)
        if heading and found and clean(heading.group(1)) == word:
            ids.append(found.group(1))
    return ids


def pronunciations(entry, cache):
    """The part of speech and the distinct (pronunciation, qualifier) pairs
    of an entry."""
    page = fetch(f"{SITE}/haslo/do_druku/{entry}", cache / "entry" / f"{entry}.html")
    speech = re.search(r'część mowy: <em>(.*?)</em>', page, re.S)
    found = []
    for block in re.findall(r'<div class="wymowa">\s*<p>(.*?)</p>', page, re.S):
        # [a] lub pot. [b]: each bracket with the qualifier before it
        for qualifier, reading in re.findall(r'(?:<em class="wymowa_i">(.*?)</em>\s*)?(\[.*?\])', block, re.S):
            pair = (clean(reading), clean(qualifier))
            if pair not in found:
                found.append(pair)
        if not re.search(r"\[", block):
            pair = (clean(block), "")
            if pair not in found:
                found.append(pair)
    return (clean(speech.group(1)) if speech else ""), found


def lookup(words_file, out_file, cache):
    words = [line.strip() for line in pathlib.Path(words_file).read_text(encoding="utf-8").splitlines()]
    # Written as it goes, so that an interrupted run keeps what it found
    with open(out_file, "w", encoding="utf-8", newline="\n") as out:
        for word in filter(None, words):
            lines = []
            ids = entries_of(word, cache)
            if not ids:
                lines.append(f"{word}\t-\t\t\t")
            for entry in ids:
                speech, found = pronunciations(entry, cache)
                for reading, qualifier in found or [("", "")]:
                    lines.append(f"{word}\t{entry}\t{speech}\t{reading}\t{qualifier}")
            out.write("".join(f"{line}\n" for line in lines))
            out.flush()
            print(lines[-1], flush=True)


def main():
    command, *rest = sys.argv[1:]
    if command == "lookup":
        lookup(rest[0], rest[1], pathlib.Path(rest[2]) if len(rest) > 2 else CACHE)
    else:
        sys.exit(__doc__)


if __name__ == "__main__":
    main()

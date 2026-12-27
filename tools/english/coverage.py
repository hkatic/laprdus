#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
coverage.py - How much of running English text the lexicon knows, by accent
and by kind of text.

The texts are ones the lexicon was not made from: nine pages of Wikimedia
projects, three for each accent, each about the accent's own country so that
it is written in its English (CC BY-SA 4.0; they are downloaded, never
checked in, and the report names each page's revision so that the count can
be repeated):

    everyday      a travel guide to a city (Wikivoyage)
    professional  the country's central bank (Wikipedia)
    academic      an observatory or telescope and its science (Wikipedia)

    python3 tools/english/coverage.py fetch DIR
    python3 -I tools/english/coverage.py count DIR --engine target/release/examples/english_phones

`fetch` writes each page's plain text and revision into DIR (a new, empty
folder outside the repository). `count` asks the engine how it knows every
word (`english_phones --known`) and writes `reports/coverage.json`, and the
words it reads by rule or letter by letter, most frequent first, into
`reports/coverage_review.tsv`: a review queue, since a rule's reading is a
prediction.
"""
import json
import re
import subprocess
import sys
import urllib.parse
import urllib.request
from collections import Counter
from pathlib import Path

REPORTS = Path(__file__).resolve().parent / "reports"
ACCENTS = ["en-US", "en-GB", "en-AU"]
PAGES = [
    ("en-US", "everyday", "en.wikivoyage.org", "Chicago"),
    ("en-US", "professional", "en.wikipedia.org", "Federal Reserve"),
    ("en-US", "academic", "en.wikipedia.org", "Hubble Space Telescope"),
    ("en-GB", "everyday", "en.wikivoyage.org", "London"),
    ("en-GB", "professional", "en.wikipedia.org", "Bank of England"),
    ("en-GB", "academic", "en.wikipedia.org", "Jodrell Bank Observatory"),
    ("en-AU", "everyday", "en.wikivoyage.org", "Sydney"),
    ("en-AU", "professional", "en.wikipedia.org", "Reserve Bank of Australia"),
    ("en-AU", "academic", "en.wikipedia.org", "Parkes Observatory"),
]
# How a word is known, best first (`en::standing_of()`); the first seven are
# words whose pronunciation a source has, the last two are predictions
STANDINGS = ["function", "verified", "confirmed", "single", "derived", "ending", "compound", "rules", "spelled"]
WORD = re.compile(r"[A-Za-z]+(?:['’][A-Za-z]+)*")


def name(accent, register):
    return "%s_%s" % (accent.replace("-", "_").lower(), register)


def fetch(folder):
    folder.mkdir(parents=True, exist_ok=True)
    if any(folder.iterdir()):
        sys.exit("%s is not empty" % folder)
    for accent, register, site, title in PAGES:
        query = urllib.parse.urlencode(
            {"action": "query", "format": "json", "prop": "extracts|revisions", "rvprop": "ids|timestamp", "explaintext": "1", "titles": title, "redirects": "1"}
        )
        request = urllib.request.Request("https://%s/w/api.php?%s" % (site, query), headers={"User-Agent": "coverage-count/1.0"})
        with urllib.request.urlopen(request, timeout=60) as answer:
            page = next(iter(json.load(answer)["query"]["pages"].values()))
        revision = page["revisions"][0]
        head = {"accent": accent, "register": register, "site": site, "title": page["title"], "revision": revision["revid"], "timestamp": revision["timestamp"]}
        (folder / (name(accent, register) + ".json")).write_text(json.dumps(head) + "\n", encoding="utf-8")
        (folder / (name(accent, register) + ".txt")).write_text(page["extract"], encoding="utf-8")
        print("%-22s %-28s revision %s, %d characters" % (name(accent, register), page["title"], revision["revid"], len(page["extract"])))


def count(folder, engine):
    texts = {}
    for accent, register, _, _ in PAGES:
        key = name(accent, register)
        words = [w.lower().replace("’", "'") for w in WORD.findall((folder / (key + ".txt")).read_text(encoding="utf-8"))]
        texts[key] = (json.loads((folder / (key + ".json")).read_text(encoding="utf-8")), Counter(words))
    types = sorted(set().union(*(counts for _, counts in texts.values())))
    answer = subprocess.run([engine, "--known"], input="\n".join(types) + "\n", capture_output=True, text=True, check=True)
    known = {}
    for line in answer.stdout.splitlines():
        word, *standing = line.split("\t")
        known[word] = dict(zip(ACCENTS, standing))
    report, queue = {"texts": [], "by_accent": {}, "by_register": {}}, Counter()
    sums = {}
    for key, (head, counts) in texts.items():
        accent = head["accent"]
        by = Counter()
        for word, n in counts.items():
            standing = known[word][accent]
            by[standing] += n
            if standing in ("rules", "spelled"):
                queue[(word, standing)] += n
        tokens = sum(counts.values())
        row = dict(head, tokens=tokens, types=len(counts), share={s: round(100.0 * by[s] / tokens, 2) for s in STANDINGS})
        row["from_a_source"] = round(100.0 * sum(by[s] for s in STANDINGS[:7]) / tokens, 2)
        report["texts"].append(row)
        for group, label in (("by_accent", accent), ("by_register", head["register"])):
            total = sums.setdefault((group, label), Counter())
            total.update(by)
        print("%-22s %6d words, %5d different: %5.2f %% from a source (%s)" % (key, tokens, len(counts), row["from_a_source"], ", ".join("%s %.1f" % (s, row["share"][s]) for s in STANDINGS if by[s])))
    for (group, label), by in sums.items():
        tokens = sum(by.values())
        report[group][label] = {"tokens": tokens, "from_a_source": round(100.0 * sum(by[s] for s in STANDINGS[:7]) / tokens, 2), "share": {s: round(100.0 * by[s] / tokens, 2) for s in STANDINGS}}
        print("%-22s %6d words: %5.2f %% from a source" % (label, tokens, report[group][label]["from_a_source"]))
    report["review"] = {"words": len(queue), "tokens": sum(queue.values())}
    (REPORTS / "coverage.json").write_text(json.dumps(report, indent=1, ensure_ascii=False) + "\n", encoding="utf-8")
    with open(REPORTS / "coverage_review.tsv", "w", encoding="utf-8") as out:
        out.write("# Words of the held-out texts the engine reads by rule or letter by letter, most frequent first\n")
        out.write("word\tread by\ttimes\n")
        for (word, standing), n in sorted(queue.items(), key=lambda item: (-item[1], item[0])):
            out.write("%s\t%s\t%d\n" % (word, standing, n))
    print("%d words in the review queue, %d of the texts' words" % (len(queue), sum(queue.values())))


def main():
    args = sys.argv[1:]
    if len(args) == 2 and args[0] == "fetch":
        fetch(Path(args[1]))
    elif len(args) == 4 and args[0] == "count" and args[2] == "--engine":
        count(Path(args[1]), args[3])
    else:
        sys.exit(__doc__)


if __name__ == "__main__":
    main()

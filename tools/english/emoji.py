#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
emoji.py - Writes data/en/emoji.json: the English names of the emoji.

The names are the `tts` annotations of the Unicode CLDR, for the emoji of
data/hr/emoji.json in their order: `en` for American English, and what
`en_001` and then `en_GB` or `en_AU` put in its place for British and
Australian English (a value of three up arrows inherits). The three accents
share the file; where they call an emoji by different names it has an entry
for each, with the accents it is for ("languages": ["en-GB", "en-AU"]). The
licence of the CLDR data is written into the file, because it has to go with
every copy of the data.

    python3 tools/english/emoji.py CLDR [--check]

CLDR is a folder with a copy of these files of the CLDR repository
(https://github.com/unicode-org/cldr, the tag release-48), each under the
name `common_<folder>_<file>`, and its LICENSE:

    common/annotations/{en,en_001,en_GB,en_AU}.xml
    common/annotationsDerived/{en,en_001,en_AU}.xml

`--check` writes nothing and fails if the file would change.
"""
import json
import sys
import xml.etree.ElementTree as ET
from pathlib import Path

REPO = Path(__file__).resolve().parents[2]
TARGET = REPO / "data/en/emoji.json"
INHERITED = "↑↑↑"
VARIATION = "️"
# Lowest first: what a later file names replaces what an earlier one did
CHAINS = {
    "en-US": ["annotationsDerived/en", "annotations/en"],
    "en-GB": ["annotationsDerived/en", "annotations/en", "annotationsDerived/en_001", "annotations/en_001", "annotations/en_GB"],
    "en-AU": [
        "annotationsDerived/en",
        "annotations/en",
        "annotationsDerived/en_001",
        "annotations/en_001",
        "annotationsDerived/en_AU",
        "annotations/en_AU",
    ],
}


def names(folder, name):
    found = {}
    for node in ET.parse(folder / ("common_" + name.replace("/", "_") + ".xml")).getroot().iter("annotation"):
        text = (node.text or "").strip()
        if node.get("type") == "tts" and text and text != INHERITED:
            found[node.get("cp").replace(VARIATION, "")] = text
    return found


def licence(path):
    """The licence as paragraphs."""
    paragraphs, current = [], []
    for line in path.read_text(encoding="utf-8").splitlines():
        if line.strip():
            current.append(line.strip())
        elif current:
            paragraphs.append(" ".join(current))
            current = []
    return paragraphs + ([" ".join(current)] if current else [])


def main():
    arguments = [a for a in sys.argv[1:] if a != "--check"]
    check = "--check" in sys.argv[1:]
    if len(arguments) != 1:
        sys.exit(__doc__)
    folder = Path(arguments[0])
    tables = {}
    for accent, chain in CHAINS.items():
        table = {}
        for name in chain:
            table.update(names(folder, name))
        tables[accent] = table
    wanted = json.loads((REPO / "data/hr/emoji.json").read_text(encoding="utf-8"))["entries"]
    entries, missing, apart = [], [], 0
    for entry in wanted:
        emoji = entry["emoji"]
        key = emoji.replace(VARIATION, "")
        by_name = {}
        for accent in CHAINS:
            text = tables[accent].get(key)
            if text is not None:
                by_name.setdefault(text, []).append(accent)
        if not by_name:
            missing.append(emoji)
        elif len(by_name) == 1 and len(next(iter(by_name.values()))) == len(CHAINS):
            entries.append({"emoji": emoji, "text": next(iter(by_name))})
        else:
            apart += 1
            for text, accents in by_name.items():
                entries.append({"emoji": emoji, "text": text, "languages": accents})
    head = {
        "version": "1.0",
        "description": "Emoji to English text dictionary for TTS (Unicode CLDR 48: the tts annotations of en.xml, "
        "en_001.xml, en_GB.xml and en_AU.xml; an entry with \"languages\" is for those accents alone)",
        "license": licence(folder / "LICENSE"),
    }
    lines = [json.dumps(head, ensure_ascii=False, indent=4)[:-2] + ",", '    "entries": [']
    for i, e in enumerate(entries):
        text = json.dumps(e, ensure_ascii=False)
        text = "{ " + text[1:-1] + " }"
        lines.append("        " + text + ("," if i + 1 < len(entries) else ""))
    text = "\n".join([*lines, "    ]", "}"]) + "\n"
    json.loads(text)
    print("%d emoji, %d of them named differently by the accents, %d without an English name: %s" % (len(wanted) - len(missing), apart, len(missing), " ".join(missing)))
    if check:
        if not TARGET.is_file() or TARGET.read_text(encoding="utf-8") != text:
            sys.exit("data/en/emoji.json is not what the CLDR files give")
        return
    TARGET.write_text(text, encoding="utf-8")


if __name__ == "__main__":
    main()

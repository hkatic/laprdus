"""Writes data/es/emoji.json: the Spanish names of the emoji.

The names are the `tts` annotations of the Unicode CLDR for es-419, and where
es-419 inherits (the value is three up arrows) or has none, those of es, for
the emoji of data/hr/emoji.json in their order. The licence of the CLDR data
is written into the file, because it has to go with every copy of the data.

    python tools/formant/spanish_emoji.py CLDR

CLDR is a folder with a copy of the CLDR repository's
common/annotations/{es_419,es}.xml and common/annotationsDerived/{es_419,es}.xml
and its LICENSE file (https://github.com/unicode-org/cldr).
"""

import json
import sys
import xml.etree.ElementTree as ET
from pathlib import Path

REPO = Path(__file__).resolve().parents[2]
INHERITED = "↑↑↑"
VARIATION = "️"


def names(path):
    found = {}
    for node in ET.parse(path).getroot().iter("annotation"):
        text = (node.text or "").strip()
        if node.get("type") == "tts" and text and text != INHERITED:
            found[node.get("cp").replace(VARIATION, "")] = text
    return found


def licence(path):
    """The paragraphs of the licence for the data files (the notice of the
    LDML specification, which comes first, is for other content)."""
    lines = path.read_text(encoding="utf-8").splitlines()
    start = next(i for i, line in enumerate(lines) if line.startswith("All other content"))
    copyright_line = next(line for line in lines if line.startswith("Copyright"))
    paragraphs, current = ["UNICODE LICENSE V3", copyright_line], []
    for line in lines[start + 1 :]:
        if line.strip():
            current.append(line.strip())
        elif current:
            paragraphs.append(" ".join(current))
            current = []
    return paragraphs + ([" ".join(current)] if current else [])


def main():
    folder = Path(sys.argv[1])
    table = {}
    # Lowest first: es derived, es, es-419 derived, es-419.
    for name in ("annotationsDerived/es", "annotations/es", "annotationsDerived/es_419", "annotations/es_419"):
        table.update(names(folder / f"{name}.xml"))
    wanted = json.loads((REPO / "data/hr/emoji.json").read_text(encoding="utf-8"))["entries"]
    entries, missing = [], []
    for entry in wanted:
        emoji = entry["emoji"]
        text = table.get(emoji.replace(VARIATION, ""))
        if text is None:
            missing.append(emoji)
        else:
            entries.append({"emoji": emoji, "text": text})
    head = {
        "version": "1.0",
        "description": "Emoji to Spanish text dictionary for TTS (Unicode CLDR es_419.xml and es.xml annotations, type tts)",
        "license": licence(folder / "LICENSE"),
    }
    lines = [json.dumps(head, ensure_ascii=False, indent=4)[:-2] + ",", '    "entries": [']
    lines += [f"        {json.dumps(e, ensure_ascii=False)}" + ("," if i + 1 < len(entries) else "") for i, e in enumerate(entries)]
    text = "\n".join([*lines, "    ]", "}"]) + "\n"
    text = text.replace('{"emoji": ', '{ "emoji": ').replace('"},', '" },').replace('"}\n', '" }\n')
    json.loads(text)
    (REPO / "data/es/emoji.json").write_text(text, encoding="utf-8")
    print(f"{len(entries)} emoji, {len(missing)} without a Spanish name: {' '.join(missing)}")


if __name__ == "__main__":
    main()

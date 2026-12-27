#!/usr/bin/env python3
"""Renders the Spanish listening set of docs/spanish.md.

    cargo xtask data && cargo build --release -p laprdus-cli
    python tools/formant/spanish_listening.py [OUT]

Reads the rows of the table "Listening set" (L01, L02 ...) and writes every
example in the three Spanish voices, and the ones marked "2x" at twice the rate
too, to OUT (build/spanish-listening, which git ignores), with texts.tsv, the
list of the files.
"""

import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
VOICES = [("zvonko", "Mateo"), ("stojan", "Gabriel"), ("mirsad", "Rafael")]


def examples():
    """(id, text, feature, whether at 2x too) of every row of the table."""
    for line in (ROOT / "docs" / "spanish.md").read_text(encoding="utf-8").splitlines():
        cells = [cell.strip() for cell in line.strip().strip("|").split("|")]
        if re.fullmatch(r"L\d\d", cells[0]):
            yield cells[0], cells[1], cells[2], "2x" in cells[2]


def main():
    out = Path(sys.argv[1]) if len(sys.argv) > 1 else ROOT / "build" / "spanish-listening"
    out.mkdir(parents=True, exist_ok=True)
    rows = []
    for number, text, feature, fast in examples():
        for voice, name in VOICES:
            for rate in ("1.0", "2.0") if fast else ("1.0",):
                file = f"{number}-{name}{'-2x' if rate == '2.0' else ''}.wav"
                command = [ROOT / "target" / "release" / "laprdus", "-D", ROOT / "data" / "voices"]
                command += ["-v", voice, "-L", "es", "-r", rate, "-o", out / file, text]
                subprocess.run(command, check=True, stdin=subprocess.DEVNULL, capture_output=True)
                rows.append(f"{file}\t{text}\t{feature}")
    (out / "texts.tsv").write_text("\n".join(["file\ttext\tfeature", *rows]) + "\n", encoding="utf-8")
    print(f"{len(rows)} files in {out}")


if __name__ == "__main__":
    main()

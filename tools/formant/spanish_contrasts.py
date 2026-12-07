#!/usr/bin/env python3
"""Renders the Spanish contrast set with two builds, for listening and measuring.

    python tools/formant/spanish_contrasts.py render OUT NAME=DIR [NAME=DIR ...]
        [--voices zvonko,stojan,mirsad] [--rates 1.0,1.7] [--only A,B]

Each DIR holds a build's `laprdus` CLI and its `spanish_phones` example
(`target/release/` and `target/release/examples/` copied side by side, with a
file SHA holding the commit). Every example is rendered by every build, voice and
rate into OUT/NAME/VOICE-RATE/ID.wav, with the segments the builder made
(`LAPRDUS_TRACE_SEGMENTS`) in ID.seg. Each run gets an empty configuration
folder of its own (`XDG_CONFIG_HOME`, `APPDATA` on Windows), so the user's
settings and dictionaries never reach it, and every build gets the same data
(`data/voices`) and the same options.

OUT/log.tsv has a row for every file: build, commit, example, issue, role, text,
expected reading, the phones the build's front end made, voice, its Spanish
name, language, rate, acceleration, duration and path. OUT/listening.txt has
one plain-text row for every example and voice at the first rate: the two files
under the neutral names A and B (the order drawn per row, the key in
OUT/key.tsv), with blanks for what the listener heard and which they prefer.

The examples are those of the report of 2026-12-07 on GitHub issue 1 (the
English audio terms of that report are kept as its trigger words, but they are
not Spanish words and are no norm), with native controls, the surrounding
system and the melody. `docs/spanish.md`, section 10, has the table.
"""

import argparse
import os
import random
import subprocess
import sys
import tempfile
import wave
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
NAMES = {"zvonko": "Mateo", "stojan": "Gabriel", "mirsad": "Rafael"}

# (id, issue, role, text, expected). Role: "trigger" is a word of the report,
# "control" one it named as a control, "native" a Spanish word added for the
# same contrast, "system" the rest of the profile, "melody" the clause kinds.
EXAMPLES = [
    # A. f, j and ch
    ("A01", "A", "trigger", "fecha", "[ˈfe.tʃa]"),
    ("A02", "A", "trigger", "frases", "[ˈfɾa.ses]"),
    ("A03", "A", "trigger", "oficial", "[o.fi.ˈsjal]"),
    ("A04", "A", "trigger", "juego", "[ˈxwe.ɣ̞o]"),
    ("A05", "A", "control", "fino", "[ˈfi.no]"),
    ("A06", "A", "control", "jefe", "[ˈxe.fe]"),
    ("A07", "A", "control", "chino", "[ˈtʃi.no]"),
    ("A08", "A", "control", "fuego", "[ˈfwe.ɣ̞o]"),
    ("A09", "A", "native", "café, ojo, ocho, oso", "[f] [x] [tʃ] [s] between vowels"),
    ("A10", "A", "native", "foca, jota, chota", "[f] [x] [tʃ] before o"),
    ("A11", "A", "native", "fuente, juez, frío, jirafa", "[fw] [xw] [fɾ] [x] before i"),
    # B. tap, trill and l
    ("B01", "B", "trigger", "breatines", "[bɾe.a.ˈt̪i.nes] (no Spanish word)"),
    ("B02", "B", "trigger", "gratuito", "[ɡɾa.ˈt̪wi.t̪o]"),
    ("B03", "B", "control", "glatuito", "[ɡla.ˈt̪wi.t̪o] (no Spanish word)"),
    ("B04", "B", "control", "brazo", "[ˈbɾa.so]"),
    ("B05", "B", "control", "plato", "[ˈpla.t̪o]"),
    ("B06", "B", "control", "pero, perro", "[ˈpe.ɾo] [ˈpe.ro]"),
    ("B07", "B", "control", "caro, carro", "[ˈka.ɾo] [ˈka.ro]"),
    ("B08", "B", "native", "grupo, gracias, gloria, blusa, brisa", "[ɡɾ] [ɡɾ] [ɡl] [bl] [bɾ]"),
    ("B09", "B", "native", "la gracia, la glacia", "[ɣ̞ɾ] [ɣ̞l] after a vowel"),
    # C. a velar before a nasal
    ("C01", "C", "trigger", "rognes", "[ˈroɣ̞.nes] (no Spanish word)"),
    ("C02", "C", "control", "magnesio", "[maɣ̞.ˈne.sjo]"),
    ("C03", "C", "control", "segmento", "[seɣ̞.ˈmen̪.t̪o]"),
    ("C04", "C", "native", "signo, dogma, digno, ignorar", "[ɣ̞] after i, o, i, i"),
    ("C05", "C", "native", "agnóstico, magno, enigma", "[ɣ̞] after a, a, i"),
    ("C06", "C", "native", "pague, pago, sigue, siga", "[ɣ̞] before e, o, e, a"),
    # D. d before the tap
    ("D01", "D", "trigger", "midrange", "[mi.ˈð̞ɾaŋ.xe] (English, read by Spanish rules)"),
    ("D02", "D", "control", "madre", "[ˈma.ð̞ɾe]"),
    ("D03", "D", "control", "padre", "[ˈpa.ð̞ɾe]"),
    ("D04", "D", "control", "piedra", "[ˈpje.ð̞ɾa]"),
    ("D05", "D", "native", "cuadra, ladrillo, dragón", "[ð̞ɾ] [ð̞ɾ] [d̪ɾ]"),
    ("D06", "D", "native", "cada, nada, lado", "[ð̞] between vowels"),
    # E. the glide w
    ("E01", "E", "trigger", "cuadro", "[ˈkwa.ð̞ɾo]"),
    ("E02", "E", "control", "cuatro", "[ˈkwa.t̪ɾo]"),
    ("E03", "E", "control", "codo", "[ˈko.ð̞o]"),
    ("E04", "E", "native", "cuando, cual, cuota, coma", "[kwa] [kwa] [kwo] [ko]"),
    ("E05", "E", "native", "agua, bueno, Juan, guapo", "[ɣ̞wa] [bwe] [xwa] [ɡwa]"),
    ("E06", "E", "native", "acuario, actuar, poeta", "[kwa] [t̪wa] [o.e] (hiatus)"),
    # F. p, t, k and s
    ("F01", "F", "trigger", "capa", "[ˈka.pa]"),
    ("F02", "F", "trigger", "pata", "[ˈpa.t̪a]"),
    ("F03", "F", "trigger", "tapa", "[ˈt̪a.pa]"),
    ("F04", "F", "trigger", "sala", "[ˈsa.la]"),
    ("F05", "F", "native", "la capa, una pata, esa tapa, la sala", "unstressed before stressed"),
    ("F06", "F", "native", "Toca la tapa de la caja con cuidado.", "a sentence of k, t, p"),
    ("F07", "F", "native", "casa, taza, papa, saca", "[ka] [t̪a] [pa] [sa]"),
    ("F08", "F", "native", "sopa, seda, silla, suma", "[s] at the head of a word"),
    ("F09", "F", "native", "Sus hermanos siempre visitan a sus suegros.", "[s] in a sentence"),
    ("F10", "F", "native", "taco, tela, tila, toro, tubo", "[t̪] before every vowel"),
    # G. the surrounding system
    ("G01", "G", "system", "niño, guitarra, vergüenza", "[ˈni.ɲo] [ɡi.ˈt̪a.ra] [β̞eɾ.ˈɣ̞wen.sa]"),
    ("G02", "G", "system", "caza, casa", "[ˈka.sa] twice (seseo)"),
    ("G03", "G", "system", "calló, cayó", "[ka.ˈʝo] twice (yeísmo)"),
    ("G04", "G", "system", "un vaso, la vaca", "[um ˈba.so] [la ˈβ̞a.ka]"),
    ("G05", "G", "system", "un dado, cada día", "[un̪ ˈd̪a.ð̞o] [ˈka.ð̞a ˈð̞i.a]"),
    ("G06", "G", "system", "un gato, mi gato", "[uŋ ˈɡa.t̪o] [mi ˈɣ̞a.t̪o]"),
    ("G07", "G", "system", "país, aire, río, rió", "[pa.ˈis] [ˈaj.ɾe] [ˈri.o] [ˈrjo]"),
    ("G08", "G", "system", "camión, joven, canciones", "[ka.ˈmjon] [ˈxo.β̞en] [kan.ˈsjo.nes]"),
    ("G09", "G", "system", "dímelo, dándoselo, rápidamente", "[ˈd̪i.me.lo] [ˈd̪an̪.d̪o.se.lo] [ˌra.pi.ð̞a.ˈmen̪.t̪e]"),
    ("G10", "G", "system", "Ella ya llegó con un yate.", "[ʝ] between vowels, [ɟʝ] after n"),
    # P. the melody
    ("P01", "P", "melody", "Viene mañana.", "statement: low fall"),
    ("P02", "P", "melody", "¿Viene mañana?", "yes/no question: low, then a rise"),
    ("P03", "P", "melody", "¿Cuándo viene mañana?", "question word: high, then down"),
    ("P04", "P", "melody", "¡Viene mañana!", "exclamation"),
    ("P05", "P", "melody", "Juan ¿cuándo vienes?", "question word after a vocative"),
    ("P06", "P", "melody", "Juan cuándo vienes?", "as NVDA may pass P05 (¿ removed at its default level)"),
    ("P07", "P", "melody", "Compramos pan, leche, huevos y café.", "a list"),
    ("P08", "P", "melody", "Si llueve mañana, no salimos, porque el camino está cerrado.", "three clauses"),
    ("P09", "P", "melody", "El documento se guardó correctamente en la carpeta principal.", "a long statement"),
]


def run(command, env=None, **kwargs):
    return subprocess.run(command, check=True, stdin=subprocess.DEVNULL, capture_output=True, env=env, **kwargs)


def isolated_env(folder):
    """The environment of one run: an empty configuration folder of its own."""
    env = dict(os.environ)
    env["LAPRDUS_TRACE_SEGMENTS"] = "1"
    if sys.platform == "win32":
        env["APPDATA"] = folder
    else:
        env["XDG_CONFIG_HOME"] = folder
        env.pop("APPDATA", None)
    return env


def duration_ms(path):
    with wave.open(str(path)) as w:
        return 1000.0 * w.getnframes() / w.getframerate()


def render(args):
    out = Path(args.out)
    builds = []
    for spec in args.builds:
        name, _, folder = spec.partition("=")
        folder = Path(folder)
        sha = (folder / "SHA").read_text().strip() if (folder / "SHA").exists() else "unknown"
        builds.append((name, folder, sha))
    voices = args.voices.split(",")
    rates = args.rates.split(",")
    only = set(args.only.split(",")) if args.only else None
    examples = [e for e in EXAMPLES if not only or e[1] in only or e[0] in only]
    log = ["build\tcommit\tid\tissue\trole\ttext\texpected\tphones\tvoice\tname\tlanguage\trate\tacceleration\tms\tpath"]
    files = {}
    for name, folder, sha in builds:
        for ident, issue, role, text, expected in examples:
            lines = run([folder / "spanish_phones", text], text=True).stdout.strip().splitlines()
            phones = " | ".join(" ".join(line.split("\t")[1:]) for line in lines)
            for voice in voices:
                for rate in rates:
                    target = out / name / f"{voice}-{rate}" / f"{ident}.wav"
                    target.parent.mkdir(parents=True, exist_ok=True)
                    command = [folder / "laprdus", "-D", ROOT / "data" / "voices", "-v", voice, "-L", "es"]
                    command += ["-r", rate, "-o", target, text]
                    with tempfile.TemporaryDirectory() as config:
                        done = run(command, env=isolated_env(config), text=True)
                    target.with_suffix(".seg").write_text(done.stderr, encoding="utf-8")
                    ms = duration_ms(target)
                    log.append(
                        f"{name}\t{sha}\t{ident}\t{issue}\t{role}\t{text}\t{expected}\t{phones}\t{voice}\t"
                        f"{NAMES[voice]}\tes\t{rate}\t1.0\t{ms:.0f}\t{target}"
                    )
                    files[(name, ident, voice, rate)] = target
    out.mkdir(parents=True, exist_ok=True)
    (out / "log.tsv").write_text("\n".join(log) + "\n", encoding="utf-8")
    if len(builds) == 2:
        listening(out, builds, examples, voices, rates[0], files)
    print(f"{len(log) - 1} files in {out}")


def listening(out, builds, examples, voices, rate, files):
    """Plain-text rows for a listener, two builds under neutral names."""
    draw = random.Random(20261207)
    rows = [
        "Listening rows. For every row play A and B, write the words you heard (first hearing, before reading",
        "the text if you can), then which you prefer. The key to A and B is in key.tsv.",
        "",
    ]
    key = ["id\tvoice\tA\tB"]
    for ident, issue, role, text, expected in examples:
        for voice in voices:
            pair = [builds[0][0], builds[1][0]]
            draw.shuffle(pair)
            a, b = (files[(name, ident, voice, rate)] for name in pair)
            key.append(f"{ident}\t{voice}\t{pair[0]}\t{pair[1]}")
            rows += [
                f"{ident} ({issue}, {role}) {NAMES[voice]}, rate {rate}",
                f"  text: {text}",
                f"  expected: {expected}",
                f"  A: {a}",
                f"  B: {b}",
                "  heard in A: ____________________   heard in B: ____________________",
                "  prefer: A / B / same     region of the listener: ________     notes: ________",
                "",
            ]
    (out / "listening.txt").write_text("\n".join(rows), encoding="utf-8")
    (out / "key.tsv").write_text("\n".join(key) + "\n", encoding="utf-8")


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    commands = parser.add_subparsers(dest="command", required=True)
    r = commands.add_parser("render")
    r.add_argument("out")
    r.add_argument("builds", nargs="+", help="NAME=DIR")
    r.add_argument("--voices", default="zvonko")
    r.add_argument("--rates", default="1.0")
    r.add_argument("--only", default="")
    args = parser.parse_args()
    if args.command == "render":
        render(args)


if __name__ == "__main__":
    main()

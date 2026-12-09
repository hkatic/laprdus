#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
listening.py - Renders the English listening set: the audio, its manifest, the
sheet for a first hearing, and the measurements of its melody and timing.

    cargo xtask data && cargo build --release -p laprdus-cli
    python3 tools/english/listening.py [OUT]          (the pitch needs numpy)

The items are the rows of `tools/english/listening.tsv`. Each is rendered in
en-US, en-GB and en-AU with the same settings (volume, pitch and inflection
at their defaults), by Michael alone or by Michael, John and Chris, at the
rate 1.0 and, where the row says so, at the fast rate 2.5. The user's
settings are not read: the configuration folder is an empty one of OUT.
OUT (build/english-listening, which git ignores) gets:

    listener/audio/C001.wav ...  the files, named by codes in a shuffled order
    listener/sheet.md   the first-hearing sheet: codes and questions only, no
                        text, no accent, no build; part 1 is every item by
                        Michael at the rate 1.0, part 2 the fast rate and the
                        other voices. A listener gets this folder alone.
    key/manifest.tsv    code, item, locale, voice, rate, text, commit, version
                        and the sha256 of the file: the key to the sheet
    key/measurements.tsv  for the melody items: the voiced pitch of the audio
                        (median, start, peak and when, end; Hz), the end
                        against the pitch 300 ms of speech before it (120 ms
                        at the rate 2.5; semitones) and against the lowest
                        pitch of that stretch, and the durations of the
                        vowels of the last clause from the engine's own
                        segment trace (LAPRDUS_TRACE_SEGMENTS)
    key/focus.tsv       the focus pair: the pitch and length of the stressed
                        vowels of "asked", "red" and "one" with the focus on
                        "red" (M07) and on "asked" (M08)
    key/lengthening.tsv the final lengthening: the stressed vowel of "report"
                        at the end of a statement (M01) and inside one (M13),
                        the last vowel of "ready" at the end (M09) and inside
                        (M14)

The measurements describe the audio; they say nothing about how natural it
sounds. No listener's answer is written by this script.
"""
import hashlib
import random
import re
import subprocess
import sys
import wave
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
CLI = ROOT / "target" / "release" / "laprdus"
PHONES = ROOT / "target" / "release" / "examples" / "english_phones"
LOCALES = ["en-US", "en-GB", "en-AU"]
VOICES = [("zvonko", "Michael"), ("stojan", "John"), ("mirsad", "Chris")]
FAST = "2.5"
FOCUS = "﷓"
VOWELS = {
    "ENKIT", "ENDRESS", "ENTRAP", "ENLOT", "ENSTRUT", "ENFOOT", "ENFLEECE", "ENGOOSE", "ENPALM", "ENTHOUGHT",
    "ENNURSE", "ENFACE", "ENGOAT", "ENPRICE", "ENCHOICE", "ENMOUTH", "ENNEAR", "ENSQUARE", "ENCURE", "ENSCHWA",
    "ENHAPPY", "ENERR",
}  # fmt: skip
TRACE_VOWELS = "aeiouæɐɑɒəɛɚɜɝɪɔʉʊʌ"

QUESTIONS = {
    "melody": [
        "Is it a statement, a question, an exclamation, or can you not tell?",
        "Which English do you hear: American, British, Australian, another, or can you not tell?",
        "How natural is the rise and fall of the voice, from 1 (not at all) to 5 (as a person would say it)?",
    ],
    "words": [
        "Write down what you heard.",
        "Which English do you hear: American, British, Australian, another, or can you not tell?",
        "Was any word hard to make out? Which?",
    ],
    "letters": ["Write down the letters you heard, in order."],
    "digits": ["Write down every figure and sign you heard, in order."],
}


def items():
    for line in (ROOT / "tools/english/listening.tsv").read_text(encoding="utf-8").splitlines():
        if line.startswith("#") or line.startswith("id\t") or not line.strip():
            continue
        number, text, question, voices, rates = line.split("\t")
        yield number, text, question, voices, rates


def engine_text(text):
    """{word} as the engine's focus mark before each of the words."""
    return re.sub(r"\{([^}]*)\}", lambda m: " ".join(FOCUS + w for w in m.group(1).split()), text)


def read_wave(path):
    with wave.open(str(path)) as w:
        return w.readframes(w.getnframes()), w.getframerate()


def pitch_track(path):
    """The voiced pitch every 10 ms (0 where there is no voice): the autocorrelation of
    tools/formant/pitch.py."""
    import numpy as np

    frames, rate = read_wave(path)
    x = np.frombuffer(frames, dtype=np.int16).astype(float) / 32768
    win, step = int(rate * 0.04), int(rate * 0.010)
    lo, hi = int(rate / 400), int(rate / 55)
    top = np.max(np.abs(x)) + 1e-9
    out = []
    for s in range(0, len(x) - win, step):
        fr = x[s : s + win] - x[s : s + win].mean()
        if np.sqrt((fr**2).mean()) < 0.03 * top:
            out.append(0.0)
            continue
        ac = np.correlate(fr, fr, "full")[win - 1 :]
        ac = ac / (ac[0] + 1e-12) / (1 - np.arange(win) / win)
        k = lo + int(np.argmax(ac[lo:hi]))
        near = [j for j in range(lo, hi) if ac[j] > 0.9 * ac[k] and ac[j] >= ac[j - 1] and ac[j] >= ac[j + 1]]
        if near:
            k = near[0]
        out.append(rate / k if ac[k] > 0.45 else 0.0)
    return out


def smoothed(track):
    """The voiced frames of runs of at least three, without the frames more than 35 % off the median of
    their neighbours within 30 ms: a voice moves a few percent in 10 ms, so such a frame (an octave off at
    the edge of a voiceless consonant, mostly) is the tracker's error. Runs of five, or a median of five,
    would lose the final rise of a question at the rate 2.5, which is that short. A single unvoiced frame
    between two voiced ones is the tracker losing the voice for 10 ms, shorter than any consonant: it gets
    the mean of its neighbours."""
    track = list(track)
    for k in range(1, len(track) - 1):
        if track[k] == 0 and track[k - 1] > 0 and track[k + 1] > 0:
            track[k] = (track[k - 1] + track[k + 1]) / 2
    runs, run = [], []
    for k, f in enumerate(track + [0.0]):
        if f > 0:
            run.append((k, f))
        else:
            if len(run) >= 3:
                runs.append(run)
            run = []
    out = []
    for run in runs:
        for n, (k, f) in enumerate(run):
            near = sorted(g for m, (_, g) in enumerate(run[max(0, n - 3) : n + 4], start=max(0, n - 3)) if m != n)
            middle = near[len(near) // 2]
            if 0.74 < f / middle < 1.35:
                out.append((k, f))
    return out


def pitch_summary(track, rate):
    import math

    voiced = smoothed(track)
    if len(voiced) < 6:
        return None
    values = sorted(f for _, f in voiced)
    median = values[len(values) // 2]
    start, end = voiced[0][1], voiced[-1][1]
    peak_at, peak = max(voiced, key=lambda kf: kf[1])
    # The pitch 300 ms of speech before the end (scaled by the rate): the voiced frame nearest to it,
    # if one is within 100 ms
    back = voiced[-1][0] - round(30 / rate)
    k, before = min(voiced, key=lambda kf: abs(kf[0] - back))
    final = 12 * math.log2(end / before) if abs(k - back) <= 10 else float("nan")
    # The end against the lowest pitch of that stretch: what tells a fall-rise from a fall
    lowest = min(f for k, f in voiced if k >= back)
    rise = 12 * math.log2(end / lowest)
    return median, start, peak, peak_at / 100.0, end, final, rise


def segments(stderr):
    """The vowels of the last clause of the engine's segment trace, [(set, ms, start in ms from the clause's
    start)], the parts of one vowel joined; and the number of clauses."""
    clauses, current = [], []
    for line in stderr.splitlines():
        if line.startswith("segments"):
            current = []
            clauses.append(current)
            continue
        fields = line.split()
        if len(fields) >= 3 and fields[0].isdigit() and fields[1].isdigit():
            current.append((fields[2], int(fields[1]), int(fields[0])))
    if not clauses:
        return [], 0
    vowels = []
    for name, ms, start in clauses[-1]:
        if name in VOWELS:
            if vowels and vowels[-1][0] == name and vowels[-1][3]:
                vowels[-1][1] += ms
            else:
                vowels.append([name, ms, start, True])
        elif vowels:
            vowels[-1][3] = False
    return [(name, ms, start) for name, ms, start, _ in vowels], len(clauses)


def vowel_peaks(track, vowels):
    """The highest pitch of each vowel and the 50 ms after it (an accent's peak may come late), in Hz, from
    the frames `smoothed()` keeps; 0 where none is voiced. For a file of one clause, which starts at the
    clause's start."""
    kept = dict(smoothed(track))
    out = []
    for _, ms, start in vowels:
        frames = [kept[k] for k in range(start // 10, (start + ms + 50) // 10 + 1) if k in kept]
        out.append(round(max(frames)) if frames else 0)
    return out


def stresses(text, locale):
    """The stress of each vowel of the last clause, as the front end gives it (1 main, 2 secondary, 0)."""
    done = subprocess.run([PHONES, "--locale", locale, text], capture_output=True, text=True, check=True)
    trace = done.stdout.split("\t", 1)[-1].strip().split("‖")[-1]
    out = []
    for word in trace.split():
        for syllable in word.split("."):
            if any(c in TRACE_VOWELS for c in syllable):
                out.append(1 if "ˈ" in syllable else 2 if "ˌ" in syllable else 0)
    return out


def main():
    out = Path(sys.argv[1]) if len(sys.argv) > 1 else ROOT / "build" / "english-listening"
    for folder in ("listener/audio", "key", "settings"):
        (out / folder).mkdir(parents=True, exist_ok=True)
    empty = str(out / "settings")
    env = {"LAPRDUS_TRACE_SEGMENTS": "1", "PATH": "/usr/bin:/bin", "HOME": empty, "XDG_CONFIG_HOME": empty}
    commit = subprocess.run(["git", "-C", str(ROOT), "rev-parse", "--short", "HEAD"], capture_output=True, text=True).stdout.strip()
    version = re.search(r'^version = "([^"]+)"', (ROOT / "Cargo.toml").read_text(encoding="utf-8"), re.M).group(1)

    renders = []
    for number, text, question, voices, rates in items():
        for locale in LOCALES:
            for voice, name in VOICES if voices == "all" else VOICES[:1]:
                for rate in ("1.0", FAST) if rates == "both" else ("1.0",):
                    renders.append((number, text, question, locale, voice, name, rate))
    order = list(range(len(renders)))
    random.Random(commit).shuffle(order)
    code_of = {k: f"C{n + 1:03d}" for n, k in enumerate(order)}

    manifest, measured, spans = [], [], {}
    for k, (number, text, question, locale, voice, name, rate) in enumerate(renders):
        code = code_of[k]
        path = out / "listener" / "audio" / f"{code}.wav"
        command = [CLI, "-D", ROOT / "data" / "voices", "-v", voice, "-L", locale, "-r", rate, "-o", path]
        if question == "letters":
            command.append("-s")
        command.append(engine_text(text))
        done = subprocess.run(command, stdin=subprocess.DEVNULL, capture_output=True, text=True, check=True, env=env)
        digest = hashlib.sha256(path.read_bytes()).hexdigest()
        manifest.append((code, number, locale, name, rate, text, commit, version, digest))
        if question == "melody":
            vowels, clauses = segments(done.stderr)
            stress = stresses(engine_text(text), locale)
            row = [number, locale, name, rate]
            try:
                track = pitch_track(path)
            except ImportError:
                track = None
            summary = pitch_summary(track, float(rate)) if track else None
            if summary:
                median, start, peak, peak_at, end, final, rise = summary
                row += ["%.0f" % median, "%.0f" % start, "%.0f" % peak, "%.2f" % peak_at, "%.0f" % end, "%+.1f" % final, "%.1f" % rise]
            else:
                row += ["-"] * 7
            peaks = vowel_peaks(track, vowels) if track and clauses == 1 else [0] * len(vowels)
            if len(stress) == len(vowels):
                spans[(number, locale, name, rate)] = [(v, s, p) for v, s, p in zip(vowels, stress, peaks)]
            row.append(
                " ".join(
                    f"{n[2:].lower()}{'ˈ' if s == 1 else ''}:{ms}" + (f"/{p}Hz" if p else "")
                    for (n, ms, _), s, p in zip(vowels, stress + [0] * len(vowels), peaks)
                )
            )
            measured.append(row)

    with open(out / "key" / "manifest.tsv", "w", encoding="utf-8") as f:
        f.write("code\titem\tlocale\tvoice\trate\ttext\tcommit\tversion\tsha256\n")
        for row in sorted(manifest):
            f.write("\t".join(row) + "\n")
    with open(out / "key" / "measurements.tsv", "w", encoding="utf-8") as f:
        f.write("# The voiced pitch of the audio (Hz; the peak's time in s; the end against the pitch 300 ms of speech\n")
        f.write("# before it, 120 ms at the rate 2.5, in semitones, nan where there is no voice then; the end against\n")
        f.write("# the lowest pitch of that stretch, which tells a fall-rise from a fall), and the durations of the\n")
        f.write("# vowels of the last clause from the engine's segment trace (ms; ˈ the main stress), with the highest\n")
        f.write("# pitch in each vowel and the 50 ms after it where the file is one clause (Hz)\n")
        f.write("item\tlocale\tvoice\trate\tmedian\tstart\tpeak\tpeak at\tend\tend movement\trise from the low\tvowels\n")
        for row in measured:
            f.write("\t".join(row) + "\n")
    # The final lengthening: one vowel of one word at the end of a statement and inside one
    with open(out / "key" / "lengthening.tsv", "w", encoding="utf-8") as f:
        f.write("# The same vowel of the same word at the end of a statement and inside one (ms): the stressed vowel\n")
        f.write("# of report (M01 at the end, M13 inside) and the last vowel of ready (M09 at the end, M14 inside)\n")
        f.write("word\tlocale\tvoice\trate\tat the end\tinside\tratio\n")
        picks = (
            ("report", "M01", "M13", lambda v: [w[1] for w, s, _ in v if s == 1][-1], lambda v: [w[1] for w, s, _ in v if s == 1][0]),
            ("ready", "M09", "M14", lambda v: v[-1][0][1], lambda v: v[2][0][1]),
        )
        for word, final, inner, at_end, inside in picks:
            for locale in LOCALES:
                for _, name in VOICES:
                    for rate in ("1.0", FAST):
                        a, b = spans.get((final, locale, name, rate)), spans.get((inner, locale, name, rate))
                        if a and b:
                            x, y = at_end(a), inside(b)
                            f.write(f"{word}\t{locale}\t{name}\t{rate}\t{x}\t{y}\t{x / y:.2f}\n")
    # The focus pair: the peaks and lengths of the stressed vowels of asked, red and one, with the focus on
    # red (M07) and on asked (M08)
    with open(out / "key" / "focus.tsv", "w", encoding="utf-8") as f:
        f.write("# I asked for the red one: the stressed vowels of asked, red and one, their highest pitch (Hz) and\n")
        f.write("# length (ms), with the focus on red (M07) and on asked (M08)\n")
        f.write("locale\tvoice\trate\tfocus\tasked\tred\tone\n")
        for locale in LOCALES:
            for _, name in VOICES:
                for rate in ("1.0", FAST):
                    for item, focus in (("M07", "red"), ("M08", "asked")):
                        v = spans.get((item, locale, name, rate))
                        if v:
                            cells = [f"{p} Hz {w[1]} ms" for w, s, p in v if s == 1]
                            f.write("\t".join([locale, name, rate, focus] + cells) + "\n")

    first = [k for k, r in enumerate(renders) if r[5] == "Michael" and r[6] == "1.0"]
    second = [k for k in range(len(renders)) if k not in set(first)]
    lines = [
        "# Listening sheet",
        "",
        "Listen to each file in the order of this sheet, once, before you answer. Do not open the other files of",
        "the folder, and do not look for what the files say: the sheet does not tell, on purpose. You may listen",
        "a second time after you have written your first answer; mark what you change.",
        "",
        "Please say first, in a line: which English you speak natively, and where you grew up.",
        "",
    ]
    for title, part in (("Part 1", first), ("Part 2: the same kinds of file, other voices and a faster rate", second)):
        lines += [f"## {title}", ""]
        for k in sorted(part, key=lambda k: code_of[k]):
            lines.append(f"### {code_of[k]}")
            lines += [f"- {q}" for q in QUESTIONS[renders[k][2]]]
            lines.append("")
    (out / "listener" / "sheet.md").write_text("\n".join(lines), encoding="utf-8")
    print(f"{len(renders)} files in {out / 'listener' / 'audio'}; {len(first)} in part 1 of the sheet; {len(measured)} measured")


if __name__ == "__main__":
    main()

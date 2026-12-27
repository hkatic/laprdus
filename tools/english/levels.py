#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
levels.py - The level of the English consonants against their vowels.

Renders words with the laprdus CLI, asks the engine where each segment lies
in the audio (LAPRDUS_TRACE_SEGMENTS=1 makes the builder print its segment
table) and measures the consonant at the head of each word the way Jongman,
Wayland and Wong (2000, JASA 108:1252; "JWW00") measured their fricatives:
the rms of the whole noise, less the rms of the vowel where it is loudest,
taken there over 25 ms (their three pitch periods of a man's voice), in dB.
Their Table V (p. 1259; twenty speakers of American English, the fricative
before six vowels) is printed beside the engine's values:

    f -20.8   v -13.1   th -21.9   dh -14.0   s -11.0   z -9.0   sh -9.9   zh -8.3

The stops are measured the same way, the burst and the breath after it
apart, and h as a whole; and the burst as Zue (1976, MIT thesis, Table 5.I;
"Z76") measured it in three men: the rms of the first 10 to 15 ms of the
release under the loudest of the utterance:

    p -27.6   t -16.6   k -17.2   b -28.0   d -15.8   g -16.6

Usage:

    levels.py CLI [--data data/voices] [--locale en-US] [--voice zvonko] [--rate 1.0]

Needs nothing but Python 3.
"""
import argparse
import array
import math
import os
import subprocess
import sys
import tempfile
import wave

# Jongman, Wayland and Wong 2000, Table V: noise minus vowel, dB
JWW00 = {"f": -20.8, "v": -13.1, "th": -21.9, "dh": -14.0, "s": -11.0, "z": -9.0, "sh": -9.9, "zh": -8.3}

# Zue 1976 (MIT thesis; "Z76"), Table 5.I, p. 113: the rms of the burst of a stop before a stressed
# vowel, three men, fifteen vowels, in dB under the loudest of the utterance
Z76 = {"ENP": -27.6, "ENT": -16.6, "ENK": -17.2, "ENB": -28.0, "END": -15.8, "ENG": -16.6}

# The consonant, the name of its phone in the builder's table, and words
# that begin with it before different vowels
WORDS = [
    ("f", "ENF", ["feet", "fat", "fought", "foot", "food", "fade"]),
    ("v", "ENV", ["veal", "vat", "vault", "vote", "van", "vague"]),
    ("th", "ENTH", ["thief", "thatch", "thought", "thud", "theme", "thick"]),
    ("dh", "ENDH", ["these", "that", "those", "though", "then", "they"]),
    ("s", "ENS", ["seat", "sat", "sought", "soap", "soup", "safe"]),
    ("z", "ENZ", ["zeal", "zap", "zone", "zoo", "zip", "zest"]),
    ("sh", "ENSH", ["sheep", "shack", "shop", "show", "shoe", "shape"]),
    ("zh", "ENZH", ["genre"]),
    ("h", "ENH", ["heat", "hat", "hot", "hope", "who", "hate"]),
    ("p", "ENP", ["peak", "pat", "pot", "pole", "pool", "pay"]),
    ("t", "ENT", ["team", "tap", "top", "toe", "tool", "take"]),
    ("k", "ENK", ["keep", "cat", "cot", "coat", "cool", "cake"]),
    ("b", "ENB", ["beat", "bat", "bought", "boat", "boot", "bake"]),
    ("d", "END", ["deep", "dad", "dot", "dome", "do", "day"]),
    ("g", "ENG", ["geese", "gap", "got", "goat", "goose", "gate"]),
]


def render(args, word):
    """The samples of a word and its segments: (start ms, ms, phone, kind)."""
    with tempfile.TemporaryDirectory() as folder:
        path = os.path.join(folder, "word.wav")
        environment = dict(os.environ, LAPRDUS_TRACE_SEGMENTS="1")
        command = [args.cli, "-D", args.data, "-v", args.voice, "-L", args.locale, "-r", str(args.rate), "-o", path, word]
        done = subprocess.run(command, env=environment, stdin=subprocess.DEVNULL, capture_output=True, text=True, check=True)
        with wave.open(path, "rb") as audio:
            rate = audio.getframerate()
            samples = array.array("h")
            samples.frombytes(audio.readframes(audio.getnframes()))
    segments = []
    for line in done.stderr.splitlines():
        fields = line.split()
        if len(fields) >= 4 and fields[0].isdigit() and fields[1].isdigit():
            segments.append((float(fields[0]), float(fields[1]), fields[2], fields[3]))
    return samples, rate, segments


def rms_db(samples, rate, start_ms, stop_ms):
    first, last = int(start_ms * rate / 1000), int(stop_ms * rate / 1000)
    part = samples[first:last]
    if not part:
        return float("nan")
    power = sum(v * v for v in part) / len(part)
    return 10 * math.log10(power) if power > 0 else -120.0


def lowpass(samples, rate, cutoff, taps=101):
    """The samples under a frequency: a windowed sinc."""
    middle = taps // 2
    kernel = []
    for k in range(taps):
        x = k - middle
        ideal = 2.0 * cutoff / rate if x == 0 else math.sin(2.0 * math.pi * cutoff * x / rate) / (math.pi * x)
        kernel.append(ideal * (0.54 - 0.46 * math.cos(2.0 * math.pi * k / (taps - 1))))
    total = sum(kernel)
    kernel = [v / total for v in kernel]
    padded = [0.0] * middle + [float(v) for v in samples] + [0.0] * middle
    return [sum(kernel[k] * padded[n + k] for k in range(taps)) for n in range(len(samples))]


def loudest_db(samples, rate, start_ms, stop_ms, window_ms=25.0):
    """The loudest 25 ms between two times."""
    best, at = -120.0, start_ms
    while at + window_ms <= stop_ms:
        best = max(best, rms_db(samples, rate, at, at + window_ms))
        at += 5.0
    return best


def measure(args, phone, word):
    """Levels re the vowel: the whole consonant's noise, or the burst and the breath of a stop."""
    samples, rate, segments = render(args, word)
    own = [s for s in segments if s[2] == phone]
    if not own:
        return None
    k = segments.index(own[0])
    # The breath after p, t, k is listed as the phone h
    parts = {}
    j = k
    while j < len(segments) and (segments[j][2] == phone or (segments[j][2] == "ENH" and phone in ("ENP", "ENT", "ENK"))):
        start, ms, name, kind = segments[j]
        label = "breath" if name == "ENH" and phone != "ENH" else kind
        parts[label] = (start, start + ms)
        j += 1
    if j >= len(segments):
        return None
    vowel = loudest_db(samples, rate, segments[j][0], segments[j][0] + segments[j][1])
    levels = {label: rms_db(samples, rate, a, b) - vowel for label, (a, b) in parts.items()}
    if "release" in parts and phone in Z76:
        # As Zue measured the burst: the first 10 to 15 ms of the release (here 12.5, or the whole
        # burst where b, d or g has a shorter one), against the loudest stretch of the utterance
        # (his window is not given: 12.5 ms too), in his band, which ended at 5 kHz. Whether his
        # waveform was pre-emphasized he does not say: here it is not.
        band = lowpass(samples, rate, 5000.0)
        start, stop = parts["release"]
        whole = loudest_db(band, rate, 0.0, len(band) * 1000.0 / rate, window_ms=12.5)
        levels["as Z76"] = rms_db(band, rate, start, min(start + 12.5, stop)) - whole
    return levels


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("cli")
    ap.add_argument("--data", default="data/voices")
    ap.add_argument("--locale", default="en-US")
    ap.add_argument("--voice", default="zvonko")
    ap.add_argument("--rate", type=float, default=1.0)
    args = ap.parse_args()
    print("%s, %s, rate %g: the consonant less the loudest 25 ms of its vowel, dB (mean of the words)" % (args.locale, args.voice, args.rate))
    for name, phone, words in WORDS:
        sums, count = {}, 0
        for word in words:
            levels = measure(args, phone, word)
            if levels is None:
                print("  %s: no %s in %s" % (name, phone, word), file=sys.stderr)
                continue
            count += 1
            for label, db in levels.items():
                sums[label] = sums.get(label, 0.0) + db
        if not count:
            continue
        text = "  ".join("%s %6.1f" % (label, total / count) for label, total in sums.items())
        target = "   JWW00 %.1f" % JWW00[name] if name in JWW00 else ""
        if phone in Z76:
            target = "   Z76 %.1f" % Z76[phone]
        print("  %-3s %s%s" % (name, text, target))


if __name__ == "__main__":
    main()

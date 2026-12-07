#!/usr/bin/env python3
"""Measures s and the bursts of p, t, k in native recordings and in Laprdus's
rendering of the same sentences or words.

    python spanish_native.py hiss SENTENCES.tsv OUT    # s in read sentences
    python spanish_native.py bursts WORDS.tsv OUT      # word-initial p, t, k

SENTENCES.tsv has the columns `path` (a native recording) and `text`; Mateo
reads each text at the speaker's rate (the span of the speech matched). The
second look at the report of 2026-12-07 used 168 sentences of OpenSLR 72, 73
and 75 (Guevara-Rukoz et al. 2020, CC BY-SA 4.0). WORDS.tsv has `path` and
`word`; Mateo reads each word at rate 1.0. That look used Lingua Libre's
Spanish words of three men from Colombia, Peru and Venezuela (CC BY-SA 4.0).
OUT is a folder for the renderings, outside the repository: nothing of the
recordings belongs in it. Needs `cargo build --release -p laprdus-cli`, numpy,
scipy, soundfile and praat-parselmouth. "Measurements" in docs/spanish.md has
the results and their limits.

hiss: every stretch of at least 30 ms with voiced frames within 50 ms on both
sides, where the 3.5-8 kHz band is louder than the band under 1.5 kHz, and
within 35 dB of the vowels: its top (dB re the median level of the loudest
voiced frames), its rise and fall (from 20 to 3 dB under its top, in that
band), and the lowest level of the whole signal between the last voiced frame
before it and its top, and between its top and the next voiced frame. No
alignment is needed, but an s that is aspirated or voiced is not found.

bursts: p and t before a vowel, k before a and o, at the head of a word. The
first 6 ms after the onset of the burst, the spectrum over
0.5-8 kHz (the band of the engine's friction, FRICATION_CUTOFF) in four bands
re the whole, the burst's level re the vowel's top, the voice onset time, the
breath between burst and voice. A word whose voice begins within 3 ms or after
70 ms of the burst, or whose burst lies 35 dB under the vowel, is left out.
"""

import csv
import os
import subprocess
import sys
import tempfile
from math import gcd
from pathlib import Path

import numpy as np
import parselmouth
import soundfile
from scipy.signal import butter, resample_poly, sosfiltfilt

ROOT = Path(__file__).resolve().parents[2]
CLI = ROOT / "target" / "release" / "laprdus"
FS = 22050


def load(path):
    x, fs = soundfile.read(str(path), always_2d=True)
    x = x.mean(axis=1)
    if fs != FS:
        g = gcd(int(fs), FS)
        x = resample_poly(x, FS // g, int(fs) // g)
    return x - x.mean()


def envelope(x, ms):
    n = max(3, int(FS * ms / 1000))
    w = np.hanning(n)
    return np.sqrt(np.convolve(x * x, w / w.sum(), "same") + 1e-14)


def db(v):
    return 20 * np.log10(np.maximum(v, 1e-9))


def voiced(x, floor=55):
    """Times (ms) and voicing of Praat's autocorrelation pitch, every 2 ms."""
    pitch = parselmouth.Sound(x, FS).to_pitch_ac(
        time_step=0.002, pitch_floor=floor, pitch_ceiling=320, voicing_threshold=0.45
    )
    return pitch.xs() * 1000, pitch.selected_array["frequency"] > 0


def speak(text, rate, wav):
    with tempfile.TemporaryDirectory() as config:
        env = dict(os.environ, XDG_CONFIG_HOME=config)
        env.pop("APPDATA", None)
        command = [CLI, "-D", ROOT / "data" / "voices", "-v", "zvonko", "-L", "es", "-r", f"{rate:.3f}", "-o", wav, text]
        subprocess.run(command, env=env, check=True, capture_output=True, stdin=subprocess.DEVNULL)


def span(x):
    e = db(envelope(x, 20))
    idx = np.where(e > e.max() - 35)[0]
    return (idx[-1] - idx[0]) / FS * 1000


def hissing(x):
    """(ms, top, rise, fall, lowest before, lowest after) of every stretch of hiss."""
    hop = int(0.002 * FS)
    band = lambda lo, hi: sosfiltfilt(butter(4, [lo, hi], "bp", fs=FS, output="sos"), x)  # noqa: E731
    total = db(envelope(x, 6))[::hop]
    high = db(envelope(band(3500, 7900), 6))[::hop]
    low = db(envelope(sosfiltfilt(butter(4, 1500, "lp", fs=FS, output="sos"), x), 6))[::hop]
    t, v = voiced(x)
    v = np.interp(np.arange(len(total)) * 2.0, t, v.astype(float)) > 0.5
    vowel = np.median(total[v & (total > total.max() - 25)])
    hiss = (high > low) & (high > vowel - 35)
    out, k = [], 0
    while k < len(hiss):
        if not hiss[k]:
            k += 1
            continue
        a = k
        while k < len(hiss) and hiss[k]:
            k += 1
        b = k
        if (b - a) * 2 < 30 or not (v[max(0, a - 25) : a].any() and v[b : b + 25].any()):
            continue
        top = high[a:b].max()
        peak = a + int(np.argmax(high[a:b]))
        before = high[max(0, a - 15) : peak + 1]
        under = np.where(before < top - 20)[0]
        near = int(np.argmax(before > top - 3))
        rise = (near - (under[-1] if len(under) and under[-1] < near else 0)) * 2.0
        after = high[peak : min(len(high), b + 15)]
        last = np.where(after > top - 3)[0][-1]
        fall = ((int(np.argmax(after < top - 20)) if (after < top - 20).any() else len(after) - 1) - last) * 2.0
        voice_before = a - int(np.argmax(v[:a][::-1])) if v[:a].any() else a
        voice_after = b + int(np.argmax(v[b:])) if v[b:].any() else b
        out.append(
            (
                (b - a) * 2.0,
                top - vowel,
                rise,
                fall,
                total[max(0, voice_before - 1) : peak + 1].min() - vowel,
                total[peak : voice_after + 1].min() - vowel,
            )
        )
    return out


def hiss(table, out):
    out.mkdir(parents=True, exist_ok=True)
    native, ours = [], []
    for k, row in enumerate(table):
        x = load(row["path"])
        wav = out / f"{k:04d}.wav"
        if not wav.exists():
            speak(row["text"], 1.0, wav)
            speak(row["text"], max(0.6, min(2.5, span(load(wav)) / span(x))), wav)
        native += hissing(x)
        ours += hissing(load(wav))
    for name, rows in (("native", native), ("ours", ours)):
        a = np.median(np.array(rows), axis=0)
        print(
            f"{name:7} n {len(rows):4}  ms {a[0]:5.1f}  top {a[1]:5.1f} dB  rise {a[2]:4.1f} ms  fall {a[3]:4.1f} ms"
            f"  lowest before {a[4]:5.1f} dB  after {a[5]:5.1f} dB"
        )


EDGES = (500, 1500, 3000, 5000, 8000)


def burst(x):
    e = db(envelope(x, 3))
    top = e.max()
    lead = e[: int(0.05 * FS)]
    floor = np.percentile(lead, 50) if np.percentile(lead, 50) < top - 35 else np.percentile(e, 3)
    onset = int(np.argmax(e > floor + 18))
    t, v = voiced(x, 60)
    later = t[(t > onset / FS * 1000 + 3) & v]
    if not len(later):
        return None
    vot = later[0] - onset / FS * 1000
    if not 3 <= vot <= 70:
        return None
    voice = int(later[0] / 1000 * FS)
    vowel = db(envelope(x, 5))[voice : voice + int(0.12 * FS)].max()
    level = e[onset : onset + int(0.012 * FS)].max() - vowel
    if level < -35:
        return None
    seg = x[onset : onset + int(0.006 * FS)]
    power = np.abs(np.fft.rfft(seg * np.hanning(len(seg)), 2048)) ** 2
    hz = np.fft.rfftfreq(2048, 1 / FS)
    whole = power[(hz >= EDGES[0]) & (hz < EDGES[-1])].sum()
    bands = [10 * np.log10(power[(hz >= a) & (hz < b)].sum() / whole + 1e-12) for a, b in zip(EDGES, EDGES[1:])]
    gap = e[onset + int(0.008 * FS) : voice]
    breath = 10 * np.log10(np.mean(10 ** (gap / 10))) - vowel if voice > onset + int(0.010 * FS) else np.nan
    return [vot, level, breath, *bands]


def bursts(table, out):
    out.mkdir(parents=True, exist_ok=True)
    for stop in "ptk":
        native, ours = [], []
        for row in table:
            # Before a vowel; k before a and o, where its place is one.
            word = row["word"].lower()
            vowels = "aoáó" if stop == "k" else "aeiouáéíóú"
            if word[:1] != {"p": "p", "t": "t", "k": "c"}[stop] or word[1:2] not in vowels:
                continue
            wav = out / f"{row['word']}.wav"
            if not wav.exists():
                speak(row["word"], 1.0, wav)
            for found, x in ((native, load(row["path"])), (ours, load(wav))):
                r = burst(x)
                if r is not None:
                    found.append(r)
        for name, rows in (("native", native), ("ours", ours)):
            if not rows:
                continue
            a = np.nanmedian(np.array(rows), axis=0)
            print(
                f"{stop} {name:7} n {len(rows):3}  VOT {a[0]:4.1f} ms  burst {a[1]:5.1f} dB  breath {a[2]:5.1f} dB"
                f"  bands 0.5-1.5/1.5-3/3-5/5-8 kHz " + "/".join(f"{b:5.1f}" for b in a[3:])
            )


def main():
    if len(sys.argv) != 4 or sys.argv[1] not in ("hiss", "bursts"):
        sys.exit(__doc__)
    with open(sys.argv[2], encoding="utf-8", newline="") as f:
        table = list(csv.DictReader(f, delimiter="\t"))
    (hiss if sys.argv[1] == "hiss" else bursts)(table, Path(sys.argv[3]))


if __name__ == "__main__":
    main()

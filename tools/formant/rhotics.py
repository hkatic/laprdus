#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
rhotics.py - The tongue-tip contacts of an r: how many, how deep, how long.

A contact of an r is a short dip of the level inside a voiced stretch: the
tongue tip closes, or nearly closes, for 8-25 ms and the voice goes on under
it. For each recording this prints the voiced stretches and every short dip
in them (4-35 ms wide at half its depth, at least --depth dB under the
higher level on both sides within 15 ms), with its time, depth, width, and
F1/F3 just before it; a nasal, a stop or an l is longer and is not listed.
With --span the dips of that stretch alone and the mean level, F1 and F3 of
what is not a dip, re the loudest frame of the recording (the vocoid of the
r against the vowels).

The values of the r of the formant voices (`PhClass::Tap` in
src/common/formant/builder.rs, `Ph::R` in phones.rs) were first set from
words measured this way (Croatian from Wikimedia Commons, Serbian,
Slovenian and Polish from Lingua Libre), and in December 2026 from the r's
of 150 FLEURS sentences of each of Croatian, Serbian and Slovenian, found
by the phoneme recognizer of phones.py (see "/r/" in docs/formant.md).

Usage:
    rhotics.py file.wav [file2.wav ...]          # every short dip
    rhotics.py --depth 4 file.wav                # shallower dips too
    rhotics.py --span 120 260 file.wav           # one stretch
    rhotics.py --ceiling 5000 ours.wav           # a man's voice (formants)
    rhotics.py --strip 100 300 file.wav          # the level every 4 ms, to find the r

Requires numpy and praat-parselmouth (pip install numpy praat-parselmouth).
"""

import argparse
import os

import numpy as np
import parselmouth

STEP = 0.002  # s between level frames
WINDOW = 0.006  # s, Hann window of a level frame


def levels(snd):
    """Level in dB every STEP s of the 100-4000 Hz band (a contact takes the
    low formants; the friction of a sibilant next to it does not count),
    pitch-synchronous where the voice goes on: the energy of the glottal
    period around each frame, so that the ripple of the periods themselves
    is no dip; elsewhere a 10 ms window."""
    band = parselmouth.praat.call(snd, "Filter (pass Hann band)", 100, 4000, 50)
    x = band.values[0]
    fs = band.sampling_frequency
    pitch = snd.to_pitch(time_step=STEP, pitch_floor=60, pitch_ceiling=500)
    pulses = parselmouth.praat.call([snd, pitch], "To PointProcess (cc)")
    marks = [parselmouth.praat.call(pulses, "Get time from index", k + 1)
             for k in range(parselmouth.praat.call(pulses, "Get number of points"))]
    count = int((len(x) / fs - WINDOW) / STEP)
    out = np.empty(count)
    k = 0
    for i in range(count):
        t = i * STEP + WINDOW / 2
        while k + 1 < len(marks) and marks[k + 1] <= t:
            k += 1
        if k + 1 < len(marks) and marks[k] <= t and marks[k + 1] - marks[k] < 0.020:
            a, b = int(marks[k] * fs), int(marks[k + 1] * fs)
        else:
            a, b = int((t - 0.005) * fs), int((t + 0.005) * fs)
        frame = x[max(a, 0):max(b, a + 1)]
        out[i] = 10 * np.log10(np.mean(frame * frame) + 1e-12)
    return out


def voiced_mask(snd, count):
    pitch = snd.to_pitch(time_step=STEP, pitch_floor=60, pitch_ceiling=500)
    mask = np.zeros(count, bool)
    for i in range(count):
        f0 = pitch.get_value_at_time(i * STEP + WINDOW / 2)
        mask[i] = f0 == f0
    # bridge unvoiced gaps of up to 30 ms: a full closure stops the tracker
    gap = int(0.030 / STEP)
    i = 0
    while i < count:
        if not mask[i]:
            j = i
            while j < count and not mask[j]:
                j += 1
            if 0 < i and j < count and j - i <= gap:
                mask[i:j] = True
            i = j
        else:
            i += 1
    return mask


def dips(db, mask, depth):
    """(frame, depth dB, width ms, last frame) of each short dip inside a
    voiced stretch."""
    side = int(0.015 / STEP)
    found = []
    for i in range(side, len(db) - side):
        if not mask[i] or db[i] > db[i - 1] or db[i] > db[i + 1]:
            continue
        left = db[i - side:i].max()
        right = db[i + 1:i + 1 + side].max()
        d = min(left, right) - db[i]
        if d < depth:
            continue
        half = db[i] + d / 2
        a = i
        while a > 0 and db[a - 1] < half:
            a -= 1
        b = i
        while b + 1 < len(db) and db[b + 1] < half:
            b += 1
        width = (b - a + 1) * STEP * 1000
        if found and a <= found[-1][3]:
            continue
        if 4 <= width <= 35:
            found.append((i, d, width, b))
    return found


def stretches(mask):
    out = []
    i = 0
    while i < len(mask):
        if mask[i]:
            j = i
            while j < len(mask) and mask[j]:
                j += 1
            out.append((i, j))
            i = j
        else:
            i += 1
    return out


def main():
    ap = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    ap.add_argument("--depth", type=float, default=5.0, help="least depth of a dip (dB)")
    ap.add_argument("--ceiling", type=float, default=5500.0, help="Praat's maximum formant (Hz)")
    ap.add_argument("--span", nargs=2, type=float, metavar=("FROM", "TO"), help="one stretch (ms)")
    ap.add_argument("--strip", nargs=2, type=float, metavar=("FROM", "TO"),
                    help="print the level (dB re the loudest frame), F1 and F3 every 4 ms of a stretch (ms)")
    ap.add_argument("files", nargs="+")
    a = ap.parse_args()
    for path in a.files:
        snd = parselmouth.Sound(path)
        if snd.n_channels > 1:
            snd = snd.convert_to_mono()
        db = levels(snd)
        top = db.max()
        db = db - top
        mask = voiced_mask(snd, len(db))
        formants = snd.to_formant_burg(time_step=STEP, max_number_of_formants=5, maximum_formant=a.ceiling,
                                       window_length=0.025, pre_emphasis_from=50)

        def f(k, frame):
            v = formants.get_value_at_time(k, frame * STEP + WINDOW / 2)
            return v if v == v else float("nan")

        found = dips(db, mask, a.depth)
        name = os.path.basename(path)
        if a.strip:
            lo, hi = int(a.strip[0] / 1000 / STEP), int(a.strip[1] / 1000 / STEP)
            print(name)
            for k in range(lo, min(hi, len(db)), 2):
                bar = "#" * max(0, int((db[k] + 40) / 1.5))
                print(f"  {k * STEP * 1000:6.0f} {db[k]:6.1f} {'v' if mask[k] else ' '} "
                      f"F1 {f(1, k):5.0f} F3 {f(3, k):5.0f} {bar}")
            continue
        if a.span:
            lo, hi = int(a.span[0] / 1000 / STEP), int(a.span[1] / 1000 / STEP)
            inside = [d for d in found if lo <= d[0] < hi]
            near = set()
            for i, _, w, _ in inside:
                r = int(w / 1000 / STEP)
                near.update(range(i - r, i + r + 1))
            rest = [k for k in range(lo, hi) if k not in near and mask[k]]
            level = np.mean(db[rest]) if rest else float("nan")
            f1 = np.nanmean([f(1, k) for k in rest]) if rest else float("nan")
            f3 = np.nanmean([f(3, k) for k in rest]) if rest else float("nan")
            print(f"{name}: {len(inside)} contacts, vocoid {level:.1f} dB, F1 {f1:.0f}, F3 {f3:.0f}; "
                  + ", ".join(f"{i * STEP * 1000:.0f} ms {d:.1f} dB {w:.0f} ms" for i, d, w, _ in inside))
            continue
        spans = " ".join(f"{s * STEP * 1000:.0f}-{e * STEP * 1000:.0f}" for s, e in stretches(mask))
        print(f"{name}: voiced {spans}")
        for i, d, w, _ in found:
            print(f"    {i * STEP * 1000:6.0f} ms  depth {d:5.1f} dB  width {w:4.0f} ms  level {db[i]:6.1f}"
                  f"  F1 {f(1, i - 5):5.0f}  F3 {f(3, i - 5):5.0f}")


if __name__ == "__main__":
    main()

#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
softness.py - How a vowel starts after a consonant, and where an i lies.

Measures the Polish soft consonants against eSpeak NG and real speech (see
"The soft consonants as eSpeak NG builds them" in 4b of docs/formant.md).

Default mode, for each recording: the first vowel after a consonant. Its
onset is the first frame of the first voiced stretch longer than 40 ms whose
level is within 6 dB of the stretch's loudest, or the time an --onsets file
gives (our voices: from LAPRDUS_TRACE_SEGMENTS, because their l and ń are as
loud as the vowel). Printed: F2 at the onset and 10, 20, 30, 45 and 60 ms
later; the vowel's own F2 and F3 (medians 50-90 ms after the onset); how far
the onset lies above them (dF2 at 0 and 10 ms, dF3); when F2 comes within
60 Hz of its own; and the consonant before it: its F2 and level against the
vowel's when it is voiced, its friction's centroid (2-10 kHz) when not.

--steady-i: the steadiest i of each word instead (the longest voiced run
with F1 under 400 Hz and F2 over 1900, within 10 dB of the loudest frame;
medians over its middle half), and the median over the files.

Usage:
    softness.py espeak/*.wav                         # eSpeak NG's words
    softness.py --onsets ours.tsv ours/*.wav         # ours, onsets from the trace
    softness.py --tsv out.tsv files...               # also the numbers as TSV
    softness.py --steady-i LL-Q809_*-Olaf-*.wav      # where a speaker's i lies

An --onsets file has one "path<TAB>ms" per line, from the segment trace:
    LAPRDUS_TRACE_SEGMENTS=1 laprdus -D data/voices -v zvonko -L pl -o /dev/null tir \\
        | awk '$3 ~ /^(A|E|IPL|O|U|Y|EH|OH)$/ {print $1; exit}'

Reference recordings:
    espeak-ng -v pl -w tir.wav tir
    Lingua Libre (Wikimedia Commons, "LL-Q809 (pol)-Olaf-tir.wav" etc., CC BY-SA)

The ceiling is 5000 Hz: men's voices. Requires numpy and praat-parselmouth
(pip install numpy praat-parselmouth).
"""

import argparse
import os
import warnings

import numpy as np
import parselmouth

STEP = 0.002
# a word that starts with silence has no level before its first consonant
warnings.filterwarnings("ignore", "All-NaN slice", RuntimeWarning)


def analyse(path):
    snd = parselmouth.Sound(path).convert_to_mono()
    pitch = snd.to_pitch(time_step=STEP, pitch_floor=60, pitch_ceiling=500)
    intensity = snd.to_intensity(minimum_pitch=75, time_step=STEP)
    formants = snd.to_formant_burg(time_step=STEP, max_number_of_formants=5, maximum_formant=5000,
                                   window_length=0.025)
    return snd, pitch, intensity, formants


def value(formants, k, t):
    v = formants.get_value_at_time(k, t)
    return float("nan") if v is None else v


def onset_row(path, onsets):
    snd, pitch, intensity, formants = analyse(path)
    times = np.arange(0.03, snd.duration - 0.03, STEP)
    voiced = np.nan_to_num(np.array([pitch.get_value_at_time(t) for t in times], dtype=float)) > 0
    db = np.nan_to_num(np.array([intensity.get_value(t) for t in times], dtype=float))
    # the first voiced stretch over 40 ms, gaps under 10 ms bridged
    start = end = None
    i, n = 0, len(times)
    while i < n:
        if voiced[i]:
            j, gap = i, 0
            while j + 1 < n and (voiced[j + 1] or gap < 5):
                gap = 0 if voiced[j + 1] else gap + 1
                j += 1
            if (j - i) * STEP > 0.04:
                start, end = i, j
                break
            i = j + 1
        else:
            i += 1
    if start is None:
        return None
    top = db[start : end + 1].max()
    t0 = times[start + int(np.argmax(db[start : end + 1] >= top - 6.0))]
    given = path in onsets
    if given:
        t0 = onsets[path] / 1000
    vowel_db = max(intensity.get_value(t0 + d / 1000) or 0 for d in range(10, 80, 4))
    cons_db = np.nanmedian([intensity.get_value(t0 - d / 1000) or np.nan for d in range(10, 36, 2)]) - vowel_db
    own2 = np.nanmedian([value(formants, 2, t0 + d / 1000) for d in range(50, 91, 4)])
    own3 = np.nanmedian([value(formants, 3, t0 + d / 1000) for d in range(50, 91, 4)])
    f2 = [value(formants, 2, t0 + d / 1000) for d in (0, 10, 20, 30, 45, 60)]
    f3 = value(formants, 3, t0)
    settle = next((d for d in range(0, 120, 2) if abs(value(formants, 2, t0 + d / 1000) - own2) < 60), None)
    if t0 - times[start] > 0.015 or given and voiced[max(0, int((t0 - 0.05) / STEP))]:
        cons = np.nanmedian([value(formants, 2, t0 - d / 1000) for d in range(10, 36, 2)])
        kind = "F2"
    else:
        part = snd.extract_part(max(0, t0 - 0.05), max(0.02, t0 - 0.008))
        spec = part.to_spectrum()
        hz = np.array([spec.get_frequency_from_bin_number(b + 1) for b in range(spec.get_number_of_bins())])
        power = np.abs(spec.values[0] + 1j * spec.values[1]) ** 2
        band = (hz > 2000) & (hz < 10000)
        cons = float((hz[band] * power[band]).sum() / max(power[band].sum(), 1e-12))
        kind = "fric"
    return t0, f2, own2, f3, own3, settle, kind, cons, cons_db


def steady_i(path):
    snd, pitch, intensity, formants = analyse(path)
    times = np.arange(0.03, snd.duration - 0.03, 0.005)
    db = np.array([intensity.get_value(t) for t in times], dtype=float)
    top = np.nanmax(db)
    best, run = [], []
    for t, d in zip(times, db):
        f0 = pitch.get_value_at_time(t)
        f = [value(formants, k, t) for k in (1, 2, 3)]
        good = f0 == f0 and f0 > 0 and d > top - 10 and all(x == x for x in f) and f[0] < 400 and f[1] > 1900
        if good:
            run.append(f)
            continue
        if len(run) > len(best):
            best = run
        run = []
    if len(run) > len(best):
        best = run
    if len(best) < 6:
        return None
    middle = np.array(best[len(best) // 4 : len(best) - len(best) // 4])
    return len(best) * 5, np.median(middle, axis=0)


def main():
    ap = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    ap.add_argument("--onsets", help="a TSV of path and onset in ms")
    ap.add_argument("--tsv", help="write the numbers here too")
    ap.add_argument("--steady-i", action="store_true", help="where the i of each word lies")
    ap.add_argument("files", nargs="+")
    a = ap.parse_args()
    if a.steady_i:
        rows = []
        for path in a.files:
            found = steady_i(path)
            name = os.path.basename(path)
            if found is None:
                print(f"{name:40s} no steady i")
                continue
            ms, (f1, f2, f3) = found
            rows.append((f1, f2, f3))
            print(f"{name:40s} {ms:4d} ms  F1 {f1:4.0f}  F2 {f2:5.0f}  F3 {f3:5.0f}")
        if rows:
            m = np.array(rows)
            q1, q3 = np.percentile(m[:, 1], [25, 75])
            print(f"median of {len(rows)} words: F1 {np.median(m[:, 0]):.0f}  F2 {np.median(m[:, 1]):.0f}"
                  f" (quartiles {q1:.0f}-{q3:.0f})  F3 {np.median(m[:, 2]):.0f}")
        return
    onsets = {}
    if a.onsets:
        for line in open(a.onsets, encoding="utf-8"):
            path, ms = line.rstrip("\n").split("\t")
            if ms:
                onsets[path] = float(ms)
    out = open(a.tsv, "w", encoding="utf-8") if a.tsv else None
    for path in a.files:
        name = "/".join(path.split("/")[-2:])
        row = onset_row(path, onsets)
        if row is None:
            print(f"{name}: no voiced stretch")
            continue
        t0, f2, own2, f3, own3, settle, kind, cons, cons_db = row
        settled = f"{settle:4d}" if settle is not None else ">120"
        print(f"{name:28s} on {t0 * 1000:4.0f} ms  F2 " + " ".join(f"{x:5.0f}" for x in f2)
              + f" | own {own2:5.0f} dF2 {f2[0] - own2:+5.0f} {f2[1] - own2:+5.0f}"
              + f" | F3 {f3:5.0f} own {own3:5.0f} dF3 {f3 - own3:+5.0f}"
              + f" | settle {settled} ms | C {kind} {cons:5.0f} {cons_db:+4.0f} dB")
        if out:
            out.write("\t".join([name] + [f"{x:.0f}" for x in (t0 * 1000, *f2, own2, f3, own3)]
                                + [str(settle if settle is not None else 999), f"{cons:.0f}"]) + "\n")
    if out:
        out.close()


if __name__ == "__main__":
    main()

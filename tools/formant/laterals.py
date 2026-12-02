#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
laterals.py - Formant tracks for measuring an l and the soft consonants.

Prints, for each recording, one line with F1/F2/F3 (in tens of Hz) every
10 ms of what is not silence, from Praat's Burg tracker, so that the l and
the onsets of the vowels around it can be read off; "~" marks a frame
without voicing. With --span, the mean F1-F3 over a stretch instead. The
values of the clear l of Slovenian (`Ph::ClearL` in
src/common/formant/phones.rs) were read this way from Apple's Slovenian
voice, the Slovenian words of Lingua Libre and the formant voices (see "The
[l] itself is a clear l" in 4a of docs/formant.md).

Usage:
    laterals.py file.wav [file2.wav ...]             # 5500 Hz ceiling: a woman's voice
    laterals.py --ceiling 5000 ours.wav              # a man's voice
    laterals.py --step 5 file.wav                    # every 5 ms
    laterals.py --span 140 190 file.wav              # mean F1-F3 from 140 to 190 ms

Reference recordings:
    say -v "Tina (Slovenian (Slovenia))" -o ala.wav --data-format=LEI16@22050 ala
    laprdus -D data/voices -v zvonko -L sl -o ala.wav ala

Requires numpy and praat-parselmouth (pip install numpy praat-parselmouth).
"""

import argparse
import os

import numpy as np
import parselmouth


def track(path, ceiling, step):
    """(time s, level dB re the loudest frame, F0 or nan, [F1, F2, F3]) every `step` s."""
    snd = parselmouth.Sound(path)
    formants = snd.to_formant_burg(time_step=step, max_number_of_formants=5, maximum_formant=ceiling,
                                   window_length=0.025, pre_emphasis_from=50)
    pitch = snd.to_pitch(time_step=step, pitch_floor=60, pitch_ceiling=500)
    intensity = snd.to_intensity(minimum_pitch=75, time_step=step)
    top = intensity.values.max()
    rows = []
    t = step
    while t < snd.duration - step:
        db = intensity.get_value(t)
        f0 = pitch.get_value_at_time(t)
        fs = [formants.get_value_at_time(k, t) for k in (1, 2, 3)]
        rows.append((t, db - top if db == db else float("nan"), f0, fs))
        t += step
    return rows


def main():
    ap = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    ap.add_argument("--ceiling", type=float, default=5500.0, help="Praat's maximum formant (Hz)")
    ap.add_argument("--step", type=float, default=10.0, help="ms between frames")
    ap.add_argument("--span", nargs=2, type=float, metavar=("FROM", "TO"), help="mean F1-F3 over a span (ms)")
    ap.add_argument("files", nargs="+")
    a = ap.parse_args()
    for path in a.files:
        rows = track(path, a.ceiling, a.step / 1000.0)
        name = os.path.basename(path)
        if a.span:
            sel = [r[3] for r in rows if a.span[0] <= r[0] * 1000.0 <= a.span[1]]
            f = np.nanmean(np.array(sel, dtype=float), axis=0)
            print(f"{name}\t{a.span[0]:.0f}-{a.span[1]:.0f} ms\tF1 {f[0]:.0f}\tF2 {f[1]:.0f}\tF3 {f[2]:.0f}")
            continue
        out = []
        for t, db, f0, fs in rows:
            if db != db or db < -30:
                continue
            voiced = "" if f0 == f0 else "~"
            out.append(f"{t * 1000:.0f}{voiced}:" + "/".join(f"{x / 10:.0f}" if x == x else "-" for x in fs))
        print(name, " ".join(out))


if __name__ == "__main__":
    main()

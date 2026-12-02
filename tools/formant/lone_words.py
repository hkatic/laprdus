#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
lone_words.py - The melody of a word said alone, and the length of a final nasal.

Measures Polish words said alone against RHVoice's Polish voices and real
speech (see "The melody of a word said alone" in 4b of docs/formant.md).

--melody: for each two-syllable word with a voiceless consonant between its
vowels (lato, sito, napa ...), the two voiced stretches: their lengths, and
the pitch at the start, middle and end of each in semitones above the word's
last voiced frames; then the means of each speaker. Files are named
<speaker>-<word>.wav; other words are skipped.

--final-nasal: for each word ending in a nasal (ten, dom, klient), the nasal
murmur from the last two frames with a vowel's F1 (380-900 Hz) to the end of
voicing, in ms; then the mean and median of each speaker.

Usage:
    lone_words.py --melody dir/*.wav
    lone_words.py --final-nasal dir/*.wav

Reference recordings:
    RHVoice's Polish voices (Natan, Michał, Cezary are men), from Debian's
    non-free rhvoice-polish package in a container (colima shares only the
    home folder):
        docker build -t rhvoice-pl - <<'EOF'
        FROM debian:trixie
        RUN sed -i "s/Components: main/Components: main non-free/" \\
              /etc/apt/sources.list.d/debian.sources && apt-get update -qq && \\
            DEBIAN_FRONTEND=noninteractive apt-get install -y -qq rhvoice rhvoice-polish
        EOF
        docker run --rm -v ~/out:/out rhvoice-pl bash -c \\
            'echo lato | RHVoice-test -p natan -o /out/natan-lato.wav'
    Lingua Libre (Wikimedia Commons, "LL-Q809 (pol)-Olaf-lato.wav" etc., CC BY-SA)
    Ours: laprdus -D data/voices -v zvonko -L pl -o ours-lato.wav lato

The ceiling is 5000 Hz: men's voices. Requires numpy and praat-parselmouth
(pip install numpy praat-parselmouth).
"""

import argparse
import os

import numpy as np
import parselmouth

STEP = 0.005
MELODY_WORDS = set("lato napa sito siata tipi szosa leki lekarz lico cichcem dzieci sieci ciosy sady samo sabat "
                   "media".split())


def speaker_and_word(path):
    name = os.path.basename(path)[:-4]
    return name.split("-", 1) if "-" in name else ("?", name)


def voiced(snd, below_top_db):
    pitch = snd.to_pitch(time_step=STEP, pitch_floor=60, pitch_ceiling=300)
    intensity = snd.to_intensity(minimum_pitch=100, time_step=STEP)
    times = pitch.xs()
    f0 = pitch.selected_array["frequency"]
    db = np.nan_to_num(np.array([intensity.get_value(t) or 0 for t in times], dtype=float))
    return times, f0, (f0 > 0) & (db > db.max() - below_top_db)


def stretches(mask):
    """Runs of voiced frames over 30 ms, gaps of up to 15 ms bridged."""
    out, i = [], 0
    while i < len(mask):
        if mask[i]:
            j = i
            while j + 1 < len(mask) and (mask[j + 1] or (j + 4 < len(mask) and mask[j + 2:j + 4].any())):
                j += 1
            if j - i >= 6:
                out.append((i, j))
            i = j + 1
        else:
            i += 1
    return out


def melody(paths):
    rows = {}
    for path in paths:
        spk, word = speaker_and_word(path)
        if word not in MELODY_WORDS:
            continue
        _, f0, mask = voiced(parselmouth.Sound(path).convert_to_mono(), 20)
        runs = stretches(mask)
        if len(runs) != 2:
            print(f"{spk:8s} {word:9s} {len(runs)} voiced stretches, skipped")
            continue
        end = f0[runs[1][1] - 3:runs[1][1] + 1]
        ref = np.median(end[end > 0])
        values = []
        for a, b in runs:
            for k in (a + 1, (a + b) // 2, b - 1):
                values.append(12 * np.log2(f0[k] / ref) if f0[k] > 0 else np.nan)
        lengths = [1000 * STEP * (b - a) for a, b in runs]
        rows.setdefault(spk, []).append(lengths + values)
        print(f"{spk:8s} {word:9s} V1 {lengths[0]:4.0f} ms V2 {lengths[1]:4.0f} ms  semitones "
              + " ".join(f"{x:+5.1f}" for x in values))
    print()
    for spk, r in rows.items():
        m = np.nanmean(np.array(r), axis=0)
        print(f"{spk:8s} mean of {len(r):2d}: V1 {m[0]:4.0f} ms V2 {m[1]:4.0f} ms; stressed vowel "
              + " ".join(f"{x:+5.1f}" for x in m[2:5]) + " | next " + " ".join(f"{x:+5.1f}" for x in m[5:]))


def final_nasal(paths):
    rows = {}
    for path in paths:
        spk, word = speaker_and_word(path)
        snd = parselmouth.Sound(path).convert_to_mono()
        times, _, mask = voiced(snd, 25)
        formants = snd.to_formant_burg(time_step=STEP, max_number_of_formants=5, maximum_formant=5000,
                                       window_length=0.025)
        last = np.where(mask)[0][-1]

        def vowel_like(i):
            return 380 <= (formants.get_value_at_time(1, times[i]) or 0) <= 900

        k = last
        while k > 1 and not (vowel_like(k) and vowel_like(k - 1)):
            k -= 1
        ms = 1000 * STEP * (last - k)
        rows.setdefault(spk, []).append(ms)
        print(f"{spk:8s} {word:9s} nasal {ms:4.0f} ms")
    print()
    for spk, r in rows.items():
        print(f"{spk:8s} nasal: mean {np.mean(r):4.0f} ms, median {np.median(r):4.0f} ({len(r)} words)")


def main():
    ap = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    mode = ap.add_mutually_exclusive_group(required=True)
    mode.add_argument("--melody", action="store_true", help="the pitch of two-syllable words")
    mode.add_argument("--final-nasal", action="store_true", help="the length of a word's final nasal")
    ap.add_argument("files", nargs="+")
    a = ap.parse_args()
    if a.melody:
        melody(a.files)
    else:
        final_nasal(a.files)


if __name__ == "__main__":
    main()

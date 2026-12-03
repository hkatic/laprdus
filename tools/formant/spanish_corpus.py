#!/usr/bin/env python3
"""Measures the sounds of Colombian men (OpenSLR 72) for the Spanish phones.

    python spanish_corpus.py align CORPUS OUT    # the sounds of the recordings
    python spanish_corpus.py vowels CORPUS OUT       # F1, F2, F3
    python spanish_corpus.py consonants CORPUS OUT   # level and spectrum

CORPUS holds es_co_male.zip and line_index_male.tsv of https://www.openslr.org/72
(Guevara-Rukoz et al. 2020, CC BY-SA 4.0); the zip is read in place. OUT is a
folder for the alignment and the working files, outside the repository: nothing
of the recordings belongs in it. Needs `cargo xtask data`, `cargo build
--release -p laprdus-cli` and numpy, scipy, numba and praat-parselmouth.

The corpus has no phone boundaries. A recording is aligned with Laprdus's own
rendering of its sentence at the speaker's rate (MFCC, dynamic time warping), so
the boundaries lean towards our durations: the figures are for levels, spectra
and formants in the middle of a sound, not for durations. "Measurements" in
docs/spanish.md has the results and their limits.
"""

import csv
import io
import json
import os
import random
import re
import subprocess
import sys
import zipfile
from pathlib import Path

import numpy as np
import parselmouth
from numba import njit
from scipy.fftpack import dct
from scipy.io import wavfile
from scipy.signal import butter, resample_poly, sosfiltfilt

ROOT = Path(__file__).resolve().parents[2]
CLI = ROOT / "target" / "release" / "laprdus"
VOWELS = ["ESI", "ESE", "ESA", "ESO", "ESU"]
SENTENCES = 25  # of each speaker
CEILINGS = (4500, 5000, 5500)  # Hz, of Praat's Burg LPC with five formants
# A speaker whose i and u lie closer than this in F2 is left out: their
# alignment failed. The rule was made after seeing the figures of each speaker.
LEAST_F2_SPAN = 700


def recordings(corpus):
    """The corpus's wav files by name, as a function name -> (rate, samples)."""
    archive = zipfile.ZipFile(corpus / "es_co_male.zip")
    members = {os.path.basename(n)[:-4]: n for n in archive.namelist() if n.endswith(".wav")}

    def read(name):
        rate, samples = wavfile.read(io.BytesIO(archive.read(members[name])))
        return rate, samples / 32768.0

    return members, read


def render(text, rate, wav):
    """Laprdus's rendering of a sentence: samples, the segments, the clauses."""
    command = [CLI, "-D", ROOT / "data" / "voices", "-v", "zvonko", "-L", "es", "-r", f"{rate:.3f}", "-o", wav, text]
    environment = {**os.environ, "LAPRDUS_TRACE_SEGMENTS": "1"}
    done = subprocess.run(
        command, env=environment, capture_output=True, text=True, stdin=subprocess.DEVNULL, check=True
    )
    found = re.finditer(r"^\s+(\d+)\s+(\d+)\s+(ES\w+)\s+(\w+)", done.stderr, re.M)
    segments = [(m[3], float(m[1]), float(m[2])) for m in found]
    fs, samples = wavfile.read(wav)
    return fs, samples / 32768.0, segments, done.stderr.count("segments (ms")


def features(x, fs=16000, size=400, hop=80):
    """13 MFCCs and their slopes every 5 ms, normalized over the sentence."""
    x = np.append(x[0], x[1:] - 0.97 * x[:-1])
    frames = np.lib.stride_tricks.sliding_window_view(x, size)[::hop] * np.hamming(size)
    power = np.abs(np.fft.rfft(frames, 512)) ** 2
    edges = 700 * (10 ** (np.linspace(0, 2595 * np.log10(1 + 7600 / 700), 28) / 2595) - 1) / fs * 512
    bins = np.arange(257)
    rise = [(bins - edges[i]) / (edges[i + 1] - edges[i]) for i in range(26)]
    fall = [(edges[i + 2] - bins) / (edges[i + 2] - edges[i + 1]) for i in range(26)]
    bank = np.clip(np.minimum(rise, fall), 0, None)
    c = dct(np.log(power @ bank.T + 1e-8), norm="ortho", axis=1)[:, :13]
    c = (c - c.mean(0)) / (c.std(0) + 1e-6)
    d = np.gradient(c, axis=0)
    return np.hstack([c, 1.5 * d / (d.std(0) + 1e-6)])


@njit
def warp(distance):
    """The cheapest path through a distance matrix, as pairs of frames."""
    n, m = distance.shape
    cost = np.full((n + 1, m + 1), np.inf)
    cost[0, 0] = 0
    step = np.zeros((n + 1, m + 1), np.int8)
    for i in range(1, n + 1):
        for j in range(1, m + 1):
            ways = np.array([cost[i - 1, j - 1], cost[i - 1, j] + 0.3, cost[i, j - 1] + 0.3])
            best = np.argmin(ways)
            cost[i, j] = distance[i - 1, j - 1] + ways[best]
            step[i, j] = best
    i, j = n, m
    path = []
    while i and j:
        path.append((i - 1, j - 1))
        back = step[i, j]
        if back != 2:
            i -= 1
        if back != 1:
            j -= 1
    return path


def speech_span(x, hop=160):
    """Where the speech begins and ends in 16 kHz samples, in seconds."""
    level = np.array([np.sqrt((x[i : i + hop] ** 2).mean()) for i in range(0, len(x) - hop, hop)])
    loud = np.where(level > 0.04 * level.max())[0]
    return loud[0] * hop / 16000, (loud[-1] + 1) * hop / 16000


def align(corpus, out):
    """Writes OUT/aligned.json: the sounds of SENTENCES sentences a speaker."""
    by_speaker = {}
    with open(corpus / "line_index_male.tsv", encoding="utf-8") as index:
        for name, text in csv.reader(index, delimiter="\t"):
            text = text.strip()
            plain = not re.search(r"[0-9,;:!?¿¡.\-\"()]", text.rstrip("."))
            if plain and 4 <= len(text.split()) <= 12:
                by_speaker.setdefault(name[:9], []).append((name, text))
    members, read = recordings(corpus)
    random.seed(1)
    aligned = []
    for speaker, items in sorted(by_speaker.items()):
        random.shuffle(items)
        for name, text in items[:SENTENCES]:
            if name not in members:
                continue
            fs, x = read(name)
            x = resample_poly(x, 16000, fs) if fs != 16000 else x
            begin, end = speech_span(x)
            # Our rendering at the speaker's own rate.
            segments = render(text, 1.0, out / "rendered.wav")[2]
            rate = min(2.5, max(0.5, (segments[-1][1] + segments[-1][2]) / 1000 / (end - begin)))
            fs, y, segments, clauses = render(text, rate, out / "rendered.wav")
            if clauses != 1:
                continue
            y = resample_poly(y, 320, 441)
            first, last = segments[0][1], segments[-1][1] + segments[-1][2]
            ours = features(y[int(first * 16) : int(last * 16)])
            theirs = features(x[int(begin * 16000) : int(end * 16000)])
            path = warp(((ours[:, None, :] - theirs[None]) ** 2).sum(-1) ** 0.5)
            frames = {}
            for i, j in path:
                frames.setdefault(i, []).append(j)
            at = sorted(frames)
            there = [np.mean(frames[i]) for i in at]

            def recorded(ms, first=first, at=at, there=there, begin=begin):
                return begin + (np.interp((ms - first) / 5, at, there) * 80 + 200) / 16000

            sounds = [[ph, round(recorded(t), 4), round(recorded(t + d), 4), t, d] for ph, t, d in segments]
            aligned.append({"name": name, "speaker": speaker, "text": text, "rate": rate, "sounds": sounds})
        print(speaker, len(aligned), flush=True)
    (out / "aligned.json").write_text(json.dumps(aligned), encoding="utf-8")
    print("median rate", round(float(np.median([item["rate"] for item in aligned])), 3))


def speaker_vowels(corpus, out):
    """Median F1, F2, F3 of every vowel by ceiling and speaker."""
    read = recordings(corpus)[1]
    found = {ceiling: {} for ceiling in CEILINGS}
    for item in json.loads((out / "aligned.json").read_text(encoding="utf-8")):
        fs, x = read(item["name"])
        sound = parselmouth.Sound(x, fs)
        voicing = sound.to_harmonicity_cc(0.01, 75, 0.1, 1.0)
        tracks = {ceiling: sound.to_formant_burg(0.005, 5, ceiling, 0.025) for ceiling in CEILINGS}
        for ph, t0, t1, *_ in item["sounds"]:
            middle = (t0 + t1) / 2
            if ph not in VOWELS or not 0.04 <= t1 - t0 <= 0.18 or not (voicing.get_value(middle) or 0) > 5:
                continue
            for ceiling, track in tracks.items():
                times = [middle + offset for offset in (-0.01, -0.005, 0, 0.005, 0.01)]
                formants = [np.median([track.get_value_at_time(n, t) for t in times]) for n in (1, 2, 3)]
                if not np.isnan(formants).any():
                    found[ceiling].setdefault(item["speaker"], {}).setdefault(ph, []).append(formants)
    return {
        ceiling: {
            speaker: {ph: np.median(values, 0) for ph, values in vowels.items()}
            for speaker, vowels in speakers.items()
            if all(ph in vowels for ph in VOWELS)
        }
        for ceiling, speakers in found.items()
    }


def kept(speakers):
    """The speakers whose alignment held."""
    return sorted(s for s, v in speakers.items() if v["ESI"][1] - v["ESU"][1] >= LEAST_F2_SPAN)


def vowels(corpus, out):
    """Prints the vowels of the speakers kept, for every ceiling."""
    for ceiling, speakers in speaker_vowels(corpus, out).items():
        names = kept(speakers)
        print(f"ceiling {ceiling} Hz: {len(names)} of {len(speakers)} speakers kept")
        for ph in VOWELS:
            values = np.array([speakers[name][ph] for name in names])
            middle = np.median(values, 0).astype(int)
            low, high = np.percentile(values[:, 2], [25, 75]).astype(int)
            print(f"  {ph[2:].lower()}  F1 {middle[0]}  F2 {middle[1]}  F3 {middle[2]} (quartiles {low}-{high})")


def envelope(x, fs, ms=12):
    """The level of a signal, smoothed over a Hann window."""
    window = np.hanning(int(fs * ms / 1000))
    return np.sqrt(np.convolve(x**2, window / window.sum(), "same") + 1e-12)


def between_vowels(x, fs, sounds):
    """(phone, dip, level above 2.5 kHz, centre) of the consonants between vowels.

    The dip and the level are in dB re the sentence's median vowel, the centre
    is of the spectrum from 1 to 10.5 kHz.
    """
    level = envelope(x, fs)
    high = envelope(sosfiltfilt(butter(4, 2500, "hp", fs=fs, output="sos"), x), fs)
    middles = [min(len(level) - 1, int((t0 + t1) / 2 * fs)) for ph, t0, t1 in sounds if ph in VOWELS]
    vowel = np.median([level[i] for i in middles])
    margin = int(0.015 * fs)
    for before, (ph, t0, t1), after in zip(sounds, sounds[1:], sounds[2:]):
        begin, end = int(t0 * fs), int(t1 * fs)
        if ph in VOWELS or before[0] not in VOWELS or after[0] not in VOWELS or end - begin < margin:
            continue
        centre = (begin + end) // 2
        power = np.abs(np.fft.rfft(x[centre - margin : centre + margin] * np.hanning(2 * margin), 8192)) ** 2
        hz = np.fft.rfftfreq(8192, 1 / fs)
        band = (hz > 1000) & (hz < 10500)
        yield (
            ph,
            20 * np.log10(level[max(0, begin - margin) : end + margin].min() / vowel),
            20 * np.log10(high[begin:end].max() / vowel),
            (hz[band] * power[band]).sum() / power[band].sum() if power[band].any() else np.nan,
        )


def whole_sounds(sounds, place):
    """The segments of one phone (closure, release) joined into one sound."""
    joined, last = [], None
    for sound in sounds:
        t0, t1 = place(sound)
        if joined and joined[-1][0] == sound[0] and abs(last - sound[3]) < 2:
            joined[-1][2] = t1
        else:
            joined.append([sound[0], t0, t1])
        last = sound[3] + sound[4]
    return joined


def consonants(corpus, out):
    """Prints the consonants of the recordings beside ours."""
    names = set(kept(speaker_vowels(corpus, out)[5000]))
    read = recordings(corpus)[1]
    theirs, ours = {}, {}
    for item in json.loads((out / "aligned.json").read_text(encoding="utf-8")):
        if item["speaker"] not in names:
            continue
        fs, x = read(item["name"])
        for ph, *figures in between_vowels(x, fs, whole_sounds(item["sounds"], lambda s: (s[1], s[2]))):
            theirs.setdefault(ph, {}).setdefault(item["speaker"], []).append(figures)
        fs, y, segments, _ = render(item["text"], item["rate"], out / "rendered.wav")
        sounds = [[ph, 0, 0, t, d] for ph, t, d in segments]
        for ph, *figures in between_vowels(y, fs, whole_sounds(sounds, lambda s: (s[3] / 1000, (s[3] + s[4]) / 1000))):
            ours.setdefault(ph, []).append(figures)
    print("between vowels; median of the speakers | ours")
    print(f"{'phone':10}{'n':>5}  {'dip, dB re vowel':>18}  {'above 2.5 kHz, dB':>18}  {'centre, Hz':>14}")
    for ph, speakers in sorted(theirs.items()):
        count = sum(map(len, speakers.values()))
        if count < 12 or ph not in ours:
            continue
        m = np.median([np.median(values, 0) for values in speakers.values()], 0)
        o = np.median(ours[ph], 0)
        print(f"{ph:10}{count:5}  {m[0]:8.1f} |{o[0]:8.1f}  {m[1]:8.1f} |{o[1]:8.1f}  {m[2]:6.0f} |{o[2]:6.0f}")


if __name__ == "__main__":
    steps = {"align": align, "vowels": vowels, "consonants": consonants}
    if len(sys.argv) != 4 or sys.argv[1] not in steps:
        sys.exit(__doc__)
    folder = Path(sys.argv[3])
    folder.mkdir(parents=True, exist_ok=True)
    steps[sys.argv[1]](Path(sys.argv[2]), folder)

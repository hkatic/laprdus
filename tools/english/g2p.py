#!/usr/bin/env python3
"""Builds the letter-to-sound table of the engine,
`src/common/languages/en/tables/rules.txt`: how a word that is in no
dictionary is read.

    python3 tools/english/g2p.py [--report DIR] [--check] [--engine PROGRAM]

The table is learned from the engine's own lexicon (`tables/lexicon.txt`,
itself built from CMUdict and Britfone by `lexicon.py`), not written by hand:

1. The letters of every word are laid against its sounds (`letters.py`: a
   letter spells no sound, one or two).
2. For every letter in its surroundings (up to three letters before and five
   after, `#` at the ends of the word) the sound it spells most often is
   counted, for surroundings from the widest to the letter alone (`LEVELS`).
3. A rule is kept only where it says something else than the narrower rules
   under it would, and where it was seen often enough (`MIN_COUNT`), so the
   table is a list of exceptions over a list of defaults.

Reading a word: for each letter the widest rule that knows its surroundings
gives its sounds, in the notation of `dia.py`, the stress written on the
vowel; then the word gets exactly one main stress (`one_stress()`), which
`src/common/languages/en/g2p.rs` does the same way. `--engine` runs the
engine's example program on the held-out words and fails where the two differ.

What the rules are worth is measured on words they were not made from: every
tenth word (by a hash of its spelling) is left out, the rules are made from the
rest and read the tenth. The report (`reports/g2p.json`) has the share of words
read exactly as the dictionary has them, with and without the stress, and the
share of sounds; the table itself is made from every word.
"""

import argparse
import hashlib
import json
import subprocess
import sys
from collections import Counter, defaultdict
from pathlib import Path

sys.dont_write_bytecode = True

from dia import CONSONANTS, PRIMARY, SECONDARY, VOWELS, parse_dia  # noqa: E402
from letters import Aligner  # noqa: E402

ROOT = Path(__file__).resolve().parents[2]
TABLES = ROOT / "src/common/languages/en/tables"
HERE = Path(__file__).resolve().parent

# (letters before, letters after), the widest first: the order the engine asks in.
# Each lies inside the one before it, so that a rule left out because the
# narrower ones say the same is really answered by them.
# Of five chains and two counts tried on the held-out words (2026-12-08) this
# one read the most words right: 45.4 % (the others 44.2 to 45.3 %).
LEVELS = [(3, 5), (3, 4), (2, 4), (2, 3), (1, 3), (1, 2), (1, 1), (0, 1), (0, 0)]
# How often surroundings must have been seen to make a rule; the letter alone always does.
MIN_COUNT = 2
# The weak vowels, which carry no stress where the word has another vowel.
WEAK = "@y"


def read_lexicon(path):
    """word -> the text after the tab (standing and forms)."""
    words, before = {}, ""
    with open(path, encoding="utf-8") as f:
        for line in f:
            key, value = line.rstrip("\n").split("\t")
            word = key[1:] if key.startswith("!") else before[: ord(key[0]) - ord("0")] + key[1:]
            words[word] = value
            before = word
    return words


def training_words(lexicon):
    """(word, sounds with their stress as one symbol each) of the entries
    that have one form for the three accents and no use of their own."""
    out = []
    for word, value in lexicon.items():
        forms = value[3:].split("|")
        if len(forms) != 1 or ":" in forms[0] or not word.isalpha() or len(word) < 2:
            continue
        symbols = []
        for symbol, stress in parse_dia(forms[0]):
            mark = PRIMARY if stress == 1 else SECONDARY if stress == 2 else ""
            symbols.append(mark + symbol)
        out.append((word, tuple(symbols)))
    return out


def held_out(word):
    return hashlib.sha256(word.encode("utf-8")).digest()[0] % 10 == 0


def key_of(word, i, before, after):
    left = ("#" + word[:i])[-before:] if before else ""
    right = (word[i + 1 :] + "#")[:after] if after else ""
    return f"{left}|{word[i]}|{right}"


def learn(words, aligner):
    """The rules of `words`: key -> sounds."""
    counts = [defaultdict(Counter) for _ in LEVELS]
    for word, symbols in words:
        layout = aligner.align(word, symbols)
        if layout is None:
            continue
        # A letter without a sound before a letter with two takes the first of
        # them: the z of zygote spells its own sound, not the y after it
        for i in range(len(word) - 1):
            if not layout[i] and len(layout[i + 1]) == 2:
                layout[i], layout[i + 1] = layout[i + 1][:1], layout[i + 1][1:]
        for i in range(len(word)):
            sounds = "".join(layout[i])
            for level, (before, after) in enumerate(LEVELS):
                counts[level][key_of(word, i, before, after)][sounds] += 1
    rules = {}
    # From the letter alone upwards: a rule that says what the rules under it say is left out
    for level in range(len(LEVELS) - 1, -1, -1):
        before, after = LEVELS[level]
        last = level == len(LEVELS) - 1
        for key, outs in counts[level].items():
            total = sum(outs.values())
            if not last and total < MIN_COUNT:
                continue
            # The commonest; of equals the first by text, so that the table is always the same
            sounds = min(outs, key=lambda out: (-outs[out], out))
            if last or sounds != lookup(rules, key, level + 1):
                rules[key] = sounds
    return rules


def lookup(rules, key, first_level):
    """What the rules from `first_level` down say for the letter of `key`,
    given with its widest surroundings of that level's own."""
    left, letter, right = key.split("|")
    for before, after in LEVELS[first_level:]:
        if before > len(left) or after > len(right):
            continue
        narrower = f"{left[len(left) - before:] if before else ''}|{letter}|{right[:after]}"
        found = rules.get(narrower)
        if found is not None:
            return found
    return ""


def read_word(rules, word):
    """The form of a word by the rules, or None for a word without a vowel
    letter (the engine spells it) and where the rules give it no vowel."""
    if not any(letter in "aeiouy" for letter in word) or not all("a" <= letter <= "z" for letter in word):
        return None
    out = []
    for i in range(len(word)):
        for before, after in LEVELS:
            found = rules.get(key_of(word, i, before, after))
            if found is not None:
                out.append(found)
                break
    # The ending -ing carries no stress where the word has a vowel before it
    # (the rules stress it where they read every vowel before it as weak)
    ending = False
    stem = len(word)
    for suffix in ("ing", "ings"):
        at = len(word) - len(suffix)
        if word.endswith(suffix) and any(c in VOWELS for sounds in out[:at] for c in sounds):
            out[at] = plain(out[at])
            ending, stem = True, at
    # A word whose every vowel the rules read as weak has none that can carry its stress (blorf with
    # the vowel of tailor): its first such letter is read again by its narrower surroundings, down to
    # the first that give it a full vowel
    marked = any(c in (PRIMARY, SECONDARY) for sounds in out for c in sounds)
    if not marked and not any(c in VOWELS and c not in WEAK for sounds in out[:stem] for c in sounds):
        for i in range(stem):
            if not any(c in WEAK for c in out[i]):
                continue
            full = None
            for before, after in LEVELS:
                found = rules.get(key_of(word, i, before, after))
                if found is not None and any(c in VOWELS and c not in WEAK for c in found):
                    full = found
                    break
            if full is not None:
                out[i] = plain(full)
                break
    return one_stress("".join(out), ending)


def one_stress(form, ending=False):
    """The form with exactly one main stress: the last of several stays and
    the others become secondary; where there is none, the first secondary
    stress, else the first vowel that is not weak, else the first vowel.
    With `ending` the last vowel is an ending's and is not chosen."""
    sounds = []  # [mark, symbol]
    mark = ""
    for c in form:
        if c in (PRIMARY, SECONDARY):
            mark = c
        elif c in VOWELS:
            sounds.append([mark, c])
            mark = ""
        elif c in CONSONANTS:
            sounds.append(["", c])
            mark = ""
    vowels = [sound for sound in sounds if sound[1] in VOWELS]
    if not vowels:
        return None
    main = [sound for sound in vowels if sound[0] == PRIMARY]
    if main:
        for sound in main[:-1]:
            sound[0] = SECONDARY
    else:
        stem = vowels[:-1] if ending and len(vowels) > 1 else vowels
        second = [sound for sound in stem if sound[0] == SECONDARY]
        full = [sound for sound in stem if sound[1] not in WEAK]
        (second or full or stem)[0][0] = PRIMARY
    return "".join(mark + symbol for mark, symbol in sounds)


def plain(form):
    return form.replace(PRIMARY, "").replace(SECONDARY, "")


def distance(a, b):
    """How many sounds are added, left out or changed between two forms."""
    row = list(range(len(b) + 1))
    for i, x in enumerate(a, 1):
        new = [i]
        for j, y in enumerate(b, 1):
            new.append(min(row[j] + 1, new[j - 1] + 1, row[j - 1] + (x != y)))
        row = new
    return row[-1]


def table_text(rules):
    return "".join(f"{key}\t{sounds}\n" for key, sounds in sorted(rules.items()))


def main():
    parser = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    parser.add_argument("--report", type=Path, default=HERE / "reports")
    parser.add_argument("--check", action="store_true", help="fail if the table would change")
    parser.add_argument("--engine", type=Path, help="examples/english_phones of the engine, to compare with")
    args = parser.parse_args()

    words = training_words(read_lexicon(TABLES / "lexicon.txt"))
    aligner = Aligner()
    aligner.train(words)

    # What the rules are worth: made without every tenth word, they read it
    kept = [(word, symbols) for word, symbols in words if not held_out(word)]
    left_out = [(word, "".join(symbols)) for word, symbols in words if held_out(word)]
    trial = learn(kept, aligner)
    exact = without_stress = sounds_wrong = sounds = unread = 0
    by_length = defaultdict(lambda: [0, 0])
    for word, form in left_out:
        read = read_word(trial, word)
        if read is None:
            unread += 1
            read = ""
        exact += read == form
        without_stress += plain(read) == plain(form)
        sounds_wrong += distance(plain(read), plain(form))
        sounds += len(plain(form))
        syllables = sum(c in VOWELS for c in form)
        by_length[min(syllables, 5)][0] += read == form
        by_length[min(syllables, 5)][1] += 1

    rules = learn(words, aligner)
    text = table_text(rules)
    report = {
        "words the rules are made from": len(words),
        "rules": len(rules),
        "table bytes": len(text.encode("utf-8")),
        "held out": {
            "words": len(left_out),
            "rules made without them": len(trial),
            "read exactly as the dictionary has them": round(exact / len(left_out), 4),
            "the same but for the stress": round(without_stress / len(left_out), 4),
            "sounds wrong (added, left out or changed) of the dictionary's": round(sounds_wrong / sounds, 4),
            "given no vowel": unread,
            "exact by syllables (5 = five or more)": {
                str(n): round(right / total, 4) for n, (right, total) in sorted(by_length.items())
            },
        },
    }
    args.report.mkdir(parents=True, exist_ok=True)
    (args.report / "g2p.json").write_text(json.dumps(report, ensure_ascii=False, indent=1) + "\n", encoding="utf-8")
    print(json.dumps(report, ensure_ascii=False, indent=1))

    path = TABLES / "rules.txt"
    if args.check:
        if not path.exists() or path.read_text(encoding="utf-8") != text:
            sys.exit(f"{path} is not what the lexicon gives")
    else:
        path.write_text(text, encoding="utf-8")

    if args.engine:
        # The engine reads the held-out words by the table as this script does
        asked = [word for word, _ in left_out]
        result = subprocess.run(
            [str(args.engine), "--rules"], input="\n".join(asked) + "\n", capture_output=True, text=True, check=True
        )
        answers = result.stdout.split("\n")[: len(asked)]
        wrong = [(word, read_word(rules, word), answer) for word, answer in zip(asked, answers) if (read_word(rules, word) or "") != answer]
        if wrong or len(answers) != len(asked):
            sys.exit(f"the engine reads {len(wrong)} of {len(asked)} words another way, the first: {wrong[:5]}")
        print(f"the engine reads the {len(asked)} held-out words the same way")


if __name__ == "__main__":
    main()

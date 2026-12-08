"""Which letters of a word spell which of its sounds.

Every letter spells no sound, one or two (x in box, u in cute); which, is
learned from the dictionary itself by counting, as in the letter-to-sound work
of Black, Lenzo and Pagel ("Issues in building general letter to sound rules",
ESCA Workshop on Speech Synthesis, 1998): start from sounds spread evenly over
the letters, count how often each letter spells each sound, lay every word out
again in the likeliest way under those counts, and repeat.
"""

import math
from collections import Counter

FLOOR = 1e-7


def _spread(letters, phones):
    """Sounds spread evenly over the letters: the first guess."""
    n, m = len(letters), len(phones)
    out = [[] for _ in range(n)]
    for j in range(m):
        out[min(n - 1, j * n // m)].append(phones[j])
    # At most two sounds a letter: pass the rest on
    for i in range(n):
        while len(out[i]) > 2:
            if i + 1 < n:
                out[i + 1].insert(0, out[i].pop())
            else:
                out[i - 1].append(out[i].pop(0))
    return [tuple(sounds) for sounds in out]


class Aligner:
    def __init__(self):
        self.log = {}
        self.unseen = {}

    def _estimate(self, counts):
        totals = Counter()
        for (letter, _), count in counts.items():
            totals[letter] += count
        self.log = {key: math.log(count / totals[key[0]]) for key, count in counts.items()}
        self.unseen = {letter: math.log(FLOOR) for letter in totals}

    def train(self, words, iterations=4):
        """`words`: (letters, phones as a tuple of symbols)."""
        counts = Counter()
        for letters, phones in words:
            if len(phones) > 2 * len(letters):
                continue
            for letter, sounds in zip(letters, _spread(letters, phones)):
                counts[(letter, sounds)] += 1
        self._estimate(counts)
        for _ in range(iterations):
            counts = Counter()
            for letters, phones in words:
                layout = self.align(letters, phones)
                if layout is None:
                    continue
                for letter, sounds in zip(letters, layout):
                    counts[(letter, sounds)] += 1
            self._estimate(counts)

    def align(self, letters, phones):
        """The sounds of each letter, as tuples; None where the word cannot
        be laid out."""
        n, m = len(letters), len(phones)
        if m > 2 * n:
            return None
        log, floor = self.log, math.log(FLOOR)
        minus = float("-inf")
        best = [[minus] * (m + 1) for _ in range(n + 1)]
        back = [[0] * (m + 1) for _ in range(n + 1)]
        best[0][0] = 0.0
        for i in range(n):
            letter = letters[i]
            row, following = best[i], best[i + 1]
            # What is left must fit in what is left
            low = max(0, m - 2 * (n - i))
            for j in range(low, m + 1):
                here = row[j]
                if here == minus:
                    continue
                for k in (0, 1, 2):
                    if j + k > m:
                        break
                    score = here + log.get((letter, phones[j : j + k]), floor)
                    if score > following[j + k]:
                        following[j + k] = score
                        back[i + 1][j + k] = k
        if best[n][m] == minus:
            return None
        layout, j = [], m
        for i in range(n, 0, -1):
            k = back[i][j]
            layout.append(phones[j - k : j])
            j -= k
        layout.reverse()
        return layout


def letter_of_each_sound(layout):
    """For every sound, the index of the letter that spells it."""
    out = []
    for i, sounds in enumerate(layout):
        out.extend(i for _ in sounds)
    return out

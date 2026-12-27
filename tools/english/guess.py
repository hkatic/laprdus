"""The lexical set of an American vowel where no British source tells it.

CMUdict writes General American, in which BATH is TRAP, LOT is PALM and the
vowels before r have merged (marry, merry, Mary; mirror, nearer; hurry, furry).
For a word that only CMUdict has, the set is guessed from the spelling. These
are guesses: the table marks the British and Australian forms they give as
derived, and `lexicon.py` measures every rule here on the words both
dictionaries have (the report's "guess" section).
"""

VOWEL_LETTERS = set("aeiouy")


class Spelling:
    """The letters of a word around the letter that spells a sound."""

    def __init__(self, word, letter_at):
        self.word = word
        self.letter_at = letter_at

    def at(self, phone):
        return self.word[self.letter_at[phone]] if self.letter_at else ""

    def after(self, phone, count=3):
        if not self.letter_at:
            return ""
        i = self.letter_at[phone]
        return self.word[i + 1 : i + 1 + count]

    def before(self, phone, count=2):
        if not self.letter_at:
            return ""
        i = self.letter_at[phone]
        return self.word[max(0, i - count) : i]

    def through(self, phone):
        """The word up to and including the letter of a sound."""
        return self.word[: self.letter_at[phone] + 1] if self.letter_at else ""


def guess_set(us, i, spelling, known_r_final):
    """The set of the vowel at `i` of an American pronunciation. `known_r_final`
    says whether a word ends in a stressed vowel and r (store, care, fur)."""
    symbol, stress = us[i]
    following = us[i + 1][0] if i + 1 < len(us) else None
    before_r = following == "R"
    r_then_vowel = before_r and i + 2 < len(us) and us[i + 2][1] is not None
    letter = spelling.at(i)
    after = spelling.after(i)
    before = spelling.before(i)

    if symbol == "AA":
        if before_r:
            # sorry, borrow, tomorrow: LOT before r
            return "Q" if r_then_vowel and letter == "o" else "A"
        if letter == "o":
            return "Q"
        if letter == "a" and before[-1:] in ("w", "u"):
            return "Q"  # want, watch, quality, squad
        return "A"
    if symbol == "AE":
        return "a"
    if symbol == "AH":
        return "V" if stress else "@"
    if symbol == "AO":
        if before_r:
            if not r_then_vowel:
                return "O"
            if letter != "o" or after[:1] != "r":
                return "O"  # aura, Laura, boarish
            if after.startswith("rr"):
                return "C"  # sorrel, torrent, horrid
            stem = spelling.through(i) + "r"
            if known_r_final(stem) or known_r_final(stem + "e"):
                return "O"  # storing, boring, adorable
            if after[1:2] == "i" and after[2:3] in VOWEL_LETTERS:
                return "O"  # glorious, historian, memorial
            if spelling.word.endswith(("ory", "ora", "oral", "orum", "orus")):
                return "O"  # story, flora, choral, forum, chorus
            return "C"  # forest, orange, majority
        if letter == "o" and after[:1] not in ("u", "a", "w"):
            return "C"  # off, loss, long, dog
        return "O"
    if symbol == "EH":
        if not before_r:
            return "E"
        if not r_then_vowel:
            return "8"
        if letter == "a":
            if after.startswith("rr"):
                return "a"  # marry, carry
            if after.startswith("ir"):
                return "8"  # fairy, dairy
            stem = spelling.through(i) + "r"
            if known_r_final(stem + "e") or known_r_final(stem):
                return "8"  # caring, sharing, scary
            if after[1:2] in ("i", "e") and after[2:3] in VOWEL_LETTERS:
                return "8"  # various, area, malaria
            if spelling.word.endswith(("ary", "aries")) and stress == 1:
                return "8"  # vary, canary
            return "a"  # Paris, charity, baron
        if letter == "e" and after[:1] in ("a", "i"):
            return "8"  # bearing, their
        return "E"  # very, merry, error
    if symbol in ("IH", "IY"):
        if not before_r:
            if symbol == "IH":
                return "I"
            return "i" if stress else "y"
        if r_then_vowel and letter in ("i", "y") and after[:1] == "r":
            return "I"  # mirror, spirit, lyric
        return "7"
    if symbol == "ER":
        if not stress:
            return "@"
        if i + 1 < len(us) and us[i + 1][1] is not None:
            # hurry, courage, worry against furry, stirring
            stem = spelling.through(i)
            rest = spelling.after(i, 4)
            if letter == "u" and rest.startswith("rr") and not known_r_final(stem + "r"):
                return "V"
            if letter == "o" and (rest.startswith("urag") or rest.startswith("uri")):
                return "V"
            if letter == "o" and before[-1:] == "w" and rest.startswith("rr"):
                return "V"
        return "3"
    if symbol == "UH":
        return "9" if before_r else "U"
    if symbol == "UW":
        return "u"
    return {"AW": "W", "AY": "Y", "EY": "e", "OW": "o", "OY": "X"}[symbol]


def guess_yod(us, i, spelling):
    """Whether British English has a yod before the vowel at `i` that
    American English lost: after t, d, n and th, where the vowel is spelled u,
    ew or eu (tune, due, new, neutral, enthusiasm)."""
    if us[i][0] != "UW" or i == 0 or us[i - 1][0] not in ("T", "D", "N", "TH"):
        return False
    letter = spelling.at(i)
    if letter == "u":
        return spelling.before(i, 1) != "o"
    return letter == "e" and spelling.after(i, 1) in ("w", "u")

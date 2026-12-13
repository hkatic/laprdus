//! What each accent makes of a form of the lexicon: the sounds of one word
//! said alone. What words do to one another (the r that links, the tap of
//! "get a", the glottal stop) is `connect()` in `frontend.rs`, the weak forms
//! `function.rs`.
//!
//! The sources of every choice are named in `docs/english.md`, "The accents".

use super::accent::Accent;
use super::dia::Dia;
use crate::formant::phones::Ph;

/// One sound of a word in an accent.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Sound {
    pub ph: Ph,
    /// 1 primary, 2 secondary, 0 none.
    pub stress: u8,
    /// A consonant that carries a syllable (bottle, button).
    pub syllabic: bool,
}

impl Sound {
    fn vowel(ph: Ph, stress: u8) -> Self {
        Self { ph, stress, syllabic: false }
    }

    fn consonant(ph: Ph) -> Self {
        Self { ph, stress: 0, syllabic: false }
    }

    /// Whether the sound carries a syllable.
    pub(super) fn is_nucleus(self) -> bool {
        self.syllabic || self.ph.is_vowel()
    }
}

/// A word in an accent.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Word {
    pub sounds: Vec<Sound>,
    /// The word ends in an r the accent says only before a vowel (car, far,
    /// better in British and Australian English).
    pub linking_r: bool,
}

fn consonant(sym: u8) -> Ph {
    match sym {
        b'p' => Ph::EnP,
        b'b' => Ph::EnB,
        b't' => Ph::EnT,
        b'd' => Ph::EnD,
        b'k' => Ph::EnK,
        b'g' => Ph::EnG,
        b'c' => Ph::EnCh,
        b'J' => Ph::EnJh,
        b'f' => Ph::EnF,
        b'v' => Ph::EnV,
        b'T' => Ph::EnTh,
        b'D' => Ph::EnDh,
        b's' => Ph::EnS,
        b'z' => Ph::EnZ,
        b'S' => Ph::EnSh,
        b'Z' => Ph::EnZh,
        b'h' => Ph::EnH,
        b'm' => Ph::EnM,
        b'n' => Ph::EnN,
        b'N' => Ph::EnNg,
        b'l' => Ph::EnL,
        b'r' => Ph::EnR,
        b'j' => Ph::EnJ,
        _ => Ph::EnW,
    }
}

/// The vowel of a lexical set in an accent, where it is one sound whatever
/// stands next to it.
fn plain_vowel(sym: u8, accent: Accent) -> Ph {
    match sym {
        b'I' => Ph::EnKit,
        b'E' => Ph::EnDress,
        b'a' => Ph::EnTrap,
        // LOT: with PALM in American English (father, bother), a rounded
        // vowel of its own in British and Australian
        b'Q' => {
            if accent == Accent::Us {
                Ph::EnPalm
            } else {
                Ph::EnLot
            }
        }
        b'V' => Ph::EnStrut,
        b'U' => Ph::EnFoot,
        b'@' => Ph::EnSchwa,
        b'i' => Ph::EnFleece,
        b'u' => Ph::EnGoose,
        b'A' => Ph::EnPalm,
        b'O' => Ph::EnThought,
        b'3' => Ph::EnNurse,
        b'y' => Ph::EnHappy,
        b'e' => Ph::EnFace,
        b'o' => Ph::EnGoat,
        b'Y' => Ph::EnPrice,
        b'W' => Ph::EnMouth,
        b'X' => Ph::EnChoice,
        // BATH: with TRAP in American English, with PALM in British; the
        // Australian choice depends on what follows (`australian_bath`)
        b'B' => {
            if accent == Accent::Us {
                Ph::EnTrap
            } else {
                Ph::EnPalm
            }
        }
        // CLOTH: with THOUGHT in American English, with LOT elsewhere
        b'C' => {
            if accent == Accent::Us {
                Ph::EnThought
            } else {
                Ph::EnLot
            }
        }
        b'7' => Ph::EnNear,
        b'8' => Ph::EnSquare,
        _ => Ph::EnCure,
    }
}

/// The consonants after which American English has lost the yod before a
/// stressed vowel (tune, due, new, suit, presume, lewd, enthusiasm), and
/// before an unstressed one that comes before the main stress with no stress
/// before it (stupidity, tutorial, nutrition, numeric; [`pretonic`]).
fn drops_yod_after(sym: u8) -> bool {
    matches!(sym, b't' | b'd' | b'n' | b's' | b'z' | b'l' | b'T')
}

/// Whether the vowel at `at` stands before the main stress of the form, with
/// no stressed vowel before it. CMUdict, read 2026-12-09: after t, d, n, s,
/// z, l, th and before such an unstressed u it has no yod in 340 words and
/// one in 9 (tuition, valuation); after a stressed vowel the yod is kept
/// about as often as not (continuation, evaluation; 20 and 26), and there the
/// form keeps what it has. After the main stress it keeps it (menu, annual,
/// continue).
fn pretonic(form: &[Dia], at: usize) -> bool {
    form[..at].iter().all(|sound| !sound.is_vowel() || sound.stress == 0)
        && form[at + 1..].iter().any(|sound| sound.is_vowel() && sound.stress == 1)
}

/// The consonants after which a weak `@l` is one syllabic l (bottle, middle,
/// tunnel, camel, puzzle, special).
fn syllabic_l_after(sym: u8) -> bool {
    matches!(
        sym,
        b'p' | b'b'
            | b't'
            | b'd'
            | b'k'
            | b'g'
            | b'f'
            | b'v'
            | b's'
            | b'z'
            | b'S'
            | b'Z'
            | b'T'
            | b'D'
            | b'c'
            | b'J'
            | b'n'
            | b'm'
    )
}

/// The sounds of a form in an accent.
pub(super) fn sounds(form: &[Dia], accent: Accent) -> Word {
    let n = form.len();
    let mut word = Word { sounds: Vec::with_capacity(n + 1), linking_r: false };
    let at = |i: usize| form.get(i).copied();
    let sym_at = |i: usize| at(i).map_or(0, |sound| sound.sym);
    let vowel_at = |i: usize| at(i).is_some_and(Dia::is_vowel);
    let mut i = 0;
    while i < n {
        let here = form[i];
        let before = if i > 0 { sym_at(i - 1) } else { 0 };
        if !here.is_vowel() {
            match here.sym {
                // An r between consonants (Laprdus, Hrvoje, Brdo, razr) is
                // syllabic/vocalized rather than post-vocalic: keep the r with
                // a brief supporting schwa so non-rhotic accents never drop it
                // ("Lapdus") and consonant clusters never swallow it.
                b'r' if i > 0
                    && before != b'r'
                    && !vowel_at(i - 1)
                    && !vowel_at(i + 1)
                    && !matches!(sym_at(i + 1), b'w' | b'j') =>
                {
                    word.sounds.push(Sound::consonant(Ph::EnR));
                    word.sounds.push(Sound::vowel(Ph::EnSchwa, 0));
                }
                b'r' if !accent.rhotic() => {
                    // Non-rhotic post-vocalic r: said before a vowel (or before
                    // w/j only when not preceded by a vowel, e.g. Delacroix);
                    // at the end of the word it waits to link before a vowel.
                    let onset_before_glide = (i == 0 || !vowel_at(i - 1)) && matches!(sym_at(i + 1), b'w' | b'j');
                    if vowel_at(i + 1) || onset_before_glide {
                        word.sounds.push(Sound::consonant(Ph::EnR));
                    } else if i + 1 == n {
                        word.linking_r = true;
                    }
                }
                b'j' if accent == Accent::Us
                    && drops_yod_after(before)
                    && !(before == b'l' && i >= 2 && sym_at(i - 2) == b'@')
                    && at(i + 1).is_some_and(|next| {
                        matches!(next.sym, b'u' | b'9') && (next.stress != 0 || pretonic(form, i + 1))
                    }) => {}
                sym => word.sounds.push(Sound::consonant(consonant(sym))),
            }
            i += 1;
            continue;
        }

        let stress = here.stress;
        let r_next = sym_at(i + 1) == b'r';
        let r_then_vowel = r_next && vowel_at(i + 2);
        // A weak vowel and l or n as one syllabic consonant, where no vowel
        // follows: bottle, middle; button, sudden, listen
        if here.sym == b'@' && stress == 0 && !vowel_at(i + 2) && i > 0 {
            let syllabic = match sym_at(i + 1) {
                b'l' => syllabic_l_after(before).then_some(Ph::EnL),
                // not after a nasal and its stop (London, Brandon keep the vowel)
                b'n' => {
                    let after_nasal = i > 1 && matches!(sym_at(i - 2), b'n' | b'm' | b'N');
                    (matches!(before, b't' | b'd' | b's' | b'z') && !after_nasal).then_some(Ph::EnN)
                }
                _ => None,
            };
            if let Some(ph) = syllabic {
                word.sounds.push(Sound { ph, stress: 0, syllabic: true });
                i += 2;
                continue;
            }
        }

        // A weak close vowel before another vowel is that of happy in every
        // accent, whichever way a dictionary writes it (video, radio, react:
        // "i ... before vowels and in final position", RO04 p. 242)
        if here.sym == b'I' && stress == 0 && vowel_at(i + 1) {
            word.sounds.push(Sound::vowel(Ph::EnHappy, 0));
            i += 1;
            continue;
        }
        if accent.rhotic() {
            american_vowel(&mut word, here.sym, stress, r_next, r_then_vowel, &mut i);
            continue;
        }
        let ph = match here.sym {
            b'B' if accent == Accent::Au && australian_trap_in_bath(sym_at(i + 1), sym_at(i + 2)) => Ph::EnTrap,
            b'I' if accent == Accent::Au && stress == 0 && australian_weak_kit_is_schwa(sym_at(i + 1)) => Ph::EnSchwa,
            b'9' => cure_without_r(accent, before),
            sym => plain_vowel(sym, accent),
        };
        word.sounds.push(Sound::vowel(ph, stress));
        i += 1;
    }
    word
}

/// One vowel of General American, with the r after it where the two are one
/// sound. Advances `i` past what it read.
fn american_vowel(word: &mut Word, sym: u8, stress: u8, r_next: bool, r_then_vowel: bool, i: &mut usize) {
    let accent = Accent::Us;
    let mut push = |ph: Ph, stress: u8| word.sounds.push(Sound::vowel(ph, stress));
    *i += 1;
    match sym {
        // NURSE and lettER are r-coloured vowels: the r is in them
        b'3' => {
            push(Ph::EnNurse, stress);
            *i += usize::from(r_next);
        }
        b'@' if r_next => {
            push(Ph::EnErr, stress);
            *i += 1;
        }
        // hurry, courage: with furry
        b'V' if r_then_vowel => {
            push(Ph::EnNurse, stress);
            *i += 1;
        }
        // near, hero: KIT and r; idea, theatre: two vowels
        b'7' => {
            if r_next {
                push(Ph::EnKit, stress);
            } else {
                push(Ph::EnFleece, stress);
                push(Ph::EnSchwa, 0);
            }
        }
        // square, Mary; marry and merry are the same vowel before r
        b'8' => push(Ph::EnDress, stress),
        b'a' if r_then_vowel => push(Ph::EnDress, stress),
        // cure, tour: FOOT and r; actual, usual: two vowels
        b'9' => {
            if r_next {
                push(Ph::EnFoot, stress);
            } else {
                push(Ph::EnGoose, stress);
                push(Ph::EnSchwa, 0);
            }
        }
        sym => push(plain_vowel(sym, accent), stress),
    }
}

/// CURE in the accents without r after a vowel: the diphthong. The words
/// that have the vowel of THOUGHT in today's speech (sure, poor, moor, your)
/// are written with it in the lexicon, word by word as the British
/// dictionary has them; tour, tourist, jury and cure keep the diphthong there.
fn cure_without_r(_accent: Accent, _before: u8) -> Ph {
    Ph::EnCure
}

/// Whether a BATH word has the vowel of TRAP in General Australian: before a
/// nasal and another consonant (dance, chance, plant, example, demand),
/// where most Australians say it, and not before a fricative (path, grass,
/// laugh, after) or in can't and aunt, which the lexicon writes with PALM.
fn australian_trap_in_bath(next: u8, after: u8) -> bool {
    matches!(next, b'n' | b'm') && super::dia::is_consonant(after)
}

/// Whether an unstressed KIT is the schwa in General Australian (rabbit,
/// wanted, boxes, with the vowel of abbot): everywhere but before a velar
/// or a palato-alveolar consonant (music, running, village, finish).
fn australian_weak_kit_is_schwa(next: u8) -> bool {
    !matches!(next, b'k' | b'g' | b'N' | b'S' | b'Z' | b'c' | b'J')
}

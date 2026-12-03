//! Which syllables of a Spanish word are stressed.
//!
//! Sources: RAE/ASALE, DPD "tilde²" 1.2 (the accent rules read backwards: a
//! word without a written accent is stressed where the rules say it needs
//! none), "acento" 1.1a (the adverbs in -mente have two stressed syllables).

use super::phonemize::{Segment, is_vowel_letter, plain};
use super::syllables::Syllables;

/// What stands before -mente in words that are no adverbs: nouns and
/// adjectives (demente, clemente) and the present subjunctive of the verbs in
/// -mentar (aumente, comente), which have one stress like any word.
const NOT_ADVERBS: &[&str] = &[
    "de",
    "cle",
    "incle",
    "vehe",
    "si",
    "au",
    "ali",
    "sobreali",
    "retroali",
    "co",
    "la",
    "fer",
    "ci",
    "fo",
    "ator",
    "tor",
    "experi",
    "comple",
    "suple",
    "imple",
    "regla",
    "argu",
    "contraargu",
    "docu",
    "instru",
    "orna",
    "sedi",
    "condi",
    "incre",
    "jura",
    "escar",
    "sacra",
    "pavi",
    "repavi",
    "parla",
    "frag",
    "seg",
    "pig",
    "cu",
    "testa",
    "salpi",
    "pi",
    "ele",
    "excre",
    "desfrag",
    "mo",
    "apara",
    "a",
    "re",
    "des",
    "ce",
    "la",
    "pati",
    "cimi",
    "herra",
    "sar",
    "regi",
    "esta",
    "desparasi",
    "cemen",
];

/// The stressed syllables of a word, from left to right; the last one is the
/// main stress. `word` is in small letters.
pub(super) fn stressed_syllables(word: &[char], segments: &[Segment], syllables: &Syllables) -> Vec<usize> {
    let count = syllables.nuclei.len();
    if count == 0 {
        return Vec::new();
    }
    if let Some(stem) = adverb_stem(word)
        && count > 2
    {
        // The stem ends where -mente begins: its own stress, then the e of
        // -mente (rápidamente, felizmente).
        let sounds = segments.iter().take_while(|segment| segment.letter < stem).count();
        return vec![single_stress(&word[..stem], &segments[..sounds], syllables, count - 2), count - 2];
    }
    vec![single_stress(word, segments, syllables, count)]
}

/// Where -mente begins in an adverb.
fn adverb_stem(word: &[char]) -> Option<usize> {
    let stem = word.len().checked_sub(5)?;
    let before: String = word[..stem].iter().collect();
    let adverb = word[stem..] == ['m', 'e', 'n', 't', 'e']
        && before.chars().count() >= 2
        && before.chars().any(|c| is_vowel_letter(plain(c).0))
        && !NOT_ADVERBS.contains(&before.as_str());
    adverb.then_some(stem)
}

/// The stress of a word (or stem) of `count` syllables.
fn single_stress(word: &[char], segments: &[Segment], syllables: &Syllables, count: usize) -> usize {
    // A written accent says it all.
    if let Some(at) = segments.iter().position(|segment| segment.acute) {
        return syllables.of(at).min(count - 1);
    }
    let last = count - 1;
    // Their g is silent, and they are stressed as the words in -n they become:
    // parquin, campin (DPD).
    if super::phonemize::ends_in_ng(word) {
        return last.saturating_sub(1);
    }
    let letter = |back: usize| word.len().checked_sub(back).map(|i| plain(word[i]).0);
    let vowel = |back: usize| letter(back).is_some_and(is_vowel_letter);
    // DPD "tilde²" 1.2.2: without an accent the stress is on the last but one
    // when the word ends in a vowel, or in an n or s no consonant stands
    // before; 1.2.1: otherwise on the last (robots, virrey, reloj).
    // A y after a consonant is a vowel like any (whisky, hobby); after a vowel
    // it counts as a consonant (virrey, Uruguay).
    let penultimate =
        vowel(1) || letter(1) == Some('y') && !vowel(2) || matches!(letter(1), Some('n' | 's')) && vowel(2);
    if penultimate { last.saturating_sub(1) } else { last }
}

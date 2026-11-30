//! The Polish clause: the shared tokenizer and clause structure, with the
//! letter-to-sound rules, the stress and the clitics of this folder. Polish
//! stress is dynamic and its vowels have no length: every word has a plain
//! (neutral) accent.

use super::phonemize::{phonemize, syllable_count};
use super::words;
use crate::formant::phones::Accent;
use crate::prosody::Utterance;
use crate::text::frontend::LanguageWords;
use crate::text::frontend::letters::{MARK_STRESS, vowel_phone};
use crate::text::frontend::tokenizer::{expand_words, join_camel, phonemize_letter_sound, tokenize};
use crate::text::frontend::utterance::{self, ensure_accent, finish_utterance};
use crate::text::{Punctuation, cyrillic};

/// What the shared tokenizer asks of Polish.
pub struct Polish;

impl LanguageWords for Polish {
    fn symbol_name(&self, c: char) -> Option<&'static str> {
        words::symbol_name(c)
    }

    fn letter_name(&self, letter: &[char]) -> &'static str {
        words::letter_name(letter)
    }

    fn is_proclitic(&self, w: &[char]) -> bool {
        words::is_proclitic(w)
    }

    fn is_enclitic(&self, w: &[char]) -> bool {
        words::is_enclitic(w)
    }

    /// Polish has w and z (w domu, z tobą); their forms with a vowel, we and
    /// ze, are words like any other.
    fn is_consonant_preposition(&self, w: &[char]) -> bool {
        words::is_consonant_preposition(w)
    }

    fn is_short_word(&self, w: &[char]) -> bool {
        words::is_short_word(w)
    }

    /// zet, gie, jot, wu, igrek are names of letters in Polish alone: in a
    /// user's spelling entry of another language they are words.
    fn shares_letter_names(&self) -> bool {
        false
    }
}

/// The sound of one letter alone, for spelling by sounds.
pub fn letter_sound(letter: &[char]) -> Utterance {
    utterance::letter_sound(letter, vowel_phone)
}

/// One clause of Polish text to phones.
pub fn process(text: &[char], punct: Punctuation, letter_sounds: bool) -> Utterance {
    let mut utt = Utterance::default();
    let tokens = tokenize(&cyrillic::to_latin(text), &Polish);
    let tokens = join_camel(tokens, syllable_count, |_| false);
    let mut words = expand_words(tokens, &Polish, letter_sounds);
    if words.is_empty() {
        return utt;
    }

    // ---- Per-word analysis: phones and stress ----
    for word in &mut words {
        word.explicit_stress = word.marks.iter().any(|&mark| mark & MARK_STRESS != 0);
        word.accent = Accent::Neutral;
        if word.letter_sound {
            phonemize_letter_sound(word);
            continue;
        }
        let phones = phonemize(&word.w, &word.marks);
        word.phones = phones.phones;
        word.letter = phones.letter;
        word.nuclei = phones.nuclei;
        word.stress = phones.stress;
        // A word without a vowel (w, z) leans on its neighbour
        if word.nuclei.is_empty() {
            word.clitic = true;
            word.prominence = 0;
        }
    }

    // ---- Clitics ----
    let count = words.len();
    for (i, word) in words.iter_mut().enumerate() {
        if word.nuclei.is_empty() || word.explicit_stress || word.letter_name || word.joined {
            continue;
        }
        let proclitic = words::is_proclitic(&word.w);
        let enclitic = words::is_enclitic(&word.w);
        if (proclitic && i + 1 < count) || (enclitic && i > 0) {
            word.clitic = true;
            word.prominence = 0;
        } else if proclitic || enclitic || words::is_function_word(&word.w) {
            word.prominence = 1;
        }
    }

    ensure_accent(&mut words);
    finish_utterance(&mut words, punct, words::is_question_word, false, &mut utt);
    utt
}

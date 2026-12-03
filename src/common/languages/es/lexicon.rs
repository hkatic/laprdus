//! The user's accent entries for Spanish: the word with an apostrophe before
//! the vowel of its stressed syllable, `v'ideo`, `W'agner`. An accent written
//! the Spanish way says the same (`vídeo`).
//!
//! Only entries that name the language (`"language": "es"`, or any entry of
//! `accents_es.json`) are Spanish: one without a language is in the notation
//! of the South Slavic lexicons, where the same letters are other sounds.

use super::phonemize::{is_vowel_letter, plain};
use std::collections::HashMap;

/// Words and the letter that carries the stress.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Lexicon {
    words: HashMap<Vec<char>, usize>,
}

impl Lexicon {
    pub(crate) fn is_empty(&self) -> bool {
        self.words.is_empty()
    }

    pub(crate) fn len(&self) -> usize {
        self.words.len()
    }

    /// The stressed letter of a word in small letters.
    pub(crate) fn stressed_letter(&self, word: &[char]) -> Option<usize> {
        self.words.get(word).copied()
    }

    /// Reads one entry and adds it; the last of a word counts.
    pub(crate) fn add(&mut self, entry: &str) -> Result<(), &'static str> {
        let entry = super::text::normalize(entry);
        let mut word = Vec::new();
        let mut marks = Vec::new();
        for c in entry.trim().chars().flat_map(char::to_lowercase) {
            match c {
                '\'' | 'ˈ' => marks.push(word.len()),
                c if c.is_alphabetic() => word.push(c),
                _ => return Err("expected one word of letters with an apostrophe before the stressed vowel"),
            }
        }
        let vowel = |at: usize| word.get(at).is_some_and(|&c| is_vowel_letter(plain(c).0) || plain(c).0 == 'y');
        let stressed = match marks[..] {
            [at] if vowel(at) => at,
            [] => word.iter().position(|&c| plain(c).1).ok_or("no stress mark")?,
            [_] => return Err("the stress mark is not before a vowel"),
            _ => return Err("more than one stress mark"),
        };
        if word.len() > crate::text::frontend::MAX_WORD_LETTERS {
            return Err("too long");
        }
        self.words.insert(word, stressed);
        Ok(())
    }
}

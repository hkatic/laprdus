//! Polish words whose reading the rules of `phonemize` do not give: the
//! user's accent entries now, the generated tables of the dictionaries later.
//!
//! The notation of an entry:
//!
//! - the word with `'` before its stressed vowel: `matem'atyka`, `men'u`;
//! - `-` between two letters that are two sounds where the rules would read
//!   them as one, as WSJP writes them (Zasady opracowania WSJP PAN, 2.5):
//!   `mar-znąć` (r and z, not rz), `pod-ziemny` (d and ź, not dź), `s-inus`
//!   (a hard s), `ne-utralny` (two vowels, not a diphthong);
//! - `spelling=reading` where the letters read differ from the letters
//!   written: `jury=ż'iri`;
//! - a final `*` makes the entry a stem: every word that begins with its
//!   letters is read with its reading and the rest of the word's letters
//!   (`mar-zn*`: marznąć, marzniesz, zamarznąć does not begin so). A stem's
//!   stress mark counts for every word it reads.
//!
//! An entry is written in small or capital letters alike; the words are
//! looked up in small letters.

use crate::text::frontend::letters::{MARK_STRESS, to_lower};
use std::collections::HashMap;

/// How the lexicon reads a word: its letters with `-` where two letters are
/// two sounds, and the accent marks of each.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Reading {
    pub letters: Vec<char>,
    pub marks: Vec<u8>,
}

/// One parsed entry.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    /// The letters as written, in small letters.
    pub spelling: Vec<char>,
    pub reading: Reading,
    pub stem: bool,
}

/// Polish words with their readings.
#[derive(Clone, Debug, Default)]
pub struct Lexicon {
    forms: HashMap<Vec<char>, Reading>,
    /// Stems, the longest first.
    stems: Vec<(Vec<char>, Reading)>,
}

fn is_letter(c: char) -> bool {
    c.is_ascii_lowercase() || "ąćęłńóśźż".contains(c)
}

fn is_vowel(c: char) -> bool {
    "aąeęioóuy".contains(c)
}

impl Lexicon {
    /// Parses one entry; the reason when it is malformed.
    pub fn parse(entry: &[char]) -> Result<Entry, &'static str> {
        let entry: Vec<char> = entry.iter().map(|&c| to_lower(c)).filter(|c| !c.is_whitespace()).collect();
        let (left, right) = match entry.iter().position(|&c| c == '=') {
            Some(at) => (&entry[..at], Some(&entry[at + 1..])),
            None => (&entry[..], None),
        };
        let stem = left.last() == Some(&'*');
        let left = left.strip_suffix(&['*']).unwrap_or(left);
        let spelling: Vec<char> = left.iter().copied().filter(|&c| c != '\'' && c != '-').collect();
        if spelling.is_empty() {
            return Err("no word");
        }
        if !spelling.iter().all(|&c| is_letter(c)) {
            return Err("a character that is not a Polish letter");
        }
        let marked = match right {
            Some(right) => {
                let right_stem = right.last() == Some(&'*');
                if right_stem != stem && right_stem {
                    return Err("a stem's reading for a whole word");
                }
                if left.iter().any(|&c| c == '\'' || c == '-') {
                    return Err("marks on the spelling of an entry with a reading");
                }
                right.strip_suffix(&['*']).unwrap_or(right)
            }
            None => left,
        };
        let reading = Self::reading(marked)?;
        Ok(Entry { spelling, reading, stem })
    }

    /// The letters and marks of a reading written with `'` and `-`.
    fn reading(marked: &[char]) -> Result<Reading, &'static str> {
        let mut reading = Reading::default();
        let mut stress = false;
        let mut stressed = 0;
        for (k, &c) in marked.iter().enumerate() {
            match c {
                '\'' => {
                    if !marked.get(k + 1).is_some_and(|&next| is_vowel(next)) {
                        return Err("' stands before a vowel");
                    }
                    stress = true;
                    stressed += 1;
                }
                '-' => {
                    let between = k > 0
                        && marked.get(k - 1).is_some_and(|&c| is_letter(c))
                        && marked.get(k + 1).is_some_and(|&c| is_letter(c));
                    if !between {
                        return Err("- stands between two letters");
                    }
                    reading.letters.push('-');
                    reading.marks.push(0);
                }
                c if is_letter(c) => {
                    reading.letters.push(c);
                    reading.marks.push(if stress { MARK_STRESS } else { 0 });
                    stress = false;
                }
                _ => return Err("a character that is not a Polish letter, ' or -"),
            }
        }
        if stressed > 1 {
            return Err("more than one stress");
        }
        if !reading.letters.iter().any(|&c| is_vowel(c)) {
            return Err("no vowel");
        }
        Ok(reading)
    }

    /// Adds an entry; false when it is malformed.
    pub fn add(&mut self, entry: &[char]) -> bool {
        let Ok(entry) = Self::parse(entry) else {
            return false;
        };
        if entry.stem {
            let at = self.stems.partition_point(|(stem, _)| stem.len() >= entry.spelling.len());
            self.stems.insert(at, (entry.spelling, entry.reading));
        } else {
            self.forms.insert(entry.spelling, entry.reading);
        }
        true
    }

    /// How a word in small letters is read: a whole form, or the longest
    /// stem it begins with and the rest of its letters.
    pub fn lookup(&self, word: &[char]) -> Option<Reading> {
        if let Some(reading) = self.forms.get(word) {
            return Some(reading.clone());
        }
        let (stem, reading) = self.stems.iter().find(|(stem, _)| word.starts_with(stem))?;
        let mut reading = reading.clone();
        for &c in &word[stem.len()..] {
            reading.letters.push(c);
            reading.marks.push(0);
        }
        Some(reading)
    }

    pub fn is_empty(&self) -> bool {
        self.forms.is_empty() && self.stems.is_empty()
    }
}

//! Spelling dictionary: what a character is called when text is read
//! character by character. It holds digits, punctuation and symbols; letters
//! are named by the language.

use super::{Kind, entries, pairs, read};
use crate::text::characters::compose;
use std::collections::HashMap;
use std::path::Path;

/// Character → pronunciation, without regard to case.
#[derive(Clone, Debug, Default)]
pub struct SpellingDictionary {
    entries: HashMap<String, String>,
}

/// The key of a character: every letter in upper case. (Until 2026-12-29 a to
/// z and č, ć, đ, š, ž alone, so an entry *Б* was not that of *б*.)
fn key(character: &str) -> String {
    // (ß stays one letter)
    let capital = |c: char| c.to_uppercase().next().filter(|_| c.to_uppercase().len() == 1).unwrap_or(c);
    character.chars().map(capital).collect()
}

impl SpellingDictionary {
    /// Replaces the entries by those of a JSON file's content. False when
    /// the dictionary is empty afterwards.
    pub fn load(&mut self, json: &str) -> bool {
        self.entries.clear();
        self.append(json)
    }

    /// Adds the entries of a JSON file's content; a later entry for a
    /// character replaces an earlier one.
    pub fn append(&mut self, json: &str) -> bool {
        let (characters, pronunciations) = Kind::Spelling.entry_keys();
        for (character, pronunciation) in pairs(&entries(json), characters, pronunciations) {
            self.add(character, pronunciation);
        }
        !self.entries.is_empty()
    }

    pub fn load_file(&mut self, path: &Path) -> bool {
        read(path).is_some_and(|json| self.load(&json))
    }

    pub fn append_file(&mut self, path: &Path) -> bool {
        read(path).is_some_and(|json| self.append(&json))
    }

    pub fn add(&mut self, character: &str, pronunciation: &str) {
        // (č as c and a caron is one letter, as in the text that is spelled)
        if !character.is_empty() && !pronunciation.is_empty() {
            self.entries.insert(key(&compose(character)), pronunciation.to_owned());
        }
    }

    /// The pronunciation of a character, if it has an entry.
    pub fn find(&self, character: &str) -> Option<&str> {
        self.entries.get(&key(character)).map(String::as_str)
    }

    pub fn clear(&mut self) {
        self.entries.clear();
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_field_names_and_any_case() {
        let mut d = SpellingDictionary::default();
        assert!(d.load(r#"{"entries": [{"character": ".", "pronunciation": "točka"}, {"character": "x"}]}"#));
        assert!(d.append(r#"{"entries": [{"grapheme": "š", "phoneme": "ša"}]}"#));
        assert_eq!((d.find("."), d.find("Š"), d.find("x"), d.len()), (Some("točka"), Some("ša"), None, 2));
        assert!(!d.load("not json"));
        for (entry, character) in
            [("c\u{30C}", "č"), ("Б", "б"), ("њ", "Њ"), ("Ä", "ä"), ("ß", "ß"), ("Đ", "đ"), (";", ";")]
        {
            let mut d = SpellingDictionary::default();
            d.add(entry, "ime");
            assert_eq!(d.find(character), Some("ime"), "{character}");
        }
    }
}

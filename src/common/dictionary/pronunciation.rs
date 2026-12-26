//! Pronunciation dictionary: words replaced by a spelling the voices read
//! right ("Facebook" → "Fejzbuk").
//!
//! A whole-word entry is a regular expression between word boundaries, so
//! one entry can cover the case forms of a word: `Messenger(a|u|e|om)?` →
//! `Mesindžer$1`. The boundaries are those of `\b`, a change between a word
//! character and any other, with every letter and digit of Unicode a word
//! character (`is_word_boundary()`): `OK` is not found inside *šok*, and an
//! entry that ends in č matches before a space. Until 2026-11-26 they knew
//! ASCII letters only, as in the C++ engine, and *šok* was read *šokej* (the
//! maintainer's report). The case-insensitive match still folds ASCII
//! letters only, as the dictionaries written for the C++ engine expect.
//!
//! An entry of the user's is plain text (`append_plain()`, since 2026-12-26,
//! ISSUES.md I-191): *C++*, *(R)*, *a.b*. As a pattern *C++* never matched, *(*
//! alone did not compile and *a.b* was found in *axb*.

use super::{entries, read};
use crate::language::Language;
use crate::text::characters::compose;
use regex::bytes::{Regex, RegexBuilder};
use serde_json::Value;
use std::path::Path;

/// One replacement.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DictionaryEntry {
    /// Text to match.
    pub grapheme: String,
    /// What is spoken instead.
    pub phoneme: String,
    pub case_sensitive: bool,
    /// Match whole words only.
    pub whole_word: bool,
    /// The languages the entry is for (`"languages": ["hr", "sr"]`); `None`,
    /// an entry without the key, is for every language. The bundled entries
    /// respell words for the letters of Croatian, Serbian, Bosnian and
    /// Slovenian (Fejzbuk, Ze Ge) and are for those four; a user's entries
    /// are for every language unless they say otherwise.
    pub languages: Option<Vec<Language>>,
}

#[derive(Clone, Debug)]
struct Rule {
    entry: DictionaryEntry,
    /// The compiled pattern of a whole-word entry (without the boundaries,
    /// which `apply()` checks) and its replacement; `None` for a substring
    /// entry or a pattern that does not compile (which is skipped).
    pattern: Option<(Regex, Vec<u8>)>,
    /// Whether a word may go on at the entry's two ends: at an end of plain
    /// text that is no letter or digit, the plus of C++, no word can.
    open: (bool, bool),
}

/// The replacement of an entry in the syntax of the regex crate: `$1`, `$&`
/// and `$$` mean what they do in an ECMAScript replacement, any other `$` is
/// a dollar sign.
fn replacement(phoneme: &str) -> Vec<u8> {
    let mut out = String::with_capacity(phoneme.len() + 4);
    let mut chars = phoneme.chars().peekable();
    while let Some(c) = chars.next() {
        if c != '$' {
            out.push(c);
            continue;
        }
        match chars.peek() {
            Some('&') => {
                chars.next();
                out.push_str("${0}");
            }
            Some(digit) if digit.is_ascii_digit() => {
                let mut group = String::new();
                while group.len() < 2
                    && let Some(digit) = chars.next_if(char::is_ascii_digit)
                {
                    group.push(digit);
                }
                out.push_str(&format!("${{{}}}", group.parse::<u32>().unwrap_or(0)));
            }
            Some('$') => {
                chars.next();
                out.push_str("$$");
            }
            _ => out.push_str("$$"),
        }
    }
    out.into_bytes()
}

impl DictionaryEntry {
    /// Whether the entry is used while the language is spoken.
    pub fn is_for(&self, language: Language) -> bool {
        self.languages.as_ref().is_none_or(|languages| languages.contains(&language))
    }
}

impl Rule {
    fn new(entry: DictionaryEntry) -> Self {
        let pattern = entry.whole_word.then(|| {
            RegexBuilder::new(&format!("(?:{})", entry.grapheme))
                .unicode(false)
                .case_insensitive(!entry.case_sensitive)
                .build()
                .ok()
                .map(|regex| (regex, replacement(&entry.phoneme)))
        });
        Self { entry, pattern: pattern.flatten(), open: (false, false) }
    }

    /// An entry whose text stands for itself, signs included.
    fn plain(entry: DictionaryEntry) -> Self {
        let mut rule = Self::new(DictionaryEntry {
            grapheme: regex::escape(&entry.grapheme),
            phoneme: entry.phoneme.replace('$', "$$"),
            ..entry.clone()
        });
        let sign = |c: Option<char>| c.is_some_and(|c| !is_word_character(c));
        rule.open = (sign(entry.grapheme.chars().next()), sign(entry.grapheme.chars().next_back()));
        rule.entry = entry;
        rule
    }

    fn apply(&self, text: Vec<u8>) -> Vec<u8> {
        let entry = &self.entry;
        if entry.whole_word {
            return match &self.pattern {
                Some((regex, replacement)) => replace_whole_words(regex, replacement, self.open, &text),
                None => text,
            };
        }
        // Substring matching; without case sensitivity ASCII letters fold.
        let fold = |bytes: &[u8]| if entry.case_sensitive { bytes.to_vec() } else { bytes.to_ascii_lowercase() };
        let (needle, phoneme) = (fold(entry.grapheme.as_bytes()), entry.phoneme.as_bytes());
        let mut text = text;
        let mut from = 0;
        while let Some(found) = text.get(from..).and_then(|rest| find(&fold(rest), &needle)) {
            let at = from + found;
            text.splice(at..at + needle.len(), phoneme.iter().copied());
            from = at + phoneme.len();
        }
        text
    }
}

/// Every match of `regex` in `text` that is a whole word replaced. A match
/// that is not one is passed over and the search goes on from its next
/// character, so a whole word that begins inside it is still found. An `open`
/// end of the entry needs no boundary there.
fn replace_whole_words(regex: &Regex, replacement: &[u8], open: (bool, bool), text: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(text.len());
    let (mut copied, mut at) = (0, 0);
    while at <= text.len() {
        let Some(captures) = regex.captures_at(text, at) else { break };
        let found = captures.get(0).expect("the whole match");
        let (start, end) = (found.start(), found.end());
        if start < end && (open.0 || is_word_boundary(text, start)) && (open.1 || is_word_boundary(text, end)) {
            out.extend_from_slice(&text[copied..start]);
            captures.expand(replacement, &mut out);
            copied = end;
            at = end;
        } else {
            at = start + char_at(text, start).map_or(1, char::len_utf8);
        }
    }
    out.extend_from_slice(&text[copied..]);
    out
}

/// Whether `\b` holds at byte `i`: the characters on its two sides, the
/// start and the end of the text being neither, are not both word characters
/// or both not. A word character is a letter or digit of any script, or `_`.
fn is_word_boundary(text: &[u8], i: usize) -> bool {
    let word = |c: Option<char>| c.is_some_and(is_word_character);
    word(char_before(text, i)) != word(char_at(text, i))
}

fn is_word_character(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// The character that starts at byte `i`; `None` at the end or inside a
/// malformed sequence.
fn char_at(text: &[u8], i: usize) -> Option<char> {
    let rest = text.get(i..)?;
    let length = match rest.first()? {
        0x00..=0x7F => 1,
        0xC0..=0xDF => 2,
        0xE0..=0xEF => 3,
        _ => 4,
    };
    std::str::from_utf8(rest.get(..length)?).ok()?.chars().next()
}

/// The character that ends at byte `i`; `None` at the start or inside a
/// malformed sequence.
fn char_before(text: &[u8], i: usize) -> Option<char> {
    let head = text.get(..i)?;
    let start = (head.len().saturating_sub(4)..head.len()).rev().find(|&k| head[k] & 0xC0 != 0x80)?;
    std::str::from_utf8(&head[start..]).ok()?.chars().next_back()
}

fn find(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack.windows(needle.len()).position(|window| window == needle)
}

/// The replacements, applied in the order they were loaded.
#[derive(Clone, Debug, Default)]
pub struct PronunciationDictionary {
    rules: Vec<Rule>,
}

impl PronunciationDictionary {
    /// Replaces the entries by those of a JSON file's content. False when
    /// the dictionary is empty afterwards.
    pub fn load(&mut self, json: &str) -> bool {
        self.rules.clear();
        self.append(json)
    }

    /// Adds the entries of a JSON file's content.
    pub fn append(&mut self, json: &str) -> bool {
        self.append_as(json, Rule::new)
    }

    /// Adds the entries of a user's file: plain text, no patterns.
    pub fn append_plain(&mut self, json: &str) -> bool {
        self.append_as(json, Rule::plain)
    }

    fn append_as(&mut self, json: &str, rule: fn(DictionaryEntry) -> Rule) -> bool {
        for entry in entries(json) {
            let field = |key| entry.get(key).and_then(Value::as_str).unwrap_or_default().to_owned();
            let flag = |key, default| entry.get(key).and_then(Value::as_bool).unwrap_or(default);
            // A tag that names no language is left out
            let languages = entry
                .get("languages")
                .and_then(Value::as_array)
                .map(|tags| tags.iter().filter_map(Value::as_str).filter_map(Language::parse).collect());
            let entry = DictionaryEntry {
                grapheme: field("grapheme"),
                phoneme: field("phoneme"),
                case_sensitive: flag("caseSensitive", false),
                whole_word: flag("wholeWord", true),
                languages,
            };
            self.add_as(entry, rule);
        }
        !self.rules.is_empty()
    }

    pub fn load_file(&mut self, path: &Path) -> bool {
        read(path).is_some_and(|json| self.load(&json))
    }

    pub fn append_file(&mut self, path: &Path) -> bool {
        read(path).is_some_and(|json| self.append(&json))
    }

    /// Adds one entry; one without a grapheme or a phoneme is ignored.
    /// The letters of both are in one piece, as those of the text they are
    /// looked for in (`characters::normalize()`).
    pub fn add(&mut self, entry: DictionaryEntry) {
        self.add_as(entry, Rule::new);
    }

    fn add_as(&mut self, mut entry: DictionaryEntry, rule: fn(DictionaryEntry) -> Rule) {
        entry.grapheme = compose(&entry.grapheme).into_owned();
        entry.phoneme = compose(&entry.phoneme).into_owned();
        if !entry.grapheme.is_empty() && !entry.phoneme.is_empty() {
            self.rules.push(rule(entry));
        }
    }

    /// The text with every entry's replacement made.
    pub fn apply(&self, text: &str) -> String {
        self.apply_where(text, |_| true)
    }

    /// The text with the replacements of the entries for the language made.
    pub fn apply_in(&self, text: &str, language: Language) -> String {
        self.apply_where(text, |entry| entry.is_for(language))
    }

    fn apply_where(&self, text: &str, used: impl Fn(&DictionaryEntry) -> bool) -> String {
        if self.rules.is_empty() || text.is_empty() {
            return text.to_owned();
        }
        let replaced = self
            .rules
            .iter()
            .filter(|rule| used(&rule.entry))
            .fold(text.as_bytes().to_vec(), |text, rule| rule.apply(text));
        String::from_utf8(replaced).unwrap_or_else(|error| String::from_utf8_lossy(error.as_bytes()).into_owned())
    }

    pub fn clear(&mut self) {
        self.rules.clear();
    }

    pub fn len(&self) -> usize {
        self.rules.len()
    }

    pub fn is_empty(&self) -> bool {
        self.rules.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dictionary(entries: &str) -> PronunciationDictionary {
        let mut dictionary = PronunciationDictionary::default();
        assert!(dictionary.load(&format!(r#"{{"version": "1.0", "entries": [{entries}]}}"#)));
        dictionary
    }

    #[test]
    fn whole_words_and_case_forms() {
        let d = dictionary(
            r#"{"grapheme": "Messenger(a|u|e|om)?", "phoneme": "Mesindžer$1"},
               {"grapheme": "OK", "phoneme": "Okej", "caseSensitive": true},
               {"grapheme": "broken(", "phoneme": "x"}, {"grapheme": "", "phoneme": "x"}"#,
        );
        assert_eq!(d.len(), 3);
        assert_eq!(
            d.apply("na messengeru i Messengerom, OK? ok. TOKEN"),
            "na Mesindžeru i Mesindžerom, Okej? ok. TOKEN"
        );
    }

    /// The maintainer's report of 2026-11-25: šok was read šokej, because
    /// the boundaries knew ASCII letters only and OK was found after the š.
    /// Every letter is a word character now, on both sides of an entry.
    #[test]
    fn whole_words_next_to_letters_of_any_script() {
        let d = dictionary(
            r#"{"grapheme": "OK", "phoneme": "Okej"},
               {"grapheme": "Ivančić", "phoneme": "Ivančić-Ivo"},
               {"grapheme": "Facebook(a|u)?", "phoneme": "Fejzbuk$1"}"#,
        );
        for (text, expected) in [
            ("šok", "šok"),
            ("Šok i ŠOK.", "Šok i ŠOK."),
            ("Čok, oké, okč", "Čok, oké, okč"),
            ("OK. Ok, ok!", "Okej. Okej, Okej!"),
            ("(ok) „ok” ok\u{a0}", "(Okej) „Okej” Okej\u{a0}"),
            ("Ivančić je tu, Ivančića nema", "Ivančić-Ivo je tu, Ivančića nema"),
            ("na Facebooku, žFacebook", "na Fejzbuku, žFacebook"),
            ("Шок ok", "Шок Okej"),
        ] {
            assert_eq!(d.apply(text), expected, "{text}");
        }
    }

    /// An entry of the user's is plain text (ISSUES.md I-191).
    #[test]
    fn a_users_entry_is_plain_text() {
        let mut d = PronunciationDictionary::default();
        assert!(d.append_plain(
            r#"{"entries": [{"grapheme": "C++", "phoneme": "ce plus plus"}, {"grapheme": "(R)", "phoneme": "registrirano"},
                {"grapheme": "a.b", "phoneme": "a be"}, {"grapheme": "Messenger(a|u)?", "phoneme": "x"},
                {"grapheme": "€$", "phoneme": "evro $1 $$"}, {"grapheme": ".NET", "phoneme": "dot net"},
                {"grapheme": "OK", "phoneme": "okej"}, {"grapheme": "km/h", "phoneme": "kilometara na sat"}]}"#
        ));
        for (text, expected) in [
            ("Učim C++ i c++.", "Učim ce plus plus i ce plus plus."),
            ("ABC++ i C+", "ABC++ i C+"),
            ("Laprdus (R)", "Laprdus registrirano"),
            ("a.b, axb, a.bc", "a be, axb, a.bc"),
            ("Messengera", "Messengera"),
            ("€$", "evro $1 $$"),
            ("Uz .NET ide", "Uz dot net ide"),
            ("šok OK", "šok okej"),
            ("50 km/h", "50 kilometara na sat"),
        ] {
            assert_eq!(d.apply(text), expected, "{text}");
        }
    }

    #[test]
    fn substrings() {
        let d = dictionary(r#"{"grapheme": "Ph", "phoneme": "f", "wholeWord": false}"#);
        assert_eq!(d.apply("Photo graph PHONE"), "foto graf fONE");
    }

    #[test]
    fn replacement_syntax() {
        assert_eq!(replacement("a$1b $& $$ $x"), b"a${1}b ${0} $$ $$x");
    }

    /// An entry for some languages is used only while one of them is
    /// spoken; one without the key in every language
    #[test]
    fn an_entry_for_some_languages_is_used_only_in_them() {
        let d = dictionary(
            r#"{"grapheme": "ZG", "phoneme": "Ze Ge", "languages": ["hr", "sr", "bs", "sl", "xx"]},
               {"grapheme": "NVDA", "phoneme": "en fau de a"}"#,
        );
        assert_eq!(d.apply_in("ZG NVDA", Language::Croatian), "Ze Ge en fau de a");
        assert_eq!(d.apply_in("ZG NVDA", Language::Slovenian), "Ze Ge en fau de a");
        assert_eq!(d.apply_in("ZG NVDA", Language::Polish), "ZG en fau de a");
        assert_eq!(d.apply("ZG"), "Ze Ge");
        let none = dictionary(r#"{"grapheme": "ZG", "phoneme": "Ze Ge", "languages": []}"#);
        assert_eq!(none.apply_in("ZG", Language::Croatian), "ZG");
    }
}

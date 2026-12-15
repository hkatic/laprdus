//! The dictionaries that shape text before it is spoken: pronunciation
//! replacements, character names for spelling, and emoji names.
//!
//! All are JSON files of one shape, `{ "version": "1.0", "entries": [ {...} ]
//! }`. The bundled files name their fields by what they hold (`emoji` and
//! `text`, `character` and `pronunciation`); the dictionary editors of the
//! apps save every dictionary type as `grapheme` and `phoneme`, so both are
//! read. An entry that lacks a field is skipped; the rest of the file still
//! loads. So does the rest of a file that a hand edit left short of JSON
//! ([`parse`]).
//!
//! Every kind comes as a file for every language and one for each language
//! (the maintainer's request of 2026-12-01; until then only the bundled
//! emoji names had files of one language): `user.json` and `user_sl.json`,
//! `internal.json` and `internal_sl.json` ([`language_file`]). The language
//! spoken puts its file's entries before those for every language
//! ([`Layered`]), and the engine puts the user's before the bundled ones.

pub mod emoji;
pub mod pronunciation;
pub mod spelling;

use crate::config::without_trailing_commas;
use crate::language::Language;
use crate::text::frontend::user_lexicon::json_entries;
use serde_json::Value;
use std::collections::HashMap;
use std::path::Path;

/// The kinds of dictionary, with the names of their files.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    /// Pronunciation: text replaced by text.
    Pronunciation,
    /// What a character is called when it is spelled.
    Spelling,
    /// What an emoji is called.
    Emoji,
    /// Word stress (the user's accent lexicon).
    Accents,
}

impl Kind {
    pub const ALL: [Kind; 4] = [Kind::Pronunciation, Kind::Spelling, Kind::Emoji, Kind::Accents];

    /// The user's file of this kind for every language, in the configuration
    /// directory.
    pub fn user_file(self) -> &'static str {
        match self {
            Kind::Pronunciation => "user.json",
            Kind::Spelling => "spelling.json",
            Kind::Emoji => "emoji.json",
            Kind::Accents => "accents.json",
        }
    }

    /// The bundled file of this kind for every language; the accent
    /// lexicons are built into the engine, so accents have none.
    pub fn bundled_file(self) -> Option<&'static str> {
        match self {
            Kind::Pronunciation => Some("internal.json"),
            Kind::Spelling => Some("spelling.json"),
            Kind::Emoji => Some("emoji.json"),
            Kind::Accents => None,
        }
    }
}

/// The name of a file of one language, next to the file for every language
/// it belongs to: `user.json` and Slovenian give `user_sl.json`; `None`, the
/// name itself. The three English accents share one file, `user_en.json`
/// ([`Language::dictionary_code`]).
pub fn language_file(name: &str, language: Option<Language>) -> String {
    match (language, name.rsplit_once('.')) {
        (None, _) => name.to_owned(),
        (Some(language), Some((stem, extension))) => format!("{stem}_{}.{extension}", language.dictionary_code()),
        (Some(language), None) => format!("{name}_{}", language.dictionary_code()),
    }
}

/// A dictionary for every language and the dictionaries of single
/// languages.
#[derive(Clone, Debug, Default)]
pub struct Layered<D> {
    pub global: D,
    pub languages: HashMap<Language, D>,
}

impl<D: Default> Layered<D> {
    /// The dictionary of a language (made when there is none), or with
    /// `None` the one for every language.
    pub fn layer_mut(&mut self, language: Option<Language>) -> &mut D {
        match language {
            Some(language) => self.languages.entry(language).or_default(),
            None => &mut self.global,
        }
    }

    /// The dictionaries that apply while a language is spoken: its own
    /// first, then the one for every language.
    pub fn layers(&self, language: Language) -> impl Iterator<Item = &D> {
        self.languages.get(&language).into_iter().chain(std::iter::once(&self.global))
    }

    /// [`layers`](Self::layers), without the one for every language unless
    /// `shared`: the bundled dictionaries of a language that does not use the
    /// Croatian ones.
    pub fn layers_shared(&self, language: Language, shared: bool) -> impl Iterator<Item = &D> {
        self.languages.get(&language).into_iter().chain(shared.then_some(&self.global))
    }

    pub fn clear(&mut self) {
        self.global = D::default();
        self.languages.clear();
    }

    /// Replaces every layer by the file `name` and the files of single
    /// languages next to it ([`language_file`]), as `read` gives them by
    /// name; `load` reads one file's content into a dictionary. False when
    /// the file for every language could not be read or loaded.
    pub fn load_with(
        &mut self,
        name: &str,
        read: &mut dyn FnMut(&str) -> Option<String>,
        load: fn(&mut D, &str) -> bool,
    ) -> bool {
        // A byte order mark, which Windows editors write, is not JSON
        let mut read = |name: &str| read(name).map(|json| json.trim_start_matches('\u{FEFF}').to_owned());
        self.clear();
        let loaded = read(name).is_some_and(|json| load(&mut self.global, &json));
        for language in Language::ALL {
            if let Some(json) = read(&language_file(name, Some(language))) {
                let json = for_language(json, language);
                let mut dictionary = D::default();
                if load(&mut dictionary, &json) {
                    self.languages.insert(language, dictionary);
                }
            }
        }
        loaded
    }

    /// [`load_with`](Self::load_with) from the files of a directory; `path`
    /// is the file for every language.
    pub fn load_files(&mut self, path: &Path, load: fn(&mut D, &str) -> bool) -> bool {
        let directory = path.parent().unwrap_or(Path::new("")).to_owned();
        let name = path.file_name().unwrap_or_default().to_string_lossy().into_owned();
        self.load_with(&name, &mut |name| read(&directory.join(name)), load)
    }
}

/// A language file's content without the entries that name other languages
/// (`"languages": ["en-GB", "en-AU"]`): the three English accents share
/// their files (`emoji_en.json`), and an emoji is an *eggplant* in one and an
/// *aubergine* in the others. A file in which no entry names a language, as
/// every file of a language with one accent, is returned as it is.
///
/// A hand-edited file that is not JSON keeps the entries that can be read
/// ([`parse`]), and their tags count as in any other file: read strictly
/// here, such a file would reach the dictionary whole, and an entry for one
/// accent would apply in the three.
fn for_language(json: String, language: Language) -> String {
    if !json.contains("\"languages\"") {
        return json;
    }
    let spoken = |entry: &Value| match entry.get("languages").and_then(Value::as_array) {
        Some(tags) => tags.iter().filter_map(Value::as_str).flat_map(Language::tagged).any(|named| named == language),
        None => true,
    };
    match serde_json::from_str::<Value>(&json) {
        Ok(Value::Object(mut file)) => {
            let Some(Value::Array(entries)) = file.get_mut("entries") else { return json };
            entries.retain(spoken);
            Value::Object(file).to_string()
        }
        Ok(_) => json,
        Err(_) => {
            let mut entries = parse(&json).0;
            if entries.is_empty() {
                return json;
            }
            entries.retain(spoken);
            serde_json::json!({ "entries": entries }).to_string()
        }
    }
}

/// The entry objects of a dictionary file.
fn entries(json: &str) -> Vec<Value> {
    parse(json).0
}

/// The entry objects of a dictionary file and, for a file that is not JSON,
/// what is wrong with it and how much of it was read.
///
/// Users edit these files by hand, and a slip must not cost the whole file.
/// Version 1.0 read a file entry by entry; from the Rust port until
/// 2026-12-15 one trailing comma left a dictionary without a single entry,
/// and nothing said so, while the Configurator went on listing them.
///
/// - A file that is JSON is read as such.
/// - A file that is JSON but for trailing commas, the usual slip, is read
///   without them, as `settings.json` is, and nothing is said.
/// - Of any other file every entry that is a JSON object by itself is read
///   (a missing comma between two entries costs nothing, an entry broken
///   inside costs that entry), and the answer says what the parser stopped
///   at and how many entries were read.
pub(crate) fn parse(json: &str) -> (Vec<Value>, Option<String>) {
    let json = json.trim_start_matches('\u{FEFF}');
    let value = |text: &str| {
        serde_json::from_str::<Value>(text).or_else(|_| serde_json::from_str(&without_trailing_commas(text)))
    };
    let error = match value(json) {
        Ok(Value::Object(mut file)) => {
            return match file.remove("entries") {
                Some(Value::Array(entries)) => (entries, None),
                _ => (Vec::new(), None),
            };
        }
        Ok(_) => return (Vec::new(), None),
        Err(error) => error,
    };
    let objects = json_entries(json.as_bytes());
    let read: Vec<Value> = objects.iter().filter_map(|object| value(std::str::from_utf8(object).ok()?).ok()).collect();
    let problem = format!("{error}; {} of {} entries read", read.len(), objects.len());
    (read, Some(problem))
}

/// What is wrong with a dictionary file that is not JSON, and how much of
/// it was read ([`parse`]); `None` for a file read whole.
pub(crate) fn problem(json: &str) -> Option<String> {
    parse(json).1
}

/// The first of `keys` that holds a non-empty string in an entry.
fn text<'a>(entry: &'a Value, keys: &[&str]) -> Option<&'a str> {
    keys.iter().find_map(|key| entry.get(key)?.as_str().filter(|text| !text.is_empty()))
}

/// The pairs of an entry list: what is replaced and what replaces it.
fn pairs<'a>(entries: &'a [Value], from: &'a [&str], to: &'a [&str]) -> impl Iterator<Item = (&'a str, &'a str)> {
    entries.iter().filter_map(move |entry| Some((text(entry, from)?, text(entry, to)?)))
}

/// A file's text; a byte order mark, which Windows editors write, is dropped.
pub(crate) fn read(path: &Path) -> Option<String> {
    let text = std::fs::read_to_string(path).ok()?;
    Some(text.strip_prefix('\u{FEFF}').map(str::to_owned).unwrap_or(text))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dictionary::pronunciation::PronunciationDictionary;
    use crate::dictionary::spelling::SpellingDictionary;

    /// What each entry read from a file replaces.
    fn read(json: &str) -> Vec<String> {
        let entries = parse(json).0;
        entries.iter().map(|entry| text(entry, &["grapheme", "character"]).unwrap_or("?").to_owned()).collect()
    }

    /// A file that is JSON is read as it always was, and nothing is said.
    #[test]
    fn a_json_file_is_read_as_before() {
        let json = r#"{"version": "1.0", "entries": [{"grapheme": "a", "phoneme": "b"}, {"grapheme": "c"}, 5]}"#;
        assert_eq!(read(json), ["a", "c", "?"]);
        assert_eq!(problem(json), None);
        assert_eq!(read(&format!("\u{FEFF}{json}")), ["a", "c", "?"]);
        // JSON without an entries array has no entries, and that is no fault
        for json in ["{}", r#"{"entries": 5}"#, "[]", "5"] {
            assert_eq!(parse(json), (Vec::new(), None), "{json}");
        }
    }

    /// The usual slip of a hand edit: the file is read whole, without a word.
    #[test]
    fn trailing_commas_are_forgiven() {
        let json = r#"{
            "version": "1.0",
            "entries": [
                {"grapheme": "a", "phoneme": "b",},
                {"grapheme": "c,}", "phoneme": "d", "wholeWord": false},
            ],
        }"#;
        assert_eq!(read(json), ["a", "c,}"]);
        assert_eq!(problem(json), None);
        let mut dictionary = PronunciationDictionary::default();
        assert!(dictionary.load(json));
        // The comma inside the text to replace is the user's and stays
        assert_eq!((dictionary.len(), dictionary.apply("a c,}")), (2, "b d".to_owned()));
    }

    /// Any other file that is not JSON is read entry by entry, as version
    /// 1.0 read it, and the answer says what was wrong and how much was read.
    #[test]
    fn a_file_that_is_not_json_keeps_its_entries() {
        // A comma forgotten between two entries, and a comment
        let json = r#"{"entries": [
            {"grapheme": "a", "phoneme": "b"}
            {"grapheme": "c", "phoneme": "d",}  // mine
        ]}"#;
        assert_eq!(read(json), ["a", "c"]);
        let said = problem(json).expect("a problem");
        assert!(said.contains("line 3") && said.ends_with("2 of 2 entries read"), "{said}");

        // An entry broken inside costs that entry alone
        let json = r#"{"entries": [{"grapheme": "a", "phoneme": "b"}, {"grapheme": "c" "phoneme": "d"},
            {"grapheme": "e", "phoneme": "f"}]}"#;
        assert_eq!(read(json), ["a", "e"]);
        assert!(problem(json).is_some_and(|said| said.ends_with("2 of 3 entries read")));
        let mut dictionary = PronunciationDictionary::default();
        assert!(dictionary.load(json));
        assert_eq!(dictionary.apply("a c e"), "b c f");

        // A brace and a bracket as spelled characters do not end an entry
        let json = r#"{"entries": [{"character": "}", "pronunciation": "desna vitica"}
            {"character": "]", "pronunciation": "desna uglata"}, {"character": "\"", "pronunciation": "navodnik"}]}"#;
        assert_eq!(read(json), ["}", "]", "\""]);
        let mut spelling = SpellingDictionary::default();
        assert!(spelling.load(json));
        assert_eq!((spelling.find("}"), spelling.find("]")), (Some("desna vitica"), Some("desna uglata")));

        // A file cut short keeps its whole entries
        let json = r#"{"entries": [{"grapheme": "a", "phoneme": "b"}, {"grapheme": "c", "pho"#;
        assert_eq!(read(json), ["a"]);
        assert!(problem(json).is_some_and(|said| said.ends_with("1 of 1 entries read")));

        // Nothing to read at all
        assert!(read("no json").is_empty());
        assert!(problem("no json").is_some_and(|said| said.ends_with("0 of 0 entries read")));
        assert!(!PronunciationDictionary::default().load("no json"));
    }

    #[test]
    fn a_language_file_may_hold_entries_for_single_accents() {
        let file = r#"{"entries": [
            {"emoji": "A", "text": "all"},
            {"emoji": "B", "text": "american", "languages": ["en-US"]},
            {"emoji": "B", "text": "other", "languages": ["en-GB", "en-AU"]},
            {"emoji": "C", "text": "english", "languages": ["en"]},
            {"emoji": "D", "text": "nobody", "languages": ["xx"]}]}"#;
        let texts = |language: Language| -> Vec<String> {
            let kept = entries(&for_language(file.to_owned(), language));
            kept.iter().map(|entry| entry["text"].as_str().unwrap_or_default().to_owned()).collect()
        };
        assert_eq!(texts(Language::EnglishUs), ["all", "american", "english"]);
        assert_eq!(texts(Language::EnglishGb), ["all", "other", "english"]);
        assert_eq!(texts(Language::EnglishAu), ["all", "other", "english"]);
        assert_eq!(texts(Language::Slovenian), ["all"]);
        // A file that names no language is the text it was
        let plain = r#"{ "entries": [ { "emoji": "A", "text": "all" } ] }"#;
        assert_eq!(for_language(plain.to_owned(), Language::EnglishGb), plain);
    }

    /// The accents an entry names count in a hand-edited file too, whether
    /// it has trailing commas or is read entry by entry.
    #[test]
    fn a_hand_edited_language_file_keeps_its_tags() {
        let texts = |file: &str, language: Language| -> Vec<String> {
            let kept = entries(&for_language(file.to_owned(), language));
            kept.iter().map(|entry| entry["text"].as_str().unwrap_or_default().to_owned()).collect()
        };
        let commas = r#"{"entries": [
            {"emoji": "A", "text": "all",},
            {"emoji": "B", "text": "american", "languages": ["en-US"],},
            {"emoji": "B", "text": "other", "languages": ["en-GB", "en-AU",]},
        ],}"#;
        // A comma forgotten after the first entry, and the third broken inside
        let broken = r#"{"entries": [
            {"emoji": "A", "text": "all"}
            {"emoji": "B", "text": "american", "languages": ["en-US"]},
            {"emoji": "C" "text": "lost", "languages": ["en-US"]},
            {"emoji": "B", "text": "other", "languages": ["en-GB", "en-AU"]}
        ]}"#;
        for file in [commas, broken] {
            assert_eq!(texts(file, Language::EnglishUs), ["all", "american"], "{file}");
            assert_eq!(texts(file, Language::EnglishGb), ["all", "other"], "{file}");
            assert_eq!(texts(file, Language::EnglishAu), ["all", "other"], "{file}");
        }
        // The report of such a file is made from the file as the user wrote it
        assert_eq!(problem(commas), None);
        assert!(problem(broken).is_some_and(|said| said.ends_with("3 of 4 entries read")));
        // Nothing that can be read stays what it was, for the dictionary to refuse
        let nothing = r#"no json, though it says "languages""#;
        assert_eq!(for_language(nothing.to_owned(), Language::EnglishGb), nothing);
    }
}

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

    /// The names under which an entry of this kind holds its two texts,
    /// what is matched and what is said for it, each list in the order the
    /// names are tried: a spelling entry is written with `character` and
    /// `pronunciation`, as the manual shows it, an emoji entry with `emoji`
    /// and `text`, and either with `grapheme` and `phoneme`, as the
    /// dictionary editors write every kind. The accent lexicon's entries are
    /// a `word` or a `verb` and have no such pair.
    ///
    /// One list, for the engine and for an editor that reads a file key by
    /// key: until 2026-12-15 the Laprdus Configurator knew `grapheme` and
    /// `phoneme` alone, listed nothing of a spelling dictionary written as
    /// the manual shows it, and saved it without its entries (I-70).
    pub fn entry_keys(self) -> (&'static [&'static str], &'static [&'static str]) {
        match self {
            Kind::Pronunciation => (&["grapheme"], &["phoneme"]),
            Kind::Spelling => (&["character", "grapheme"], &["pronunciation", "phoneme"]),
            Kind::Emoji => (&["emoji", "grapheme"], &["text", "phoneme"]),
            Kind::Accents => (&[], &[]),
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
///   without them, as `settings.json` is, and nothing is said. So is one
///   that is JSON but for comments, `//` to the end of the line and `/* ...
///   */` (I-65, the maintainer's decision): an entry the user commented out
///   is none, and a note beside an entry or a field costs nothing.
/// - Of any other file every entry that is a JSON object by itself is read
///   (a missing comma between two entries costs nothing, an entry broken
///   inside costs that entry), and the answer says what the parser stopped
///   at and how many entries were read. A missing quote or brace costs its
///   entry too and not the entries after it (`json_entries()`; until later
///   that day it cost them all, and the count left them out).
/// - An entry with a character that is not UTF-8 in one of its two texts
///   ([`decode`]) can neither match nor say what the user wrote: it is not
///   read, and the answer names the first line with such a character.
pub(crate) fn parse(json: &str) -> (Vec<Value>, Option<String>) {
    let (mut entries, total, error) = read_entries(json);
    let undecoded = json.find(UNREADABLE).map(|at| {
        let texts = || Kind::ALL.into_iter().flat_map(|kind| [kind.entry_keys().0, kind.entry_keys().1]).flatten();
        entries
            .retain(|entry| !texts().filter_map(|key| entry.get(key)?.as_str()).any(|text| text.contains(UNREADABLE)));
        format!("not UTF-8 at line {}", json[..at].matches('\n').count() + 1)
    });
    let faults: Vec<String> = undecoded.into_iter().chain(error).collect();
    let problem =
        (!faults.is_empty()).then(|| format!("{}; {} of {total} entries read", faults.join("; "), entries.len()));
    (entries, problem)
}

/// The entry objects of a dictionary file that can be read, how many it has,
/// and what a parser says of a file that is not JSON ([`parse`]).
fn read_entries(json: &str) -> (Vec<Value>, usize, Option<String>) {
    let json = json.trim_start_matches('\u{FEFF}');
    let value = |text: &str| {
        serde_json::from_str::<Value>(text).or_else(|_| serde_json::from_str(&without_trailing_commas(text))).or_else(
            |error| match text.contains("//") || text.contains("/*") {
                true => serde_json::from_str(&without_trailing_commas(&without_comments(text))),
                false => Err(error),
            },
        )
    };
    let error = match value(json) {
        Ok(Value::Object(mut file)) => {
            let entries = match file.remove("entries") {
                Some(Value::Array(entries)) => entries,
                _ => Vec::new(),
            };
            let total = entries.len();
            return (entries, total, None);
        }
        Ok(_) => return (Vec::new(), 0, None),
        Err(error) => error,
    };
    // An entry without its closing brace is none that can be read; it counts
    let objects = json_entries(json.as_bytes());
    let closed = objects.iter().filter_map(|&(object, closed)| closed.then_some(object));
    let read: Vec<Value> = closed.filter_map(|object| value(std::str::from_utf8(object).ok()?).ok()).collect();
    (read, objects.len(), Some(error.to_string()))
}

/// JSON text with its comments blanked: outside a string, `//` to the end of
/// its line and `/* ... */` become spaces, byte for byte, and the line breaks
/// stay, so that what a parser then says about the text names the line and
/// the column of the file. A string ends with its line at the latest, as
/// `json_entries()` reads it.
pub(crate) fn without_comments(json: &str) -> String {
    #[derive(PartialEq)]
    enum In {
        Text,
        String,
        Line,
        Block,
    }
    let mut out = String::with_capacity(json.len());
    let mut state = In::Text;
    let mut chars = json.chars().peekable();
    let blank = |out: &mut String, c: char| out.extend(std::iter::repeat_n(' ', c.len_utf8()));
    while let Some(c) = chars.next() {
        let line_break = c == '\n' || c == '\r';
        match state {
            In::Text if c == '/' && matches!(chars.peek(), Some('/' | '*')) => {
                state = if chars.next() == Some('/') { In::Line } else { In::Block };
                out.push_str("  ");
            }
            In::Text => {
                state = if c == '"' { In::String } else { In::Text };
                out.push(c);
            }
            In::String => {
                out.push(c);
                if c == '\\' {
                    out.extend(chars.next());
                } else if c == '"' || line_break {
                    state = In::Text;
                }
            }
            In::Line if line_break => {
                state = In::Text;
                out.push(c);
            }
            In::Block if c == '*' && chars.peek() == Some(&'/') => {
                chars.next();
                state = In::Text;
                out.push_str("  ");
            }
            In::Line | In::Block if line_break => out.push(c),
            In::Line | In::Block => blank(&mut out, c),
        }
    }
    out
}

/// The text of every entry of a dictionary file, read as the engine reads
/// a file that is not JSON: one that lacks its closing brace too, and each
/// without its comments. For an editor that lists a hand-edited file key
/// by key (the Laprdus Configurator), so that it finds the entries the
/// engine finds.
pub fn entry_texts(json: &str) -> Vec<String> {
    let json = json.trim_start_matches('\u{FEFF}');
    let entries = json_entries(json.as_bytes());
    entries.into_iter().map(|(entry, _)| without_comments(&String::from_utf8_lossy(entry))).collect()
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

/// Stands in a file's text for what is not UTF-8 in the file: a noncharacter,
/// which no text holds. U+FFFD could be the user's own, a character with an
/// entry in a spelling dictionary.
pub(crate) const UNREADABLE: char = '\u{FFFF}';

/// A file's text; a byte order mark, which Windows editors write, is dropped,
/// and what is not UTF-8 becomes [`UNREADABLE`].
///
/// An editor that saves in a Windows code page writes the letters č, ć, đ, š
/// and ž so. Until 2026-12-24 (I-114) one such letter left the user without
/// the whole dictionary, and nothing said so; version 1.0 read the entries
/// without one, and so does [`parse`], which names the file.
fn decode(bytes: &[u8]) -> String {
    let bytes = bytes.strip_prefix("\u{FEFF}".as_bytes()).unwrap_or(bytes);
    let mut text = String::with_capacity(bytes.len());
    for chunk in bytes.utf8_chunks() {
        text.push_str(chunk.valid());
        if !chunk.invalid().is_empty() {
            text.push(UNREADABLE);
        }
    }
    text
}

/// The text of a dictionary file ([`parse`] says what is wrong with it);
/// `None` for one that is not there or cannot be opened.
pub fn read(path: &Path) -> Option<String> {
    Some(decode(&std::fs::read(path).ok()?))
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

        // A file cut short keeps its whole entries, and the one that was cut counts
        let json = r#"{"entries": [{"grapheme": "a", "phoneme": "b"}, {"grapheme": "c", "pho"#;
        assert_eq!(read(json), ["a"]);
        assert!(problem(json).is_some_and(|said| said.ends_with("1 of 2 entries read")));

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
        // An entry that is commented out is none in any accent, and a tag
        // that is commented out is none either
        let comments = r#"{"entries": [
            {"emoji": "A", "text": "all"}, // {"emoji": "D", "text": "out", "languages": ["en-US"]},
            /* {"emoji": "E", "text": "out too"}, */
            {"emoji": "B", "text": "american", "languages": ["en-US" /* , "en-GB" */]},
            {"emoji": "B", "text": "other", "languages": ["en-GB", "en-AU"]}
        ]}"#;
        assert_eq!(texts(comments, Language::EnglishUs), ["all", "american"]);
        assert_eq!(texts(comments, Language::EnglishGb), ["all", "other"]);
        assert_eq!(problem(comments), None);
        // The report of such a file is made from the file as the user wrote it
        assert_eq!(problem(commas), None);
        assert!(problem(broken).is_some_and(|said| said.ends_with("3 of 4 entries read")));
        // Nothing that can be read stays what it was, for the dictionary to refuse
        let nothing = r#"no json, though it says "languages""#;
        assert_eq!(for_language(nothing.to_owned(), Language::EnglishGb), nothing);
    }

    /// A file an editor saved in a Windows code page (I-114): the entries in
    /// ASCII are read, one with a letter that is not costs itself alone, and
    /// a letter in a comment costs nothing.
    #[test]
    fn a_file_that_is_not_utf_8_keeps_the_entries_that_are() {
        // Windows-1250: Č is C8, č is E8, ž is 9E
        let mut file = br#"{"entries": [
            {"grapheme": "Google", "phoneme": "Gugl", "comment": "tra"#
            .to_vec();
        file.push(0x9E);
        file.extend_from_slice(b"ilica\"},\n{\"grapheme\": \"");
        file.push(0xC8);
        file.extend_from_slice(b"akovec\", \"phoneme\": \"Cakovec\"},\n{\"grapheme\": \"Zoom\", \"phoneme\": \"Zum ");
        file.push(0xE8);
        file.extend_from_slice(b"\"},\n{\"grapheme\": \"Teams\", \"phoneme\": \"Tims\"}\n]}");
        let json = decode(&file);
        assert_eq!(read(&json), ["Google", "Teams"]);
        assert_eq!(problem(&json).as_deref(), Some("not UTF-8 at line 2; 2 of 4 entries read"));
        let mut dictionary = PronunciationDictionary::default();
        assert!(dictionary.load(&json));
        assert_eq!(dictionary.apply("Google Zoom Teams"), "Gugl Zoom Tims");

        // Short of JSON as well: both are named, with one count
        let json = json.replacen("},", "}", 1);
        assert_eq!(read(&json), ["Google", "Teams"]);
        let said = problem(&json).expect("a problem");
        assert!(said.starts_with("not UTF-8 at line 2; expected") && said.ends_with("; 2 of 4 entries read"), "{said}");

        // UTF-16, Notepad's "Unicode": not read, and not without a word
        let utf16: Vec<u8> = "\u{FEFF}{\"entries\": []}".encode_utf16().flat_map(u16::to_le_bytes).collect();
        assert!(problem(&decode(&utf16)).is_some_and(|said| said.starts_with("not UTF-8 at line 1; ")));
        // UTF-8 is what it was, with its replacement character
        assert_eq!(decode("\u{FEFF}č \u{FFFD}".as_bytes()), "č \u{FFFD}");
        assert_eq!(problem(r#"{"entries": [{"character": "\uFFFD", "pronunciation": "zamjenski znak"}]}"#), None);
    }

    /// A dictionary may hold comments (I-65): an entry the user commented
    /// out is none, and the file is read whole, without a word. Until
    /// 2026-12-15 a comment made the file one that is read entry by entry,
    /// and the commented-out entry was read as one of them.
    #[test]
    fn comments_are_read_as_comments() {
        let json = r#"{
            // My dictionary
            "version": "1.0", /* a note
               over two lines */
            "entries": [
                {"grapheme": "a", "phoneme": "b"},   // one note
                // {"grapheme": "Biokovo", "phoneme": "Bijokovo"},
                /* {"grapheme": "Velebit", "phoneme": "Velebitu"}, */
                {
                    "grapheme": "http://x",  // the address
                    "phoneme": "/* no comment */",
                },
            ]
        }"#;
        assert_eq!(read(json), ["a", "http://x"]);
        assert_eq!(problem(json), None);
        assert_eq!(parse(json).0[1]["phoneme"], "/* no comment */");
        let mut dictionary = PronunciationDictionary::default();
        assert!(dictionary.load(json));
        assert_eq!((dictionary.len(), dictionary.apply("a Biokovo Velebit")), (2, "b Biokovo Velebit".to_owned()));
        assert_eq!(entry_texts(json).len(), 2);

        // In a file that is not JSON in another way too, and there the
        // report names the line of the file
        let json = r#"{"entries": [
            {"grapheme": "a", "phoneme": "b"}, // č {"grapheme": "x", "phoneme": "y"}
            // {"grapheme": "Biokovo", "phoneme": "Bijokovo"},
            {"grapheme": "c" "phoneme": "d"},
            {"grapheme": "e", /* why */ "phoneme": "f"}
        ]}"#;
        assert_eq!(read(json), ["a", "e"]);
        let said = problem(json).expect("a problem");
        assert!(said.contains(" at line 4 column ") && said.ends_with("2 of 3 entries read"), "{said}");

        // After an entry without its closing brace, whose text is searched
        // for the next entry
        let json = r#"{"entries": [
            {"grapheme": "a", "phoneme": "b",
            // {"grapheme": "Biokovo", "phoneme": "Bijokovo"},
            /* {"grapheme": "Velebit", "phoneme": "Velebitu"}, */
            {"grapheme": "c", "phoneme": "d"}]}"#;
        assert_eq!(read(json), ["c"]);
        assert!(problem(json).is_some_and(|said| said.ends_with("1 of 2 entries read")));

        // A comment that never ends takes the rest of the file
        assert_eq!(
            read(r#"{"entries": [{"grapheme": "a", "phoneme": "b"}, /* {"grapheme": "c", "phoneme": "d"}]}"#),
            ["a"]
        );

        // Blanked byte for byte, the line breaks kept: an error after a
        // comment is where the file has it
        let blanked = without_comments("a // č {\nb /* x\ny */ c \"// no\" d /");
        assert_eq!(blanked, "a        \nb     \n     c \"// no\" d /");
    }

    /// The entries as an editor lists them: those the engine finds, one
    /// without its closing brace too, each without its comments.
    #[test]
    fn an_editor_gets_the_entries_the_engine_finds() {
        let json = "\u{FEFF}{\"entries\": [\n{\"grapheme\": \"}\", // \"phoneme\": \"old\"\n\"phoneme\": \"new\"},\n\
                    // {\"grapheme\": \"out\"},\n{\"grapheme\": \"a\", \"phoneme\": \"b\",\n{\"grapheme\": \"c\"}]}";
        let texts = entry_texts(json);
        assert_eq!(texts.len(), 3, "{texts:?}");
        assert!(texts[0].starts_with("{\"grapheme\": \"}\",") && texts[0].ends_with("\"phoneme\": \"new\"}"));
        assert!(!texts[0].contains("old"));
        assert_eq!(texts[1], "{\"grapheme\": \"a\", \"phoneme\": \"b\",\n");
        assert_eq!(texts[2], "{\"grapheme\": \"c\"}");
        assert!(entry_texts("no json").is_empty());
    }

    /// A missing quote or brace costs its entry and not the entries after
    /// it (I-64): until 2026-12-15 every one of them was lost, and the count
    /// left them out ("1 of 1 entries read").
    #[test]
    fn a_slip_in_one_entry_costs_that_entry_alone() {
        fn check(json: &str, kept: &[&str], count: &str) {
            assert_eq!(read(json), kept, "{json}");
            let said = problem(json).expect("a problem");
            assert!(said.ends_with(&format!("{count} entries read")), "{said}: {json}");
        }

        // No closing quote in the second of three entries: on one line, ...
        check(
            r#"{"entries": [{"grapheme": "a", "phoneme": "b"}, {"grapheme": "c, "phoneme": "d"}, {"grapheme": "e", "phoneme": "f"}]}"#,
            &["a", "e"],
            "2 of 3",
        );
        // ... an entry a line, ...
        check(
            r#"{"entries": [
                {"grapheme": "a", "phoneme": "b"},
                {"grapheme": "c, "phoneme": "d"},
                {"grapheme": "e", "phoneme": "f"}
            ]}"#,
            &["a", "e"],
            "2 of 3",
        );
        // ... as the dictionary editors write a file, ...
        let written = "{\n    \"version\": \"1.0\",\n    \"entries\": [\n        {\n            \"grapheme\": \"a\",\n            \
                       \"phoneme\": \"b\"\n        },\n        {\n            \"grapheme\": \"c,\n            \
                       \"phoneme\": \"d\"\n        },\n        {\n            \"grapheme\": \"e\",\n            \
                       \"phoneme\": \"f\"\n        }\n    ]\n}\n";
        check(written, &["a", "e"], "2 of 3");
        // ... and with other entries after it on its line
        check(
            r#"{"entries": [
                {"grapheme": "a", "phoneme": "b"}, {"grapheme": "c, "phoneme": "d"}, {"grapheme": "e", "phoneme": "f"},
                {"grapheme": "g", "phoneme": "h"}
            ]}"#,
            &["a", "e", "g"],
            "3 of 4",
        );
        // No opening quote; a quote inside a text that is not escaped
        check(
            r#"{"entries": [
                {"grapheme": a", "phoneme": "b"},
                {"grapheme": "c", "phoneme": "5" disk"},
                {"grapheme": "e", "phoneme": "say "f" now"},
                {"grapheme": "g", "phoneme": "h"}
            ]}"#,
            &["g"],
            "1 of 4",
        );

        // No closing brace: of the first entry, of one in the middle, of the last
        check(
            r#"{"entries": [
                {"grapheme": "a", "phoneme": "b",
                {"grapheme": "c", "phoneme": "d"},
                {"grapheme": "e", "phoneme": "f"}
            ]}"#,
            &["c", "e"],
            "2 of 3",
        );
        check(
            r#"{"entries": [{"grapheme": "a", "phoneme": "b"}, {"grapheme": "c", "phoneme": "d", {"grapheme": "e", "phoneme": "f"}]}"#,
            &["a", "e"],
            "2 of 3",
        );
        check(
            r#"{"entries": [
                {"grapheme": "a", "phoneme": "b"},
                {"grapheme": "c", "phoneme": "d"
            ]}"#,
            &["a"],
            "1 of 2",
        );
        // A brace too many, and no closing bracket, cost nothing
        check(
            r#"{"entries": [{"grapheme": "a", "phoneme": "b"}}, {"grapheme": "c", "phoneme": "d"}, } {"grapheme": "e", "phoneme": "f"}}"#,
            &["a", "c", "e"],
            "3 of 3",
        );

        // A hundred entries after the slip are a hundred entries read
        let many: String = (0..100).map(|n| format!("{{\"grapheme\": \"w{n}\", \"phoneme\": \"x\"}},\n")).collect();
        let json = format!("{{\"entries\": [\n{{\"grapheme\": \"a, \"phoneme\": \"b\"}},\n{many}]}}");
        assert_eq!(read(&json).len(), 100);
        assert!(problem(&json).is_some_and(|said| said.ends_with("100 of 101 entries read")));
        let mut dictionary = PronunciationDictionary::default();
        assert!(dictionary.load(&json));
        assert_eq!((dictionary.len(), dictionary.apply("w0 a w99")), (100, "x a x".to_owned()));

        // A brace in a text does not begin an entry, also after a slip
        let json = r#"{"entries": [
            {"character": "{", "pronunciation": "lijeva vitica"},
            {"character": "a, "pronunciation": "b"},
            {"character": "{", "pronunciation": "lijeva"}, {"character": "}", "pronunciation": "desna"}
        ]}"#;
        check(json, &["{", "{", "}"], "3 of 4");

        // Nothing here takes more than linear time: every `{` is in a string
        // for the entry before it, to the end of a long line
        let hidden = format!("{{\"entries\": [{}", "{\"".repeat(200_000));
        assert!(read(&hidden).is_empty());
    }
}

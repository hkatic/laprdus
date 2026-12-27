//! The user's dictionaries as files: `user.json`, `spelling.json`,
//! `emoji.json` (replacement entries) and `accents.json` (the accent lexicon),
//! each for every language or for one (`user_sl.json`, `accents_hr.json`;
//! since 2026-12-01).
//!
//! The files are read leniently, key by key, not by a strict JSON parser: a
//! hand-edited file with a stray comma keeps its entries, and saving does not
//! throw them away. The entries themselves are found by the engine
//! (`laprdus::dictionary::entry_texts()`, since 2026-12-15, I-65), so the
//! editor lists the entries the engine reads: an entry that is commented out
//! is none, and a brace in an entry's text does not end it. Saving writes
//! the file anew, without the comments it had.
//!
//! The names of an entry's keys are the engine's too
//! (`laprdus::dictionary::Kind::entry_keys()`, I-70): a spelling entry may be
//! written with `character` and `pronunciation`, as the manual shows it, an
//! emoji entry with `emoji` and `text`. Saving writes `grapheme` and
//! `phoneme`, which the engine reads in every kind.

use laprdus::config::UserConfig;
use laprdus::dictionary::{self as engine, language_file};
use laprdus::language::Language;
use laprdus::text::frontend::UserLexicon;
use std::path::{Path, PathBuf};

/// The four dictionaries, in the order of the dialog's combo box.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Main,
    Spelling,
    Emoji,
    Accents,
}

impl Kind {
    pub const ALL: [Kind; 4] = [Kind::Main, Kind::Spelling, Kind::Emoji, Kind::Accents];

    /// The engine's name for the kind.
    fn engine(self) -> engine::Kind {
        match self {
            Kind::Main => engine::Kind::Pronunciation,
            Kind::Spelling => engine::Kind::Spelling,
            Kind::Emoji => engine::Kind::Emoji,
            Kind::Accents => engine::Kind::Accents,
        }
    }

    /// The file of the dictionary for every language (`None`) or for one.
    pub fn file_name(self, language: Option<Language>) -> String {
        language_file(self.engine().user_file(), language)
    }

    pub fn path(self, language: Option<Language>) -> Option<PathBuf> {
        UserConfig::new().path(&self.file_name(language))
    }
}

/// Language codes of an accent entry, in the order of the entry dialog's
/// combo box: "" is every language, then the engine's languages ("en" is
/// English in its three accents; an entry for one of them, "en_gb", is
/// written by hand and kept).
pub fn accent_languages() -> Vec<&'static str> {
    std::iter::once("").chain(Language::DICTIONARIES.map(Language::dictionary_code)).collect()
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    /// The text to match; in the accent lexicon the entry in its notation.
    pub grapheme: String,
    /// The replacement.
    pub phoneme: String,
    pub comment: String,
    pub case_sensitive: bool,
    pub whole_word: bool,
    /// Accent lexicon: a "verb" entry, not a "word".
    pub verb: bool,
    /// Accent lexicon: "hr", "sr", "bs", "sl", "pl" or "" (every language).
    pub language: String,
}

impl Default for Entry {
    fn default() -> Self {
        Self {
            grapheme: String::new(),
            phoneme: String::new(),
            comment: String::new(),
            case_sensitive: false,
            whole_word: true,
            verb: false,
            language: String::new(),
        }
    }
}

const SPACE: [char; 4] = [' ', '\t', '\n', '\r'];

/// The text from a key's value on: after a quoted name followed by a colon,
/// so that a value equal to the name ("comment": "word") is skipped.
fn value_of<'a>(json: &'a str, key: &str) -> Option<&'a str> {
    let quoted = format!("\"{key}\"");
    let mut rest = json;
    while let Some(found) = rest.find(&quoted) {
        rest = &rest[found + quoted.len()..];
        if let Some(value) = rest.trim_start_matches(SPACE).strip_prefix(':') {
            return Some(value.trim_start_matches(SPACE));
        }
    }
    None
}

/// The character of a JSON escape `\u` whose four hexadecimal digits come
/// next in `chars`, which is left after them; `None`, with `chars` as it
/// was, when they do not. A character outside the Basic Multilingual Plane
/// (an emoji) is written as two such escapes, a surrogate pair, and both
/// are taken; half of a pair alone is no character and reads as U+FFFD.
fn unicode_escape(chars: &mut std::str::Chars) -> Option<char> {
    fn unit(chars: &mut std::str::Chars) -> Option<u32> {
        let rest = chars.as_str();
        let digits = rest.get(..4).filter(|digits| digits.bytes().all(|digit| digit.is_ascii_hexdigit()))?;
        *chars = rest[4..].chars();
        u32::from_str_radix(digits, 16).ok()
    }
    let first = unit(chars)?;
    if (0xD800..0xDC00).contains(&first) {
        let mut after = chars.clone();
        if after.next() == Some('\\')
            && after.next() == Some('u')
            && let Some(second) = unit(&mut after).filter(|second| (0xDC00..0xE000).contains(second))
        {
            *chars = after;
            return char::from_u32(0x10000 + ((first - 0xD800) << 10) + (second - 0xDC00));
        }
    }
    Some(char::from_u32(first).unwrap_or(char::REPLACEMENT_CHARACTER))
}

/// A key's string value, or "" when it has none. The escapes are JSON's:
/// until 2026-12-15 the reader knew `\n`, `\t` and `\r` and took the
/// character after any other backslash, so a č written as its `\u` escape,
/// as programs that write JSON in ASCII alone write every letter outside it,
/// was listed as "u010d" and saved that way (I-71).
fn string_value(json: &str, key: &str) -> String {
    let Some(text) = value_of(json, key).and_then(|value| value.strip_prefix('"')) else { return String::new() };
    let mut out = String::new();
    let mut chars = text.chars();
    loop {
        match chars.next() {
            Some('"') => return out,
            Some('\\') => match chars.next() {
                Some('n') => out.push('\n'),
                Some('t') => out.push('\t'),
                Some('r') => out.push('\r'),
                Some('b') => out.push('\u{8}'),
                Some('f') => out.push('\u{c}'),
                // Without its four digits the escape is read as it always was
                Some('u') => out.push(unicode_escape(&mut chars).unwrap_or('u')),
                Some(other) => out.push(other),
                None => return String::new(),
            },
            Some(other) => out.push(other),
            None => return String::new(), // no closing quote
        }
    }
}

fn bool_value(json: &str, key: &str, default: bool) -> bool {
    match value_of(json, key) {
        Some(value) if value.starts_with("true") => true,
        Some(value) if value.starts_with("false") => false,
        _ => default,
    }
}

/// The JSON text of every object of the "entries" array, as the engine finds
/// them: without the comments, and the entries after a slip in one of them.
/// Until 2026-12-15 a counter of braces found them here, which took a
/// commented-out entry for an entry (saving then wrote it back as one), cut
/// an entry at a `}` in its text and read nothing after an entry without its
/// closing brace.
fn objects(json: &str) -> Vec<String> {
    engine::entry_texts(json)
}

/// The first of `keys` that holds a text in an entry, as the engine takes it
/// (`text()` of `laprdus::dictionary`); "" when none does.
fn first_value(object: &str, keys: &[&str]) -> String {
    keys.iter().map(|key| string_value(object, key)).find(|text| !text.is_empty()).unwrap_or_default()
}

/// Reads a dictionary's content. Replacement entries without a text to match
/// are dropped; the text to match and its replacement are read under the
/// names the engine reads them under (`Kind::entry_keys()`: until 2026-12-15
/// under `grapheme` and `phoneme` alone, so a spelling dictionary written
/// with `character` and `pronunciation`, which the engine applied, was
/// listed empty and saved empty, I-70). An accent entry is `{ "word": .. }`
/// or `{ "verb": .. }` with an optional "language" and "comment"; a
/// hand-written one with both keys, which the engine rejects, is listed as a
/// word and a verb, so that saving keeps both halves (as two entries the
/// engine accepts).
pub fn parse(kind: Kind, json: &str) -> Vec<Entry> {
    let mut entries = Vec::new();
    for object in objects(json) {
        let object = object.as_str();
        let comment = string_value(object, "comment");
        if kind == Kind::Accents {
            let language = string_value(object, "language");
            for (key, verb) in [("word", false), ("verb", true)] {
                let grapheme = string_value(object, key);
                if !grapheme.is_empty() {
                    let (language, comment) = (language.clone(), comment.clone());
                    entries.push(Entry { grapheme, verb, language, comment, ..Entry::default() });
                }
            }
        } else {
            let (matched, replacements) = kind.engine().entry_keys();
            let grapheme = first_value(object, matched);
            if !grapheme.is_empty() {
                entries.push(Entry {
                    grapheme,
                    phoneme: first_value(object, replacements),
                    comment,
                    case_sensitive: bool_value(object, "caseSensitive", false),
                    whole_word: bool_value(object, "wholeWord", true),
                    ..Entry::default()
                });
            }
        }
    }
    entries
}

fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 10);
    for c in text.chars() {
        match c {
            '"' => out += "\\\"",
            '\\' => out += "\\\\",
            '\n' => out += "\\n",
            '\r' => out += "\\r",
            '\t' => out += "\\t",
            // JSON has no other control character as itself
            other if other < ' ' => out += &format!("\\u{:04x}", other as u32),
            other => out.push(other),
        }
    }
    out
}

/// One accent lexicon entry as a JSON object (also what the engine's parser checks).
fn accent_json(entry: &Entry, indent: &str) -> String {
    let key = if entry.verb { "verb" } else { "word" };
    let mut json = format!("{indent}{{\n{indent}    \"{key}\": \"{}\"", escape(&entry.grapheme));
    for (key, value) in [("language", &entry.language), ("comment", &entry.comment)] {
        if !value.is_empty() {
            json += &format!(",\n{indent}    \"{key}\": \"{}\"", escape(value));
        }
    }
    json + &format!("\n{indent}}}")
}

fn replacement_json(entry: &Entry) -> String {
    let mut json = format!(
        "        {{\n            \"grapheme\": \"{}\",\n            \"phoneme\": \"{}\",\n            \
         \"caseSensitive\": {},\n            \"wholeWord\": {}",
        escape(&entry.grapheme),
        escape(&entry.phoneme),
        entry.case_sensitive,
        entry.whole_word
    );
    if !entry.comment.is_empty() {
        json += &format!(",\n            \"comment\": \"{}\"", escape(&entry.comment));
    }
    json + "\n        }"
}

/// A dictionary's file content.
pub fn generate(kind: Kind, entries: &[Entry]) -> String {
    let objects: Vec<String> = entries
        .iter()
        .map(|entry| if kind == Kind::Accents { accent_json(entry, "        ") } else { replacement_json(entry) })
        .collect();
    let mut json = String::from("{\n    \"version\": \"1.0\",\n    \"entries\": [\n");
    json += &objects.join(",\n");
    if !objects.is_empty() {
        json.push('\n');
    }
    json + "    ]\n}\n"
}

/// What the engine's own parser finds wrong with an accent entry, so that a
/// typo is caught in the editor and not silently skipped at load time.
pub fn accent_error(entry: &Entry) -> Option<String> {
    let (_, report) = UserLexicon::parse(&format!("{{\"entries\":[{}]}}", accent_json(entry, "")));
    (report.rejected > 0).then_some(report.first_error)
}

/// A dictionary file's text, empty when there is no file yet; `None` for a
/// file whose text is not known: another program holds it, or it is not UTF-8
/// (a Windows code page, or UTF-16, whose letters come with zero bytes).
///
/// Until 2026-12-25 (ISSUES.md I-136) the editor listed such a file with a
/// replacement character for every č, ć, đ, š and ž, or empty, and saving any
/// change wrote that over what the user had.
fn read_text(path: &Path) -> Option<String> {
    let content = match std::fs::read(path) {
        Ok(content) => content,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Some(String::new()),
        Err(_) => return None,
    };
    String::from_utf8(content).ok().filter(|text| !text.contains('\0'))
}

/// A dictionary's entries, for every language (`None`) or for one; `None`
/// when its file cannot be read ([`read_text`]), and must not be written then.
pub fn load(kind: Kind, language: Option<Language>) -> Option<Vec<Entry>> {
    let text = kind.path(language).map_or(Some(String::new()), |path| read_text(&path))?;
    Some(parse(kind, &text))
}

/// Writes a dictionary; false when the file could not be written, or is one
/// that cannot be read.
pub fn save(kind: Kind, language: Option<Language>, entries: &[Entry]) -> bool {
    let Some(path) = kind.path(language).filter(|path| read_text(path).is_some()) else { return false };
    if let Some(directory) = path.parent() {
        let _ = std::fs::create_dir_all(directory);
    }
    laprdus::config::write_file(&path, &generate(kind, entries)).is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(grapheme: &str, phoneme: &str) -> Entry {
        Entry { grapheme: grapheme.into(), phoneme: phoneme.into(), ..Entry::default() }
    }

    #[test]
    fn a_replacement_dictionary_is_written_as_before() {
        let entries = [
            entry("Facebook", "Fejzbuk"),
            Entry {
                comment: "a \"quote\"\tand\\".into(), case_sensitive: true, whole_word: false, ..entry("č", "če")
            },
        ];
        let json = generate(Kind::Main, &entries);
        assert_eq!(
            json,
            "{\n    \"version\": \"1.0\",\n    \"entries\": [\n        {\n            \"grapheme\": \"Facebook\",\n            \
             \"phoneme\": \"Fejzbuk\",\n            \"caseSensitive\": false,\n            \"wholeWord\": true\n        },\n        \
             {\n            \"grapheme\": \"č\",\n            \"phoneme\": \"če\",\n            \"caseSensitive\": true,\n            \
             \"wholeWord\": false,\n            \"comment\": \"a \\\"quote\\\"\\tand\\\\\"\n        }\n    ]\n}\n"
        );
        assert_eq!(parse(Kind::Main, &json), entries);
        assert_eq!(generate(Kind::Main, &[]), "{\n    \"version\": \"1.0\",\n    \"entries\": [\n    ]\n}\n");
        assert_eq!(parse(Kind::Main, &generate(Kind::Main, &[])), []);
    }

    /// A file that is not UTF-8 or cannot be opened is told from one that is
    /// not there, so that the editor does not write over it (I-136).
    #[test]
    fn a_file_that_is_not_utf_8_is_not_taken_for_an_empty_one() {
        let directory = std::env::temp_dir().join(format!("laprdus-dictionary-{}", std::process::id()));
        std::fs::create_dir_all(&directory).unwrap();
        let path = directory.join("user.json");
        let read = |content: &[u8]| {
            std::fs::write(&path, content).unwrap();
            read_text(&path)
        };
        let json = r#"{"entries": [{"grapheme": "čaj", "phoneme": "šalica"}]}"#;
        assert_eq!(read(json.as_bytes()).map(|text| parse(Kind::Main, &text)), Some(vec![entry("čaj", "šalica")]));
        // With the byte order mark Notepad may write
        let marked = format!("\u{FEFF}{json}");
        assert_eq!(read(marked.as_bytes()).map(|text| parse(Kind::Main, &text)), Some(vec![entry("čaj", "šalica")]));
        // Windows-1250: č is 0xE8, š is 0x9A
        assert_eq!(read(b"{\"entries\": [{\"grapheme\": \"\xE8aj\", \"phoneme\": \"\x9Aalica\"}]}"), None);
        // UTF-16, with its byte order mark and without
        let utf_16 = |text: &str| text.encode_utf16().flat_map(u16::to_le_bytes).collect::<Vec<u8>>();
        assert_eq!(read(&utf_16(&marked)), None);
        assert_eq!(read(&utf_16(r#"{"entries": []}"#)), None);
        assert_eq!(read_text(&directory), None); // it is there, and cannot be read
        std::fs::remove_file(&path).unwrap();
        assert_eq!(read_text(&path).as_deref(), Some("")); // no dictionary yet
        std::fs::remove_dir(&directory).unwrap();
    }

    #[test]
    fn a_hand_edited_file_keeps_its_entries() {
        let json = r#"{ "entries" : [ { "comment": "grapheme", "grapheme": "a", "phoneme": "b", },
                      { "phoneme": "no text to match" }, {"grapheme":"c","phoneme":"d","wholeWord":false,}, ] }"#;
        let entries = parse(Kind::Main, json);
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0], Entry { comment: "grapheme".into(), ..entry("a", "b") });
        assert_eq!(entries[1], Entry { whole_word: false, ..entry("c", "d") });
        assert_eq!(parse(Kind::Main, "not json"), []);
        assert_eq!(parse(Kind::Main, r#"{"entries": [{"grapheme": "unterminated"#), []);
    }

    /// The editor lists the entries the engine reads (I-65): an entry that
    /// is commented out is none, so that saving does not bring it back, a
    /// brace in a text does not end its entry, and a slip in one entry does
    /// not hide the entries after it.
    #[test]
    fn the_entries_are_those_the_engine_finds() {
        let json = r#"{
            "version": "1.0",
            "entries": [
                { "grapheme": "}", "phoneme": "desna vitica" },   // a note
                // { "grapheme": "Biokovo", "phoneme": "Bijokovo" },
                /* { "grapheme": "Velebit", "phoneme": "Velebitu" }, */
                {
                    "grapheme": "a",   // "phoneme": "old",
                    "phoneme": "b"
                },
                { "grapheme": "c", "phoneme": "d",
                { "grapheme": "e, "phoneme": "f" },
                { "grapheme": "g", "phoneme": "h" }
            ]
        }"#;
        let entries = parse(Kind::Main, json);
        let listed: Vec<(&str, &str)> = entries.iter().map(|e| (e.grapheme.as_str(), e.phoneme.as_str())).collect();
        // The entry with the missing quote is listed as it stands, to be mended
        assert_eq!(listed, [("}", "desna vitica"), ("a", "b"), ("c", "d"), ("e, ", "f"), ("g", "h")]);
        // Saved, the file is one the engine reads whole
        let saved = generate(Kind::Main, &entries);
        assert_eq!(parse(Kind::Main, &saved), entries);
        assert!(!saved.contains("Biokovo") && !saved.contains("//"));

        let accents = r#"{"entries": [
            // {"word": "balk'o:n*"},
            {"verb": "ur'e:d=i<p", "comment": "a } in the note"}
        ]}"#;
        let entries = parse(Kind::Accents, accents);
        assert_eq!(entries.len(), 1);
        assert_eq!(
            (entries[0].grapheme.as_str(), entries[0].verb, entries[0].comment.as_str()),
            ("ur'e:d=i<p", true, "a } in the note")
        );
    }

    /// A spelling or an emoji dictionary written with the kind's own keys,
    /// as the manual shows the spelling dictionary, is listed, and saved it
    /// is a file the engine reads with the same entries (I-70). Until
    /// 2026-12-15 the editor listed nothing of such a file and saved it
    /// with the entries added in the editor alone.
    #[test]
    fn the_keys_of_a_kind_are_those_the_engine_reads() {
        use laprdus::dictionary::emoji::EmojiDictionary;
        use laprdus::dictionary::spelling::SpellingDictionary;
        fn listed(entries: &[Entry]) -> Vec<(&str, &str)> {
            entries.iter().map(|entry| (entry.grapheme.as_str(), entry.phoneme.as_str())).collect()
        }

        let spelling = r##"{"version": "1.0", "entries": [
            { "character": ".", "pronunciation": "točka" },
            { "character": "@", "pronunciation": "at", "comment": "e-pošta" },
            { "grapheme": "#", "phoneme": "ljestve" },
            { "character": "", "grapheme": "+", "pronunciation": 5, "phoneme": "plus" },
            { "character": "x" },
            { "pronunciation": "nothing to match" }
        ]}"##;
        let entries = parse(Kind::Spelling, spelling);
        assert_eq!(listed(&entries), [(".", "točka"), ("@", "at"), ("#", "ljestve"), ("+", "plus"), ("x", "")]);
        assert_eq!(entries[1].comment, "e-pošta");
        let saved = generate(Kind::Spelling, &entries);
        assert_eq!(parse(Kind::Spelling, &saved), entries);
        let (mut written, mut read_back) = (SpellingDictionary::default(), SpellingDictionary::default());
        assert!(written.load(spelling) && read_back.load(&saved));
        for (character, name) in [(".", Some("točka")), ("@", Some("at")), ("#", Some("ljestve")), ("+", Some("plus"))]
        {
            assert_eq!((written.find(character), read_back.find(character)), (name, name), "{character}");
        }
        assert_eq!((written.len(), read_back.len()), (4, 4));

        let emoji = r#"{"entries": [{"emoji": "🐒", "text": "majmun"}, {"grapheme": "👍", "phoneme": "palac gore"}]}"#;
        let entries = parse(Kind::Emoji, emoji);
        assert_eq!(listed(&entries), [("🐒", "majmun"), ("👍", "palac gore")]);
        let saved = generate(Kind::Emoji, &entries);
        let (mut written, mut read_back) = (EmojiDictionary::default(), EmojiDictionary::default());
        assert!(written.load(emoji) && read_back.load(&saved));
        for sign in ["🐒", "👍"] {
            assert!(written.find(sign).is_some() && written.find(sign) == read_back.find(sign), "{sign}");
        }

        // A pronunciation dictionary has its two keys alone, as in the engine
        assert_eq!(listed(&parse(Kind::Main, spelling)), [("#", "ljestve"), ("+", "plus")]);
        assert_eq!(listed(&parse(Kind::Main, emoji)), [("👍", "palac gore")]);
        // In a spelling dictionary an emoji's keys are none, and the other way round
        assert_eq!(listed(&parse(Kind::Spelling, emoji)), [("👍", "palac gore")]);
        assert_eq!(listed(&parse(Kind::Emoji, spelling)), [("#", "ljestve"), ("+", "plus")]);
    }

    /// JSON's `\u` escapes are read (I-71): programs that write JSON in
    /// ASCII alone write every č and š that way, and an emoji as a pair of
    /// them. Until 2026-12-15 the editor listed such a č as "u010d" and
    /// saved it so. In the texts below an @ stands for the backslash.
    #[test]
    fn unicode_escapes_are_read() {
        use laprdus::dictionary::pronunciation::PronunciationDictionary;
        let json = r#"{"entries": [
            {"grapheme": "@u010dok", "phoneme": "@u010Cok i @u0161ok"},
            {"grapheme": "@ud83d@ude00", "phoneme": "smajli@u0107", "wholeWord": false, "comment": "a@/b @b@f@n"},
            {"grapheme": "@ud83d", "phoneme": "@u12", "comment": "@ude00@u0041@ud83dx"}
        ]}"#
        .replace('@', "\\");
        let entries = parse(Kind::Main, &json);
        assert_eq!((entries[0].grapheme.as_str(), entries[0].phoneme.as_str()), ("čok", "Čok i šok"));
        assert_eq!((entries[1].grapheme.as_str(), entries[1].phoneme.as_str()), ("😀", "smajlić"));
        assert_eq!(entries[1].comment, "a/b \u{8}\u{c}\n");
        // Half of a pair alone is no character; an escape without its four
        // digits is read as before
        assert_eq!((entries[2].grapheme.as_str(), entries[2].phoneme.as_str()), ("\u{FFFD}", "u12"));
        assert_eq!(entries[2].comment, "\u{FFFD}A\u{FFFD}x");
        // The engine reads the first two entries the same way
        let mut engine = PronunciationDictionary::default();
        assert!(engine.load(&json));
        assert_eq!(engine.apply("čok 😀"), "Čok i šok smajlić");

        // Saved, the file is JSON (no control character as itself) and reads
        // back as the same entries
        let saved = generate(Kind::Main, &entries);
        assert_eq!(parse(Kind::Main, &saved), entries);
        assert!(saved.contains(&"a/b @u0008@u000c@n".replace('@', "\\")), "{saved}");
        assert!(!saved.contains(['\u{8}', '\u{c}']));
        let mut engine = PronunciationDictionary::default();
        assert!(engine.load(&saved));
        assert_eq!(engine.apply("čok 😀"), "Čok i šok smajlić");
    }

    #[test]
    fn the_accent_lexicon_is_written_as_before() {
        let word = Entry { grapheme: "kontr'o:l*".into(), language: "hr".into(), ..Entry::default() };
        let verb = Entry { grapheme: "ur'e:d=i<p".into(), verb: true, comment: "urediti".into(), ..Entry::default() };
        let json = generate(Kind::Accents, &[word.clone(), verb.clone()]);
        assert_eq!(
            json,
            "{\n    \"version\": \"1.0\",\n    \"entries\": [\n        {\n            \"word\": \"kontr'o:l*\",\n            \
             \"language\": \"hr\"\n        },\n        {\n            \"verb\": \"ur'e:d=i<p\",\n            \
             \"comment\": \"urediti\"\n        }\n    ]\n}\n"
        );
        assert_eq!(parse(Kind::Accents, &json), [word.clone(), verb.clone()]);
        // Both keys in one object: a word and a verb
        let both = parse(Kind::Accents, r#"{"entries":[{"word":"a","verb":"b","language":"sl"}]}"#);
        assert_eq!(both.iter().map(|e| (e.grapheme.as_str(), e.verb)).collect::<Vec<_>>(), [("a", false), ("b", true)]);
    }

    #[test]
    fn every_dictionary_has_a_file_for_every_language_and_one_for_each() {
        assert_eq!(Kind::Main.file_name(None), "user.json");
        assert_eq!(Kind::Main.file_name(Some(Language::Slovenian)), "user_sl.json");
        assert_eq!(Kind::Spelling.file_name(Some(Language::Croatian)), "spelling_hr.json");
        assert_eq!(Kind::Emoji.file_name(Some(Language::Serbian)), "emoji_sr.json");
        assert_eq!(Kind::Accents.file_name(Some(Language::Bosnian)), "accents_bs.json");
        assert_eq!(Kind::Main.file_name(Some(Language::Polish)), "user_pl.json");
        assert_eq!(accent_languages(), ["", "hr", "sr", "bs", "sl", "pl", "es", "en"]);
        assert_eq!(Kind::Accents.file_name(Some(Language::EnglishGb)), "accents_en.json");
        // Every file the editor writes is one the engine reads
        let read = UserConfig::dictionary_files();
        for kind in Kind::ALL {
            for language in std::iter::once(None).chain(Language::ALL.map(Some)) {
                // (the three English accents name the same file)
                assert!(read.contains(&kind.file_name(language)), "{}", kind.file_name(language));
            }
        }
    }

    #[test]
    fn the_engine_checks_an_accent_entry() {
        let good = Entry { grapheme: "kontr'o:l*".into(), ..Entry::default() };
        assert_eq!(accent_error(&good), None);
        assert_eq!(accent_error(&Entry { grapheme: "ur'e:d=i<p".into(), verb: true, ..Entry::default() }), None);
        let unknown_language = Entry { language: "xx".into(), ..good.clone() };
        assert!(accent_error(&unknown_language).is_some_and(|reason| !reason.is_empty()));
        assert!(accent_error(&Entry { grapheme: "''".into(), ..Entry::default() }).is_some());
    }
}

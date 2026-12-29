//! Accent entries supplied by the user.

use super::letters::{chars, is_vowel_letter, to_lower};
use super::notation::{LexEntry, for_each_form, parse_lex_entry};
use super::tokenizer::is_control;
use crate::dictionary::{UNREADABLE, without_comments};
use crate::language::Language;
use crate::languages::{self, en, es, pl, sl};
use std::collections::HashMap;
use std::sync::Arc;

/// The user's accent lexicon.
///
/// The entries use the notation of the built-in lexicon and come from a JSON
/// file next to the user dictionaries:
///
/// ```text
///   { "version": "1.0", "entries": [
///       { "word": "kontr'o:l*", "comment": "kontróla, kontróle" },
///       { "word": "sign'a:l|a|u|om|e|i|ima" },
///       { "verb": "ur'e:d=i<p", "comment": "uréditi; see VERBS" },
///       { "verb": "dijel:i", "language": "hr" }
///   ] }
/// ```
///
/// "word" is a word, a stem ("*") or a paradigm ("|"); "verb" a whole stem
/// ("st'e:m=classes") or a root with a long ije ("root:classes[:prefixes]");
/// "language" ("hr", "sr", "bs", "sl", "pl", "es") limits an entry to one
/// language. A Slovenian "word" is written in the notation of
/// [`sl::lexicon::Lexicon`] (mésto, člôvek, p'əs, d'é:la*), a Polish one in
/// that of [`pl::lexicon::Lexicon`] (matem'atyka, mar-zn*, sinus=s-inus); an
/// entry without a language is used for Slovenian and Polish too when it
/// reads in their notation. A Spanish "word" is written in the notation of
/// [`es::lexicon::Lexicon`] (v'ideo), and only an entry that names Spanish is
/// Spanish.
///
/// Every entry is checked when the file is parsed, and a malformed one is
/// skipped and counted, so a typo can neither crash the engine nor silently
/// produce a word without stress. The lexicon is parsed once; synthesis
/// only looks entries up in hash maps and scans the user's verbs, so there
/// is no cost per utterance beyond that of the built-in tables.
#[derive(Debug, Default)]
pub struct UserLexicon {
    pub(crate) words: Vec<WordEntry>,
    pub(crate) verbs: Vec<VerbEntry>,
    /// The entries for Slovenian, in its notation.
    pub(crate) slovenian: sl::lexicon::Lexicon,
    /// The entries for Polish, in its notation.
    pub(crate) polish: pl::lexicon::Lexicon,
    /// The entries for Spanish, in its notation.
    pub(crate) spanish: es::lexicon::Lexicon,
    /// The entries for English: a word in small letters and how it is said,
    /// in the notation of `languages/en/dia.rs`, with the accents it is for
    /// (bits as in [`WordEntry::languages`]). The last entry of a word for an
    /// accent is used.
    pub(crate) english: HashMap<String, Vec<(u16, String)>>,
}

/// What [`UserLexicon::parse`] made of the file.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Report {
    /// Word forms accepted.
    pub words: usize,
    /// Verb entries accepted.
    pub verbs: usize,
    /// Entries skipped.
    pub rejected: usize,
    /// What was wrong with the first one.
    pub first_error: String,
}

impl Report {
    fn reject(&mut self, text: &str, why: &str) {
        self.rejected += 1;
        if self.first_error.is_empty() {
            self.first_error = format!("{}: {why}", text.replace(UNREADABLE, "\u{FFFD}"));
        }
    }
}

#[derive(Clone, Debug)]
pub(crate) struct WordEntry {
    pub plain: Vec<char>,
    pub entry: LexEntry,
    pub stem: bool,
    /// Bit per [`Language`], 0 = all.
    pub languages: u16,
}

#[derive(Clone, Debug)]
pub(crate) struct VerbEntry {
    /// The entry as written; each language that can use it reads it by its
    /// own verb rules.
    pub text: Vec<char>,
    pub languages: u16,
}

const _: () = assert!(Language::COUNT <= u16::BITS as usize);

/// The bit of a language in an entry's `languages`.
pub(crate) fn language_bit(language: Language) -> u16 {
    1 << language as u16
}

/// The languages a code in an entry names: a language's short code, or the
/// code of its dictionary files, which for English is the three accents
/// ("en"; "en_gb" is one of them). 0 for a code no language has.
fn languages_of(code: &str) -> u16 {
    Language::ALL
        .into_iter()
        .filter(|language| language.short_code() == code || language.dictionary_code() == code)
        .fold(0, |bits, language| bits | language_bit(language))
}

/// Every code an entry may name.
fn language_codes() -> String {
    let mut codes: Vec<&str> = Vec::new();
    for language in Language::ALL {
        for code in [language.dictionary_code(), language.short_code()] {
            if !codes.contains(&code) {
                codes.push(code);
            }
        }
    }
    codes.join(", ")
}

/// An entry with x, q, w and y written as the front ends rewrite them before they look a
/// word up (`rewrite_foreign()` in `tokenizer.rs`): ks, k or kv, v, j or i; and control with
/// its k. Until 2026-12-29
/// an entry kept them, was accepted and never found: *wikiped/i:ja*, *xiaom/i*, Slovenian
/// *wikipédija* (ISSUES.md I-319).
fn respelled(marked: &[char]) -> Vec<char> {
    // (Wikiped/i:ja, as the name is written; the parsers take capitals too)
    let marked = &marked
        .iter()
        .map(|&c| if matches!(c, 'X' | 'Q' | 'W' | 'Y') { to_lower(c) } else { c })
        .collect::<Vec<_>>()[..];
    // (c'ontrol, whose c is k)
    let letters: Vec<char> =
        marked.iter().take_while(|&&c| c != '|').filter(|c| c.is_alphabetic()).map(|&c| to_lower(c)).collect();
    if is_control(&letters) {
        return marked.iter().map(|&c| if matches!(c, 'c' | 'C') { 'k' } else { c }).collect();
    }
    if !marked.iter().any(|c| matches!(c, 'x' | 'q' | 'w' | 'y')) {
        return marked.to_vec();
    }
    let mut out = Vec::with_capacity(marked.len() + 2);
    // The letter next to `at` on either side, past the marks of the notation
    let vowel_near = |at: usize, forward: bool| {
        let mut letters: Box<dyn Iterator<Item = &char>> =
            if forward { Box::new(marked[at + 1..].iter()) } else { Box::new(marked[..at].iter().rev()) };
        let near = letters.find(|c| c.is_alphabetic() || matches!(c, '|' | ' ')).copied();
        // (é, ô of the Slovenian notation)
        near.is_some_and(|c| is_vowel_letter(c) || "áàâéèêíìîóòôúùûə".contains(c))
    };
    let mut at = 0;
    while at < marked.len() {
        match marked[at] {
            'x' => out.extend(['k', 's']),
            'q' => {
                out.push('k');
                if marked.get(at + 1) == Some(&'u') && vowel_near(at + 1, true) {
                    out.push('v');
                    at += 1;
                }
            }
            'w' => out.push('v'),
            'y' => out.push(if vowel_near(at, false) || vowel_near(at, true) { 'j' } else { 'i' }),
            c => out.push(c),
        }
        at += 1;
    }
    out
}

impl UserLexicon {
    // Limits that keep a huge file from slowing every word down.
    pub const MAX_WORDS: usize = 20000;
    pub const MAX_VERBS: usize = 2000;

    /// Parses the JSON content. Never fails: bad entries are counted.
    pub fn parse(json: &str) -> (Arc<UserLexicon>, Report) {
        Self::parse_files(&[("accents.json", json, None)])
    }

    /// Parses the files of the lexicon: `(name, content, language)`, the file
    /// for every language first, then the files of single languages
    /// (`accents_sl.json`, 2026-12-01), whose entries are of that language
    /// without saying so; an entry of such a file that names another
    /// language is rejected. A language's own file wins over the file for
    /// every language: its words are taken last (the front ends keep the last
    /// of a spelling) and its verbs first (the first verb that fits a word is
    /// used). Never fails: bad entries are counted, and the reason for the
    /// first one names its file when that is a language's.
    pub fn parse_files(files: &[(&str, &str, Option<Language>)]) -> (Arc<UserLexicon>, Report) {
        let mut lexicon = UserLexicon::default();
        let mut report = Report::default();
        let mut verbs_by_file = Vec::new();
        for &(name, json, implied) in files {
            let before = report.first_error.is_empty();
            let mut verbs = Vec::new();
            Self::parse_into(&mut lexicon, &mut verbs, &mut report, json, implied);
            if before && !report.first_error.is_empty() && implied.is_some() {
                report.first_error = format!("{name}: {}", report.first_error);
            }
            verbs_by_file.push(verbs);
        }
        lexicon.verbs = verbs_by_file.into_iter().rev().flatten().collect();
        (Arc::new(lexicon), report)
    }

    fn parse_into(
        lexicon: &mut UserLexicon,
        verbs: &mut Vec<VerbEntry>,
        report: &mut Report,
        json: &str,
        implied: Option<Language>,
    ) {
        // An entry as the report shows it: its first 60 bytes
        let shown = |object: &[u8]| {
            if object.len() > 60 {
                format!("{}...", String::from_utf8_lossy(&object[..60]))
            } else {
                String::from_utf8_lossy(object).into_owned()
            }
        };
        for (object, closed) in json_entries(json.as_bytes()) {
            // An entry without its closing brace may end in the middle of a
            // word (a file cut short): it is counted, not read
            if !closed {
                report.reject(&shown(object), "no closing brace");
                continue;
            }
            // The entry's keys are looked for in its text without its
            // comments, as the dictionaries read theirs: a key that is
            // commented out is none. Until 2026-12-15 the first "word" of the
            // text was taken, inside a comment or not, so a form the user had
            // commented out was the one in use, and a commented-out "verb"
            // beside a "word" had the entry rejected for holding both (I-72).
            // What is rejected is still shown as it is written.
            let uncommented;
            let keys = if find_bytes(object, b"//", 0).or_else(|| find_bytes(object, b"/*", 0)).is_some() {
                uncommented = without_comments(&String::from_utf8_lossy(object));
                uncommented.as_bytes()
            } else {
                object
            };
            let mut language = json_string(keys, "language");
            if let Some(implied) = implied {
                let file = languages_of(implied.dictionary_code());
                if language.is_empty() {
                    language = implied.dictionary_code().to_owned();
                } else if languages_of(&language) == 0 || languages_of(&language) & !file != 0 {
                    report.reject(
                        &language,
                        &format!("an entry for another language in the file of {}", implied.dictionary_code()),
                    );
                    continue;
                }
            }
            let languages = if language.is_empty() {
                0
            } else if languages_of(&language) != 0 {
                languages_of(&language)
            } else {
                report.reject(&language, &format!("unknown language ({})", language_codes()));
                continue;
            };
            let word = json_string(keys, "word");
            let verb = json_string(keys, "verb");
            if let Some(text) = [&word, &verb].into_iter().find(|text| text.contains(UNREADABLE)) {
                report.reject(text, "a character that is not UTF-8");
                continue;
            }
            if !word.is_empty() && !verb.is_empty() {
                report.reject(&word, "both word and verb");
                continue;
            }

            // An English entry is a word and how it is said: "tomato=t@m'Ato"
            if languages != 0 && languages & !languages_of("en") == 0 {
                if word.is_empty() {
                    report.reject(&verb, "English has word entries only");
                    continue;
                }
                match en::user_entry(&word) {
                    Err(why) => report.reject(&word, why),
                    Ok(_) if lexicon.english.len() >= Self::MAX_WORDS => report.reject(&word, "too many words"),
                    Ok((spelling, form)) => {
                        lexicon.english.entry(spelling).or_default().push((languages, form));
                        report.words += 1;
                    }
                }
                continue;
            }

            // A Slovenian entry is in the notation of its own lexicon
            if language == "sl" {
                if word.is_empty() {
                    report.reject(&verb, "Slovenian has word entries only");
                    continue;
                }
                let marked = respelled(&chars(&word));
                if !marked.contains(&'|')
                    && let Err(why) = sl::lexicon::Lexicon::parse(&marked)
                {
                    report.reject(&word, why);
                } else if lexicon.slovenian.add(&marked) {
                    report.words += 1;
                } else {
                    report.reject(&word, "malformed form list");
                }
                continue;
            }

            // A Polish entry likewise
            if language == "pl" {
                if word.is_empty() {
                    report.reject(&verb, "Polish has word entries only");
                    continue;
                }
                match pl::lexicon::Lexicon::parse(&chars(&word)) {
                    Err(why) => report.reject(&word, why),
                    Ok(_) => {
                        lexicon.polish.add(&chars(&word));
                        report.words += 1;
                    }
                }
                continue;
            }

            // So is a Spanish one
            if language == "es" {
                if word.is_empty() {
                    report.reject(&verb, "Spanish has word entries only");
                } else if lexicon.spanish.len() >= Self::MAX_WORDS {
                    report.reject(&word, "too many words");
                } else {
                    match lexicon.spanish.add(&word) {
                        Ok(()) => report.words += 1,
                        Err(why) => report.reject(&word, why),
                    }
                }
                continue;
            }

            if !word.is_empty() {
                let marked = respelled(&chars(&word));
                if language.is_empty() {
                    // Without a language the entry counts for Slovenian and
                    // Polish too when it reads in their notation
                    // (kontr'o:l*: stress and length)
                    lexicon.slovenian.add(&marked);
                    // (w and y are letters of the Polish alphabet: as it is written)
                    lexicon.polish.add(&chars(&word));
                }
                let mut forms: Vec<WordEntry> = Vec::new();
                let mut failed: Option<&'static str> = None;
                for_each_form(&marked, |form| {
                    if failed.is_none() {
                        match parse_lex_entry(form) {
                            Ok(parsed) => forms.push(WordEntry {
                                plain: parsed.plain,
                                entry: parsed.entry,
                                stem: parsed.stem,
                                languages,
                            }),
                            Err(reason) => failed = Some(reason),
                        }
                    }
                });
                if let Some(reason) = failed {
                    report.reject(&word, reason);
                } else if lexicon.words.len() + forms.len() > Self::MAX_WORDS {
                    report.reject(&word, "too many words");
                } else {
                    report.words += forms.len();
                    lexicon.words.extend(forms);
                }
            } else if !verb.is_empty() {
                // A verb entry is good when a language it is for can use it;
                // otherwise the first of them says what is wrong with it
                let text = respelled(&chars(&verb));
                let mut checks = Language::ALL
                    .into_iter()
                    .filter(|&language| languages == 0 || languages & language_bit(language) != 0)
                    .map(|language| languages::rules(language).check_verb_entry(&text));
                let first = checks.next().unwrap_or(Err("no language for the entry"));
                match first.or_else(|why| if checks.any(|check| check.is_ok()) { Ok(()) } else { Err(why) }) {
                    Err(why) => report.reject(&verb, why),
                    Ok(()) if report.verbs >= Self::MAX_VERBS => report.reject(&verb, "too many verbs"),
                    Ok(()) => {
                        verbs.push(VerbEntry { text, languages });
                        report.verbs += 1;
                    }
                }
            } else {
                report.reject(&shown(object), "neither word nor verb");
            }
        }
    }

    pub fn is_empty(&self) -> bool {
        self.words.is_empty()
            && self.verbs.is_empty()
            && self.slovenian.is_empty()
            && self.polish.is_empty()
            && self.spanish.is_empty()
            && self.english.is_empty()
    }
}

// ---- A small reader for the user lexicon's JSON ----
//
// It takes what a strict parser refuses (a comma after the last entry, a
// stray character between two entries), so one slip in a file written by
// hand loses one entry and not the whole lexicon.

const fn is_json_space(b: u8) -> bool {
    matches!(b, b' ' | b'\t' | b'\n' | b'\r')
}

fn find_bytes(text: &[u8], needle: &[u8], from: usize) -> Option<usize> {
    text.get(from..)?.windows(needle.len()).position(|window| window == needle).map(|at| at + from)
}

/// The string value of "key" in one JSON object, unescaped; empty if absent.
fn json_string(object: &[u8], key: &str) -> String {
    let needle = format!("\"{key}\"");
    let skip_space = |mut at: usize| {
        while object.get(at).copied().is_some_and(is_json_space) {
            at += 1;
        }
        at
    };
    let mut pos = 0;
    while let Some(found) = find_bytes(object, needle.as_bytes(), pos) {
        let after = skip_space(found + needle.len());
        if object.get(after) != Some(&b':') {
            pos = after;
            continue;
        }
        let after = skip_space(after + 1);
        if object.get(after) != Some(&b'"') {
            return String::new();
        }
        let mut value: Vec<u8> = Vec::new();
        let mut i = after + 1;
        while let Some(&c) = object.get(i) {
            match (c, object.get(i + 1)) {
                (b'"', _) => break,
                (b'\\', Some(&escape)) => {
                    i += 1;
                    match escape {
                        b'n' => value.push(b'\n'),
                        b't' => value.push(b'\t'),
                        b'r' => value.push(b'\r'),
                        b'u' => {
                            // \uXXXX: only the Basic Multilingual Plane, which
                            // holds every letter and mark an entry can use.
                            let code = object
                                .get(i + 1..i + 5)
                                .filter(|_| i + 4 < object.len())
                                .and_then(|hex| std::str::from_utf8(hex).ok())
                                .filter(|hex| hex.bytes().all(|h| h.is_ascii_hexdigit()))
                                .and_then(|hex| u32::from_str_radix(hex, 16).ok());
                            let Some(code) = code else { break };
                            i += 4;
                            // Half of a surrogate pair is no character: U+FFFD
                            let c = char::from_u32(code).unwrap_or(char::REPLACEMENT_CHARACTER);
                            value.extend_from_slice(c.encode_utf8(&mut [0; 4]).as_bytes());
                        }
                        other => value.push(other),
                    }
                }
                _ => value.push(c),
            }
            i += 1;
        }
        return String::from_utf8_lossy(&value).into_owned();
    }
    String::new()
}

/// The objects of the "entries" array, each as its own text, and whether
/// its closing brace was found.
///
/// The files are written by hand, so one slip must cost one entry and not
/// every entry after it (until 2026-12-15 a missing quote or brace did: the
/// string and depth state never recovered). No entry of any dictionary holds
/// an object of its own, so the scan is flat:
///
/// - Outside a string a `{` opens an entry, and one still open then is given
///   up: it lacked its closing brace. A `}` closes the open entry; with none
///   open it is a stray one and is passed over. A `]` with no entry open
///   ends the array and the scan.
/// - A string ends at its closing quote, and at the end of its line: JSON
///   has no line break inside a string, so in a file that is JSON this never
///   acts, and in any other the quote that should have closed it is missing.
/// - A comment, `//` to the end of its line or `/* ... */`, is passed over
///   outside a string, so an entry the user commented out is none (I-65;
///   until 2026-12-15 it was read as an entry).
/// - At the end of the file an entry still open is given up.
///
/// An entry given up is returned too, marked as not closed, so that a caller
/// can count it. If its text holds another `{` outside the comments passed,
/// the entry ends there and the scan goes on from that `{`: a quote slip
/// hides the entries after it on the same line, and this finds them again.
pub(crate) fn json_entries(json: &[u8]) -> Vec<(&[u8], bool)> {
    let mut entries = Vec::new();
    let Some(array) = find_bytes(json, b"\"entries\"", 0).and_then(|at| find_bytes(json, b"[", at)) else {
        return entries;
    };
    // How much text may be read a second time after an entry is given up,
    // so that no file takes more than linear time
    let mut reread = json.len().saturating_mul(4);
    let mut open: Option<usize> = None;
    // The comments passed since the open entry began
    let mut comments: Vec<(usize, usize)> = Vec::new();
    let mut in_string = false;
    let mut i = array + 1;
    loop {
        let Some(&c) = json.get(i) else {
            // The end of the file
            let Some(start) = open.take() else { break };
            in_string = false;
            i = give_up(json, &mut entries, &mut reread, &comments, start, json.len());
            continue;
        };
        if in_string {
            match c {
                b'\\' => i += 1,
                b'"' | b'\n' | b'\r' => in_string = false,
                _ => {}
            }
        } else {
            match c {
                b'"' => in_string = true,
                b'{' => match open.take() {
                    // The scan comes back to a `{` with no entry open
                    Some(start) => {
                        i = give_up(json, &mut entries, &mut reread, &comments, start, i);
                        continue;
                    }
                    None => {
                        open = Some(i);
                        comments.clear();
                    }
                },
                b'/' if matches!(json.get(i + 1), Some(b'/' | b'*')) => {
                    let end = if json[i + 1] == b'/' {
                        json[i..].iter().position(|&c| c == b'\n' || c == b'\r').map_or(json.len(), |end| i + end)
                    } else {
                        find_bytes(json, b"*/", i + 2).map_or(json.len(), |end| end + 2)
                    };
                    if open.is_some() {
                        comments.push((i, end));
                    }
                    i = end;
                    continue;
                }
                b'}' => {
                    if let Some(start) = open.take() {
                        entries.push((&json[start..=i], true));
                    }
                }
                b']' if open.is_none() => break,
                _ => {}
            }
        }
        i += 1;
    }
    entries
}

/// Gives up the entry of [`json_entries`] that began at `start` and is not
/// closed by `end`, and returns where the scan goes on: at another `{` in
/// its text, where there is one outside the `comments` passed and `reread`
/// still allows going back, or at `end`.
fn give_up<'a>(
    json: &'a [u8],
    entries: &mut Vec<(&'a [u8], bool)>,
    reread: &mut usize,
    comments: &[(usize, usize)],
    start: usize,
    end: usize,
) -> usize {
    let mut from = start + 1;
    let inner = loop {
        let Some(found) = find_bytes(&json[..end], b"{", from) else { break None };
        // The comments are in the order of the text: the last that begins
        // before the `{` is the only one that can hold it
        let before = comments.partition_point(|&(begin, _)| begin <= found);
        match before.checked_sub(1).map(|last| comments[last].1) {
            Some(after) if found < after => from = after,
            _ => break Some(found),
        }
    };
    let end = match inner.filter(|&inner| end - inner <= *reread) {
        Some(inner) => {
            *reread -= end - inner;
            inner
        }
        None => end,
    };
    entries.push((&json[start..end], false));
    end
}

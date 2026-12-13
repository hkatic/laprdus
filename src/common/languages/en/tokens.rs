//! The words of an English clause as they are written, and the parts of a
//! token written in mixed case (BVIAccessibility, XMLHttpRequest, iPhone).
//!
//! Case is kept until the token is taken apart: it is the only sign of where
//! the words of such a token begin. The order of what decides a reading:
//!
//! 1. the spelling mode of the host (the engine spells the text before this
//!    code sees it);
//! 2. the user's dictionaries, which have rewritten the text already, and the
//!    lexicon's entry for the whole token as it stands;
//! 3. the boundaries of case, digits and separators, each part read as the
//!    word the lexicon knows, or letter by letter;
//! 4. what is left is read as one word where it can be said, else by its
//!    letters.
//!
//! The parts of a token always join back to the token, character for
//! character: nothing is dropped, doubled or moved.

/// How a part of a token is read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Reading {
    /// As a word.
    Word,
    /// Letter by letter, by the names of the letters.
    Letters,
    /// Digits.
    Digits,
    /// The s of a plural after letters read by name (PDFs, IDs).
    Plural,
    /// What stands between the parts and is not said (_ - . /).
    Separator,
}

/// A part of a token.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Part<'a> {
    pub text: &'a str,
    pub reading: Reading,
}

/// Written in capitals these are said letter by letter, although a word is
/// spelled the same (US, IT) or the lexicon would say them as a word.
const INITIALISMS: &[&str] = &["ai", "am", "eu", "id", "it", "os", "pm", "uk", "un", "us"];

/// Abbreviations of computing that are said letter by letter in a token of
/// mixed case however they are written there (getApiKey, parseUrl), where
/// only the first letter is a capital.
const SPELLED_IN_MIXED_CASE: &[&str] = &[
    "api", "cli", "cpu", "css", "db", "dns", "gpu", "gui", "http", "https", "id", "io", "ip", "os", "sdk", "sql",
    "ssh", "ssl", "tcp", "tls", "ui", "uri", "url", "usb", "vpn", "xml",
];

/// The consonant letters a word of English may begin with.
const ONSETS: &[&str] = &[
    "b", "bl", "br", "c", "ch", "chl", "chr", "cl", "cr", "cz", "d", "dr", "dw", "f", "fl", "fr", "g", "gh", "gl",
    "gn", "gr", "gw", "h", "j", "k", "kh", "kl", "kn", "kr", "kw", "l", "ll", "m", "mn", "n", "p", "ph", "phl", "phr",
    "pl", "pn", "pr", "ps", "pt", "q", "r", "rh", "s", "sc", "sch", "schl", "schm", "schn", "schr", "schw", "scl",
    "scr", "sh", "shr", "sk", "skl", "skr", "sl", "sm", "sn", "sp", "sph", "spl", "spr", "sq", "st", "str", "sv", "sw",
    "t", "th", "thr", "thw", "tr", "ts", "tw", "v", "vl", "vr", "w", "wh", "wr", "x", "z", "zh", "zw",
];

fn base_char(c: char) -> char {
    super::words::base_letter(c).unwrap_or(c)
}

fn is_vowel_letter(c: char) -> bool {
    matches!(base_char(c), 'a' | 'e' | 'i' | 'o' | 'u' | 'y')
}

/// Whether letters in small writing can be said as a word of English: they
/// have a vowel, begin as an English word may, and hold no run of consonants
/// longer than four. Diacritics are folded before checking so loanwords
/// such as café, naïve and résumé are read as words, not spelled.
pub(super) fn pronounceable(word: &str) -> bool {
    let folded: String = word.chars().map(base_char).collect();
    if !folded.chars().any(is_vowel_letter) {
        return false;
    }
    // y is the consonant at the start of a word before a vowel (yes, you)
    let mut chars = folded.chars().peekable();
    let mut onset = String::new();
    while let Some(&c) = chars.peek() {
        let consonant_y = c == 'y' && onset.is_empty() && folded.chars().nth(1).is_some_and(is_vowel_letter);
        if is_vowel_letter(c) && !consonant_y || c == '\'' {
            break;
        }
        onset.push(c);
        chars.next();
    }
    let onset = onset.trim_start_matches('y');
    if !onset.is_empty() && !ONSETS.contains(&onset) {
        return false;
    }
    let mut run = 0;
    for c in folded.chars() {
        run = if is_vowel_letter(c) || c == '\'' { 0 } else { run + 1 };
        if run > 4 {
            return false;
        }
    }
    true
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Class {
    Letter,
    Digit,
    Other,
}

fn class(c: char) -> Class {
    if c.is_alphabetic() || c == '\'' || c == '\u{2019}' {
        Class::Letter
    } else if c.is_ascii_digit() {
        Class::Digit
    } else {
        Class::Other
    }
}

/// Where the words of a run of letters begin: before a capital after a small
/// letter (camelCase), and before the last capital of a run of capitals that
/// two or more small letters follow (XMLHttp: XML, Http). One small letter
/// after capitals is no word with the last of them: it stands alone (IPv6:
/// IP, v), and an s there is the plural of the capitals (PDFs).
fn case_boundaries(letters: &str) -> Vec<usize> {
    let chars: Vec<(usize, char)> = letters.char_indices().collect();
    let small_after = |k: usize| chars[k + 1..].iter().take_while(|&&(_, c)| c.is_lowercase()).count();
    let mut cuts = vec![0];
    for k in 1..chars.len() {
        let (at, c) = chars[k];
        let before = chars[k - 1].1;
        let cut = if c.is_uppercase() {
            before.is_lowercase() || before.is_uppercase() && small_after(k) >= 2
        } else {
            c.is_lowercase() && before.is_uppercase() && small_after(k) == 0 && k >= 2 && chars[k - 2].1.is_uppercase()
        };
        if cut {
            cuts.push(at);
        }
    }
    cuts.push(letters.len());
    cuts
}

/// How a piece of letters between two case boundaries is read. `known` says
/// whether the lexicon has a word, given in small letters; `mixed` whether
/// the piece is a part of a longer token.
fn reading_of(piece: &str, known: &dyn Fn(&str) -> bool, mixed: bool, caps_context: bool) -> Reading {
    let lower = piece.to_lowercase();
    let letters = piece.chars().filter(|c| c.is_alphabetic()).count();
    let capitals = piece.chars().filter(|c| c.is_uppercase()).count();
    let all_caps = letters >= 2 && capitals == letters;
    if letters == 1 {
        // i and a are words where they stand alone; a letter of a longer
        // token is a letter (xAxis, eBay)
        return if mixed || !matches!(lower.as_str(), "a" | "i") { Reading::Letters } else { Reading::Word };
    }
    if all_caps {
        // SAVE NOW, IT IS: capitals throughout are words where they can be
        if INITIALISMS.contains(&lower.as_str()) && !caps_context {
            return Reading::Letters;
        }
        // Capitals without a vowel letter are no word, whatever a dictionary
        // lists them as (XML, HTML, SQL, PDF)
        if !lower.chars().any(is_vowel_letter) {
            return Reading::Letters;
        }
        if known(&lower) {
            return Reading::Word;
        }
        return if letters >= 6 && pronounceable(&lower) { Reading::Word } else { Reading::Letters };
    }
    if mixed && SPELLED_IN_MIXED_CASE.contains(&lower.as_str()) {
        return Reading::Letters;
    }
    if known(&lower) || pronounceable(&lower) {
        return Reading::Word;
    }
    // A name of another language, written as a name (Hrvoje, Tbilisi,
    // Nkosi): it begins as no English word does and is a word all the same.
    // The letter-to-sound rules read it; small letters alone (mkdir, nvda)
    // stay letters.
    let name = !mixed && capitals == 1 && piece.chars().next().is_some_and(char::is_uppercase);
    if name && letters >= 4 && sayable_name(&lower) { Reading::Word } else { Reading::Letters }
}

/// Whether a name that does not begin as an English word can still be said:
/// a vowel letter in it, and no run of consonants longer than three.
fn sayable_name(word: &str) -> bool {
    let mut run = 0;
    for c in word.chars() {
        run = if is_vowel_letter(c) { 0 } else { run + 1 };
        if run > 3 {
            return false;
        }
    }
    word.chars().any(is_vowel_letter)
}

/// The parts of a token. `known` says whether the lexicon has a word, given
/// in small letters; `caps_context` that the words around the token are
/// written in capitals too (a heading, a button), so that capitals alone do
/// not make an abbreviation.
pub(super) fn split_token<'a>(token: &'a str, known: &dyn Fn(&str) -> bool, caps_context: bool) -> Vec<Part<'a>> {
    let mut parts = Vec::new();
    let mut runs: Vec<(usize, usize, Class)> = Vec::new();
    for (at, c) in token.char_indices() {
        let class = class(c);
        match runs.last_mut() {
            Some(run) if run.2 == class => run.1 = at + c.len_utf8(),
            _ => runs.push((at, at + c.len_utf8(), class)),
        }
    }
    let mixed = runs.len() > 1;
    for &(begin, end, class) in &runs {
        let text = &token[begin..end];
        match class {
            Class::Digit => parts.push(Part { text, reading: Reading::Digits }),
            Class::Other => parts.push(Part { text, reading: Reading::Separator }),
            Class::Letter => {
                let cuts = case_boundaries(text);
                let pieces = cuts.len() - 1;
                for pair in cuts.windows(2) {
                    let piece = &text[pair[0]..pair[1]];
                    let plural = piece == "s" && pair[0] > 0 && pieces > 1 && {
                        let before = text[..pair[0]].chars().next_back();
                        before.is_some_and(char::is_uppercase)
                    };
                    let reading = if plural {
                        Reading::Plural
                    } else {
                        reading_of(piece, known, mixed || pieces > 1, caps_context)
                    };
                    parts.push(Part { text: piece, reading });
                }
            }
        }
    }
    parts
}

#[cfg(test)]
mod tests {
    use super::*;

    const WORDS: &[&str] = &[
        "accessibility",
        "address",
        "bay",
        "camel",
        "case",
        "export",
        "header",
        "it",
        "mac",
        "nasa",
        "now",
        "parse",
        "parser",
        "phone",
        "reader",
        "request",
        "research",
        "save",
        "screen",
        "settings",
        "us",
        "viewer",
        "is",
    ];

    fn read(token: &str, caps_context: bool) -> String {
        let known = |word: &str| WORDS.contains(&word);
        let parts = split_token(token, &known, caps_context);
        // Nothing is dropped, doubled or moved
        assert_eq!(parts.iter().map(|part| part.text).collect::<String>(), token);
        parts
            .iter()
            .filter(|part| part.reading != Reading::Separator)
            .map(|part| match part.reading {
                Reading::Letters => {
                    part.text.chars().map(|c| c.to_uppercase().to_string()).collect::<Vec<_>>().join(" ")
                }
                Reading::Plural => "+s".to_string(),
                _ => part.text.to_lowercase(),
            })
            .collect::<Vec<_>>()
            .join(" ")
    }

    #[test]
    fn mixed_case_tokens_are_taken_apart_at_their_words() {
        for (token, expected) in [
            ("BVIAccessibility", "B V I accessibility"),
            ("bviAccessibility", "B V I accessibility"),
            ("camelCase", "camel case"),
            ("screenReaderSettings", "screen reader settings"),
            ("NVDASettings", "N V D A settings"),
            ("XMLHttpRequest", "X M L H T T P request"),
            ("screenReader", "screen reader"),
            ("ScreenReader", "screen reader"),
            ("PDFViewer", "P D F viewer"),
            ("exportPDF", "export P D F"),
            ("parseHTTPHeader", "parse H T T P header"),
            ("XMLHTTPRequest", "X M L H T T P request"),
            ("NASAResearch", "nasa research"),
            ("iPhone", "I phone"),
            ("macOS", "mac O S"),
            ("eBay", "E bay"),
            ("HTML5Parser", "H T M L 5 parser"),
            ("IPv6Address", "I P V 6 address"),
            ("NVDA_settings", "N V D A settings"),
            ("US", "U S"),
            ("us", "us"),
            ("IT", "I T"),
            ("it", "it"),
            ("PDFs", "P D F +s"),
            ("getUrlPath", "get U R L path"),
        ] {
            assert_eq!(read(token, false), expected, "{token}");
        }
        // Capitals throughout: words
        assert_eq!(read("SAVE", true), "save");
        assert_eq!(read("NOW", true), "now");
        assert_eq!(read("IT", true), "it");
        assert_eq!(read("US", true), "us");
    }

    /// Whatever the token, its parts join back to it.
    #[test]
    fn the_parts_of_a_token_join_back_to_it() {
        let known = |word: &str| word.len() % 2 == 0;
        let alphabet: Vec<char> = "aAbBzZ09_-.'éÉß/ sS".chars().collect();
        let mut state = 0x2545_F491_4F6C_DD1D_u64;
        for _ in 0..20_000 {
            let mut token = String::new();
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            let len = 1 + (state % 12) as usize;
            let mut bits = state;
            for _ in 0..len {
                token.push(alphabet[(bits % alphabet.len() as u64) as usize]);
                bits /= alphabet.len() as u64;
            }
            for caps in [false, true] {
                let parts = split_token(&token, &known, caps);
                assert_eq!(parts.iter().map(|part| part.text).collect::<String>(), token, "{token:?}");
                assert!(parts.iter().all(|part| !part.text.is_empty()), "{token:?}");
            }
        }
    }

    #[test]
    fn a_name_of_another_language_is_a_word() {
        let known = |_: &str| false;
        let reading =
            |token: &str| split_token(token, &known, false).iter().map(|part| part.reading).collect::<Vec<_>>();
        for name in ["Hrvoje", "Tbilisi", "Nkosi", "Mbappe", "Zbigniew", "Dnipro"] {
            assert!(reading(name) == [Reading::Word], "{name}");
        }
        // Not a name: small letters, capitals throughout, no vowel, too short
        for token in ["mkdir", "hrvoje", "NVDA", "Nvd", "Xml", "Hrv", "Tbls", "Pfx"] {
            assert!(reading(token).iter().all(|&reading| reading == Reading::Letters), "{token}");
        }
    }

    #[test]
    fn what_can_be_said_as_a_word() {
        for word in ["cat", "string", "yes", "you", "rhythm", "queue", "phrase", "schedule", "my"] {
            assert!(pronounceable(word), "{word}");
        }
        for word in ["bvi", "http", "nvda", "xml", "html", "ngx", "tsk", "pdf"] {
            assert!(!pronounceable(word), "{word}");
        }
    }
}

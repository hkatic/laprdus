//! Polish abbreviations read as the words they stand for, and Roman numerals
//! read as ordinals, rewritten in the text before its numbers are read.
//!
//! The abbreviations are those of the Rada Języka Polskiego's rules (Zasady
//! pisowni i interpunkcji polskiej, 2026, 6.1-6.3, "RJP") and of the
//! entries of Wielki słownik języka polskiego PAN ("WSJP" and the number of
//! its entry), whose notes say that an abbreviation of a noun is read as the
//! form of the case the sentence asks for. Those next to a number (r., tys.,
//! mln, mld, zł, gr) are read with the number (`numerals.rs`).

use super::nouns::{self, Case, Class};
use super::numerals;
use crate::text::numbers::NumberReader;
use crate::text::table;
use std::borrow::Cow;

/// The forms of the abbreviations' nouns (generated from SGJP with the
/// units).
static NOUN_FORMS: &str = include_str!("tables/units.txt");

/// The forms of the abbreviations' adjectives (generated with the
/// ordinals).
static ADJECTIVE_FORMS: &str = include_str!("tables/ordinals.txt");

/// How an abbreviation is read.
#[derive(Clone, Copy)]
enum Reading {
    /// Words that do not change.
    Fixed(&'static str),
    /// A noun, in the case of the preposition before it (ul. ulica, na ul.
    /// na ulicy, z prof. z profesorem).
    Noun(&'static str),
    /// An adjective agreeing with the noun or name after it, after words
    /// that do not change (tzw. tak zwany, tak zwana; św. święty, święta).
    Adjective(&'static str, &'static str),
}

/// The abbreviations as written, with how they are read and whether one can
/// end a sentence (and keeps its period there). itd., itp., etc., odp. and
/// doc. are read by their letters (i-te-de), as RHVoice's Polish list reads
/// them (`userdict/src/dict.txt`: itd/i, itp/i, doc/i, odp/i, etc/i), by the
/// maintainer's answer of 2026-12-02; the RJP reads them as the words (6.2
/// c2: i tak dalej, i tym podobne). `spells_out()` in `frontend.rs` spells
/// them.
const ABBREVIATIONS: &[(&str, Reading, bool)] = &[
    ("np.", Reading::Fixed("na przykład"), false),          // WSJP 6451
    ("tzn.", Reading::Fixed("to znaczy"), false),           // WSJP 6718
    ("tj.", Reading::Fixed("to jest"), false),              // WSJP 6676
    ("itd.", Reading::Fixed("itd"), true),                  // RHVoice: itd/i
    ("itp.", Reading::Fixed("itp"), true),                  // RHVoice: itp/i
    ("etc.", Reading::Fixed("etc"), true),                  // RHVoice: etc/i
    ("odp.", Reading::Fixed("odp"), true),                  // RHVoice: odp/i
    ("doc.", Reading::Fixed("doc"), false),                 // before a name: doc. Kowalski
    ("m.in.", Reading::Fixed("między innymi"), false),      // RJP 6.2 c3
    ("cdn.", Reading::Fixed("ciąg dalszy nastąpi"), true),  // RJP 6.2 c1
    ("ds.", Reading::Fixed("do spraw"), false),             // RJP 6.2 c1
    ("jw.", Reading::Fixed("jak wyżej"), true),             // RJP 6.2 c1
    ("śp.", Reading::Fixed("świętej pamięci"), false),      // RJP 6.2 c1
    ("br.", Reading::Fixed("bieżącego roku"), true),        // RJP 6.2 c1
    ("p.o.", Reading::Fixed("pełniący obowiązki"), false),  // RJP 6.2 c3
    ("c.o.", Reading::Fixed("centralne ogrzewanie"), true), // RJP 6.2 c3
    ("b.u.", Reading::Fixed("bez uwag"), true),             // RJP 6.2 c3
    ("n.p.m.", Reading::Fixed("nad poziomem morza"), true), // WSJP 6489
    ("p.n.e.", Reading::Fixed("przed naszą erą"), true),    // WSJP 6475
    ("n.e.", Reading::Fixed("naszej ery"), true),           // WSJP 6455, the genitive after a year
    ("wg", Reading::Fixed("według"), false),                // RJP 6.3
    ("im.", Reading::Fixed("imienia"), false),              // RJP 2.4: Szkoła Podstawowa nr 36 im. Henryka Sienkiewicza
    ("ul.", Reading::Noun("ulica"), false),                 // RJP 6.2 a; WSJP
    ("al.", Reading::Noun("aleja"), false),                 // WSJP 2124
    ("pl.", Reading::Noun("plac"), false),                  // WSJP 6628
    ("os.", Reading::Noun("osiedle"), false),               // RJP 6.2 a
    ("godz.", Reading::Noun("godzina"), false),             // RJP: godz. (= godzina)
    ("str.", Reading::Noun("strona"), false),               // WSJP 4896
    ("tel.", Reading::Noun("telefon"), false),              // WSJP 7127
    ("prof.", Reading::Noun("profesor"), false),            // RJP 6.2 a
    ("dr.", Reading::Noun("doktor"), false),                // RJP 6.2 b
    ("dr", Reading::Noun("doktor"), false),                 // RJP 6.1 a
    ("mgr", Reading::Noun("magister"), false),              // RJP 6.1 a
    ("ks.", Reading::Noun("ksiądz"), false),                // WSJP 2208
    ("bp", Reading::Noun("biskup"), false),                 // RJP 6.1 a
    ("gen.", Reading::Noun("generał"), false),              // RJP 6.2 a
    ("mjr", Reading::Noun("major"), false),                 // RJP 6.1 a
    ("ppłk", Reading::Noun("podpułkownik"), false),         // RJP 6.1 a
    ("kpr.", Reading::Noun("kapral"), false),               // RJP 6.2 b
    ("dyr.", Reading::Noun("dyrektor"), false),             // RJP 6.2 a
    ("nr.", Reading::Noun("numer"), false),                 // RJP 6.2 b
    ("nr", Reading::Noun("numer"), false),                  // RJP 6.1 a
    ("rys.", Reading::Noun("rysunek"), false),              // RJP 6.2 a
    ("ryc.", Reading::Noun("rycina"), false),               // RJP 6.2 a
    ("tzw.", Reading::Adjective("tak ", "zwany"), false),   // WSJP 6996
    ("św.", Reading::Adjective("", "święty"), false),       // RJP 2.4: ul. św. Jana
];

/// The quantity words before which ok. is około (WSJP 6587: around; elsewhere
/// okolica).
const QUANTITY_WORDS: &[&str] = &[
    "tysiąc",
    "tysiąca",
    "tysięcy",
    "miliona",
    "milionów",
    "miliarda",
    "kilku",
    "kilkunastu",
    "kilkudziesięciu",
    "kilkuset",
    "połowy",
    "pół",
    "stu",
    "dwóch",
    "trzech",
    "czterech",
    "dziesięciu",
];

/// The nouns a Roman numeral before them counts (XX wiek, II wojna, III
/// piętro, I liga): its ordinal.
const ROMAN_NOUNS: &[&str] = &[
    "wiek",
    "wieku",
    "wieki",
    "wieków",
    "wiekach",
    "piętro",
    "piętra",
    "piętrze",
    "tom",
    "tomu",
    "tomie",
    "rozdział",
    "rozdziału",
    "rozdziale",
    "klasa",
    "klasy",
    "klasie",
    "klasę",
    "wojna",
    "wojny",
    "wojnie",
    "wojnę",
    "liga",
    "ligi",
    "lidze",
    "ligę",
    "kwartał",
    "kwartału",
    "kwartale",
    "część",
    "części",
    "edycja",
    "edycji",
    "sezon",
    "sezonu",
    "sezonie",
    "kadencja",
    "kadencji",
    "zjazd",
    "zjazdu",
    "kongres",
    "kongresu",
    "rzeczpospolita",
    "rzeczpospolitej",
];

fn is_word_char(c: char) -> bool {
    c.is_alphanumeric()
}

/// The text with its abbreviations and Roman numerals read; the text itself
/// when it has none.
pub fn rewrite(text: &str) -> Cow<'_, str> {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len() + 16);
    let mut changed = false;
    let mut i = 0;
    while i < chars.len() {
        let at_word = i == 0 || !is_word_char(chars[i - 1]) && chars[i - 1] != '.';
        if at_word && let Some((words, end)) = abbreviation_at(&chars, i).or_else(|| roman_at(&chars, i)) {
            out.push_str(&words);
            changed = true;
            i = end;
            continue;
        }
        out.push(chars[i]);
        i += 1;
    }
    if changed { Cow::Owned(out) } else { Cow::Borrowed(text) }
}

/// The word before position `i` in small letters, and where it begins.
fn word_before(chars: &[char], i: usize) -> (String, usize) {
    let mut end = i;
    while end > 0 && chars[end - 1] == ' ' {
        end -= 1;
    }
    let mut begin = end;
    while begin > 0
        && (is_word_char(chars[begin - 1]) || chars[begin - 1] == '.' && begin > 1 && is_word_char(chars[begin - 2]))
    {
        begin -= 1;
    }
    (chars[begin..end].iter().collect::<String>().to_lowercase(), begin)
}

/// The word after position `i` as written, and where it ends.
fn word_after(chars: &[char], i: usize) -> (String, usize) {
    let mut begin = i;
    while begin < chars.len() && chars[begin] == ' ' {
        begin += 1;
    }
    let mut end = begin;
    while end < chars.len() && is_word_char(chars[end]) {
        end += 1;
    }
    (chars[begin..end].iter().collect(), end)
}

/// The case of the preposition before position `i`: of the cases it takes,
/// the locative, instrumental, genitive, accusative, dative in that order
/// (na ul. na ulicy, z prof. z profesorem, do prof. do profesora); the
/// nominative without one.
fn case_before(chars: &[char], i: usize) -> Case {
    let (word, _) = word_before(chars, i);
    let Some(cases) = nouns::preposition_cases(&word) else {
        return Case::Nominative;
    };
    [Case::Locative, Case::Instrumental, Case::Genitive, Case::Accusative, Case::Dative]
        .into_iter()
        .find(|&case| cases.has(case))
        .unwrap_or(Case::Nominative)
}

/// The abbreviation at `i`: its words and the end of what it read.
fn abbreviation_at(chars: &[char], i: usize) -> Option<(String, usize)> {
    for &(written, reading, ends) in ABBREVIATIONS {
        let len = written.chars().count();
        let Some(found) = chars.get(i..i + len) else {
            continue;
        };
        let matches = found.iter().zip(written.chars()).all(|(&c, w)| c.to_lowercase().eq(w.to_lowercase()));
        // Not inside a word, and an abbreviation without a period not before
        // one (nr. is the genitive)
        let next = chars.get(i + len).copied();
        if !matches || next.is_some_and(|c| is_word_char(c) || !written.ends_with('.') && c == '.') {
            continue;
        }
        let capital = chars[i].is_uppercase();
        let end = i + len;
        let mut words = match reading {
            Reading::Fixed(phrase) => phrase.to_owned(),
            // dr before a woman's name is doktor in every case (RJP 6.1 D:
            // z dr Anną Nowak, read doktor)
            Reading::Noun("doktor") if written == "dr" && before_womans_name(chars, end) => "doktor".to_owned(),
            Reading::Noun(lemma) => noun_form(lemma, case_before(chars, i)),
            Reading::Adjective(head, lemma) => format!("{head}{}", adjective_for(chars, i, end, lemma)),
        };
        if capital {
            words = capitalize(&words);
        }
        // A period that also ends the sentence stays
        if ends && written.ends_with('.') {
            let mut after = end;
            while after < chars.len() && chars[after] == ' ' {
                after += 1;
            }
            if after >= chars.len() || chars[after].is_uppercase() || chars[after] == '\n' {
                words.push('.');
            }
        }
        return Some((words, end));
    }
    // ok. is około before a number or a quantity word
    if chars.get(i..i + 3).is_some_and(|ok| ok.iter().collect::<String>().to_lowercase() == "ok.")
        && !chars.get(i + 3).is_some_and(|&c| is_word_char(c))
    {
        let (next, _) = word_after(chars, i + 3);
        let before_number = next.chars().next().is_some_and(|c| c.is_ascii_digit());
        if before_number || QUANTITY_WORDS.contains(&next.to_lowercase().as_str()) {
            let words = if chars[i].is_uppercase() { "Około" } else { "około" };
            return Some((words.to_owned(), i + 3));
        }
    }
    None
}

/// Whether a woman's name follows: a word with a capital in one of the
/// feminine endings of names (Anna, Anną, Annie, Anny, Annę, Marii).
fn before_womans_name(chars: &[char], end: usize) -> bool {
    let (next, _) = word_after(chars, end);
    next.chars().next().is_some_and(char::is_uppercase)
        && ["a", "ą", "ę", "y", "i", "ie"].iter().any(|ending| next.ends_with(ending))
}

/// A noun's form in a case, in the singular.
fn noun_form(lemma: &str, case: Case) -> String {
    table::lookup(NOUN_FORMS, &format!("{lemma}:sg:{}", case.key())).unwrap_or(lemma).to_owned()
}

/// The form of an adjective that agrees with the word after the
/// abbreviation: with a noun of the table, its class, number and case (tzw.
/// sztuczna inteligencja); before a name, its case by the preposition or by
/// a street's abbreviation before (ul. św. Jana: the genitive), feminine for a
/// name in -a, or in -y, -i in the genitive (św. Anna, ul. św. Anny).
fn adjective_for(chars: &[char], i: usize, end: usize, lemma: &str) -> String {
    let (next, next_end) = word_after(chars, end);
    let lower = next.to_lowercase();
    let mut analyses = nouns::analyses(&lower);
    if analyses.is_empty() {
        let (after, _) = word_after(chars, next_end);
        analyses = nouns::analyses(&after.to_lowercase());
    }
    let preposition_case = case_before(chars, i);
    let (before, _) = word_before(chars, i);
    let street = ["ul.", "al.", "pl.", "os.", "kościół", "kościoła", "parafia", "parafii"].contains(&before.as_str());
    let chosen = analyses.iter().find_map(|analysis| {
        Case::ALL
            .into_iter()
            .find(|&case| {
                analysis.cases.has(case) && (preposition_case == Case::Nominative || case == preposition_case)
            })
            .map(|case| (case, analysis.class, analysis.plural))
    });
    let (case, class, plural) = chosen.unwrap_or_else(|| {
        let case = if street { Case::Genitive } else { preposition_case };
        let feminine = match case {
            Case::Nominative => lower.ends_with('a'),
            Case::Genitive => lower.ends_with('y') || lower.ends_with('i'),
            _ => false,
        };
        (case, if feminine { Class::Feminine } else { Class::Personal }, false)
    });
    let klass = match (plural, class) {
        (true, Class::Personal) => "v",
        (true, _) => "o",
        (false, Class::Personal) => "v",
        (false, Class::Animate) => "a",
        (false, Class::Inanimate) => "m",
        (false, Class::Neuter | Class::Collective) => "n",
        (false, Class::Feminine) => "f",
    };
    let number = if plural { "pl" } else { "sg" };
    table::lookup(ADJECTIVE_FORMS, &format!("{lemma}:{number}:{}:{klass}", case.key())).unwrap_or(lemma).to_owned()
}

fn capitalize(words: &str) -> String {
    let mut letters = words.chars();
    letters.next().map(|first| first.to_uppercase().chain(letters).collect()).unwrap_or_default()
}

/// The value of a Roman numeral written in capitals (I to MMMCMXCIX) in
/// its canonical form; `None` for anything else.
fn roman_value(numeral: &str) -> Option<u32> {
    const DIGITS: [(&str, u32); 13] = [
        ("M", 1000),
        ("CM", 900),
        ("D", 500),
        ("CD", 400),
        ("C", 100),
        ("XC", 90),
        ("L", 50),
        ("XL", 40),
        ("X", 10),
        ("IX", 9),
        ("V", 5),
        ("IV", 4),
        ("I", 1),
    ];
    let mut rest = numeral;
    let mut value = 0;
    for (digit, worth) in DIGITS {
        let repeat = if digit.len() == 1 && "MCXI".contains(digit) { 3 } else { 1 };
        for _ in 0..repeat {
            if let Some(after) = rest.strip_prefix(digit) {
                value += worth;
                rest = after;
            }
        }
    }
    (rest.is_empty() && value > 0 && value < 4000).then_some(value)
}

/// A Roman numeral at `i` as an ordinal: before a noun it counts (XX wiek,
/// w XX wieku, II wojna światowa, XX w.), rewritten as the number with a
/// period so that the ordinal is read in the noun's case; after a name (Jan
/// Paweł II, Jana Pawła II, Zygmunt I Stary) as the masculine ordinal in the
/// case the name's ending shows. A lone I only before the nouns of
/// `ROMAN_NOUNS` (I wojna) and after a name, since it is also the
/// conjunction.
fn roman_at(chars: &[char], i: usize) -> Option<(String, usize)> {
    let mut end = i;
    while end < chars.len() && "IVXLCDM".contains(chars[end]) {
        end += 1;
    }
    if end == i || chars.get(end).is_some_and(|&c| is_word_char(c)) {
        return None;
    }
    let numeral: String = chars[i..end].iter().collect();
    let value = roman_value(&numeral)?;
    let (next, next_end) = word_after(chars, end);
    let (before, before_begin) = word_before(chars, i);
    // XX w.: wiek, in the case of the preposition before it
    if next == "w" && chars.get(next_end) == Some(&'.') {
        let wiek = match case_before(chars, i) {
            Case::Nominative | Case::Accusative => "wiek",
            Case::Dative => "wiekowi",
            Case::Instrumental => "wiekiem",
            Case::Genitive | Case::Locative => "wieku",
        };
        return Some((format!("{value}. {wiek}"), next_end + 1));
    }
    let lower = next.to_lowercase();
    let counts = ROMAN_NOUNS.contains(&lower.as_str())
        || numeral != "I" && next.chars().next().is_some_and(char::is_lowercase) && !nouns::analyses(&lower).is_empty();
    if counts {
        return Some((format!("{value}."), end));
    }
    // After the noun it counts (rozdział III, tom II, klasa IV): the ordinal
    // in its gender and case
    if ROMAN_NOUNS.contains(&before.as_str())
        && let Some(analysis) = nouns::analyses(&before).into_iter().next()
    {
        let case = Case::ALL.into_iter().find(|&case| analysis.cases.has(case)).unwrap_or(Case::Nominative);
        let reader = NumberReader::new(crate::language::Language::Polish);
        let words = numerals::ordinal(&reader, &value.to_string(), case, analysis.class, analysis.plural)?;
        return Some((words, end));
    }
    // After a name: the word before begins with a capital (Jan Paweł II)
    let name = chars.get(before_begin).is_some_and(|c| c.is_uppercase()) && before.chars().count() > 1;
    if name && (numeral.len() > 1 || numeral == "I") {
        let case = if before.ends_with("owi") {
            Case::Dative
        } else if before.ends_with("em") {
            Case::Instrumental
        } else if before.ends_with('a') {
            Case::Genitive
        } else {
            Case::Nominative
        };
        let reader = NumberReader::new(crate::language::Language::Polish);
        let words = numerals::ordinal(&reader, &value.to_string(), case, Class::Personal, false)?;
        return Some((words, end));
    }
    None
}

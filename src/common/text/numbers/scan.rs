//! Reading the text around a number: bytes, words, clock times and dates.
//!
//! The converter looks at the text byte by byte: digits, the separators
//! between them and the punctuation around them are ASCII, and every byte of
//! a longer character counts as part of a word. A position past the end reads
//! as 0, so no index is ever out of bounds. The only blanks are the space and
//! the tab: the other spaces were made spaces before (`ordinary_blanks()`).

use crate::text::marks::{ITEM_BREAK_MARK, MINOR_BREAK_MARK};

/// Whether the byte at `i` belongs to a letter or digit, as far as the number
/// converter needs to know: every character that is not ASCII counts as part
/// of a word, but for those of `is_quotation()`.
fn is_word(bytes: &[u8], i: usize) -> bool {
    bytes.get(i).is_some_and(|b| b.is_ascii_alphanumeric() || !b.is_ascii() && !is_quotation(bytes, i))
}

/// Whether the byte at `i` belongs to a typographic quotation mark, an
/// apostrophe or an ellipsis: ‘ ’ ‚ ‛ “ ” „ ‟ ‹ › « » …. To a number they are what the
/// straight marks are. Until 2026-12-24 (I-118) they counted as letters, so a
/// number behind one was the rest of a word: „7. listopada“ was *sedam.
/// listopada* and „Kava 8 €“ had no *eura*.
fn is_quotation(bytes: &[u8], i: usize) -> bool {
    let mut begin = i;
    while begin > 0 && bytes.get(begin).is_some_and(|b| b & 0xC0 == 0x80) {
        begin -= 1;
    }
    matches!(bytes.get(begin..), Some([0xE2, 0x80, 0x98..=0x9F | 0xA6 | 0xB9 | 0xBA, ..] | [0xC2, 0xAB | 0xBB, ..]))
}

/// A lowercase letter of the Latin (ASCII, Latin-1, Latin Extended-A) or
/// Cyrillic alphabet.
pub(crate) fn is_lowercase_letter(c: u32) -> bool {
    match c {
        0x61..=0x7A => true,
        0xDF..=0xFF => c != 0xF7,                      // ß à-ÿ
        0x100..=0x137 | 0x149..=0x177 => c & 1 != 0,   // ā ă ą ć č đ ... ķ, ŉ ŋ ō ... š ... ŷ
        0x138 | 0x17A | 0x17C | 0x17E | 0x17F => true, // ĸ ź ż ž ſ
        0x139..=0x148 => c & 1 == 0,                   // ĺ ļ ľ ŀ ł ń ņ ň
        0x430..=0x45F => true,                         // а-я ѐ-џ
        _ => false,
    }
}

/// The head of a clause, as the byte before a word shows it: a capitalized
/// word after anything else is a name inside a sentence.
pub(crate) fn starts_clause(head: u8) -> bool {
    matches!(head, b'.' | b'!' | b'?' | b':' | b';' | b'\n' | b',' | b'(')
}

/// The start of the last word of a number's words.
pub(crate) fn last_token(words: &str) -> usize {
    words.rfind(' ').map_or(0, |space| space + 1)
}

/// Replaces the last word of a number's words, which starts at `token`.
pub(crate) fn say(words: &mut String, token: usize, form: &str) {
    words.truncate(token);
    words.push_str(form);
}

/// A number without its leading zeros; the last digit stays.
pub(crate) fn strip_zeros(number: &str) -> &str {
    let zeros = number.bytes().take_while(|&b| b == b'0').count();
    &number[zeros.min(number.len().saturating_sub(1))..]
}

/// Whether the ones of a number are a word of their own: one digit, or a zero
/// before the last.
pub(crate) fn ones_alone(clean: &str) -> bool {
    clean.len() == 1 || clean.as_bytes().iter().rev().nth(1) == Some(&b'0')
}

/// The last digit of a number (0 for an empty one).
pub(crate) fn last_digit(clean: &str) -> u8 {
    clean.as_bytes().last().copied().unwrap_or(0)
}

/// The value of a few digits; a long number saturates.
pub(crate) fn group_value(group: &str) -> u32 {
    group.bytes().fold(0u32, |value, b| value.saturating_mul(10).saturating_add(u32::from(b.wrapping_sub(b'0'))))
}

/// The value of a number of up to nine digits, -1 for a longer one.
pub(crate) fn small_value(digits: &str) -> i64 {
    if digits.len() > 9 { -1 } else { i64::from(group_value(digits)) }
}

/// The short pause between the parts of a clock time or a numeric date and
/// before the address of a spreadsheet cell (`text::marks`), as a word of its
/// own. Without it the hours ran into the minutes and the day into the month:
/// "dvadeset tri pedeset devet" is 23:59 or 20 3 50 9 (a listener's report of
/// November 2026).
pub(crate) fn part_break() -> String {
    format!(" {MINOR_BREAK_MARK} ")
}

/// The pause between two items said in one breath, a cell's contents and its
/// address: the whole comma pause (`ITEM_BREAK_MARK`).
pub(crate) fn item_break() -> String {
    format!(" {ITEM_BREAK_MARK} ")
}

/// Parts of a time or date joined by the short pause.
pub(crate) fn join_parts(parts: impl IntoIterator<Item = String>) -> String {
    parts.into_iter().collect::<Vec<_>>().join(&part_break())
}

/// What joins the two numbers of a range.
pub(crate) enum Link {
    Dash,
    Hyphen,
    /// A conjunction or preposition: do, in, i, ili ...
    Word(String),
}

impl Link {
    pub(crate) fn is_mark(&self) -> bool {
        !matches!(self, Link::Word(_))
    }

    pub(crate) fn is_dash(&self) -> bool {
        matches!(self, Link::Dash)
    }

    /// The words between the two numbers: "do" for a dash or a hyphen.
    pub(crate) fn join(&self) -> String {
        match self {
            Link::Word(word) => format!(" {word} "),
            _ => " do ".to_owned(),
        }
    }
}

/// The nouns of a unit's sign, in the forms a number asks for. The cases
/// after a preposition are Slovenian (do petih odstotkov, pri eni stopinji, z
/// dvema evroma, k petim evrom); the other languages leave them empty.
pub(crate) struct Unit {
    pub symbol: &'static str,
    pub feminine: bool,
    pub singular: &'static str,
    pub dual: &'static str,
    /// Nominative: trije evri.
    pub plural: &'static str,
    /// tri evre (za 3 €, stane 3 €).
    pub accusative_plural: &'static str,
    pub genitive_plural: &'static str,
    pub genitive_singular: &'static str,
    /// eno stopinjo (the singular for the masculines).
    pub accusative_singular: &'static str,
    /// enemu odstotku, eni stopinji (also the locative).
    pub dative_singular: &'static str,
    /// enim odstotkom, eno stopinjo.
    pub instrumental_singular: &'static str,
    /// dvema odstotkoma, stopinjama (also the instrumental).
    pub dual_dative: &'static str,
    /// trem odstotkom, stopinjam.
    pub plural_dative: &'static str,
    /// treh odstotkih, stopinjah.
    pub plural_locative: &'static str,
    /// tremi odstotki, stopinjami.
    pub plural_instrumental: &'static str,
}

impl Unit {
    /// A masculine unit of a language that declines only by the number:
    /// singular, the form after 2 to 4, the genitive plural and the genitive
    /// singular.
    pub(crate) const fn counted(
        symbol: &'static str,
        singular: &'static str,
        few: &'static str,
        genitive_plural: &'static str,
        genitive_singular: &'static str,
    ) -> Self {
        Unit {
            symbol,
            feminine: false,
            singular,
            dual: few,
            plural: few,
            accusative_plural: few,
            genitive_plural,
            genitive_singular,
            accusative_singular: "",
            dative_singular: "",
            instrumental_singular: "",
            dual_dative: "",
            plural_dative: "",
            plural_locative: "",
            plural_instrumental: "",
        }
    }

    /// The same with the forms of the singular that one of them takes behind a
    /// preposition: the dative and locative, and the instrumental.
    pub(crate) const fn declined(mut self, dative: &'static str, instrumental: &'static str) -> Self {
        self.dative_singular = dative;
        self.instrumental_singular = instrumental;
        self
    }
}

/// A unit's sign found in the text: its nouns, the end of the sign and the
/// scale's word (" Celzija", or nothing).
pub(crate) type UnitAt = (&'static Unit, usize, &'static str);

/// The word before a number, with only spaces between it and the number, its
/// first letter lowercased; `ahead` is the end of what stands before that
/// word.
pub(crate) struct Prev {
    pub word: String,
    pub capital: bool,
    pub begin: usize,
    pub end: usize,
    pub ahead: usize,
}

/// The word after a position (spaces skipped), as written.
pub(crate) struct Next<'a> {
    pub word: &'a str,
    pub begin: usize,
    pub end: usize,
    pub lowercase: bool,
}

/// Lowercases an initial capital (ASCII, Č Ć Đ Š Ž or Cyrillic); true when there was one.
/// Until 2026-12-29 a Cyrillic one stayed, and the word before a number was a name then: У
/// Загребу 2 особе had dva, У Београду 10 000 људи deset nula nula nula (ISSUES.md I-304).
pub(crate) fn lowercase_first(word: &str) -> (String, bool) {
    let mut chars = word.chars();
    let lower = match chars.next() {
        Some(c) if c.is_ascii_uppercase() => Some(c.to_ascii_lowercase()),
        // The small letter is the next code point
        Some(c @ ('Č' | 'Ć' | 'Đ' | 'Š' | 'Ž')) => char::from_u32(c as u32 + 1),
        Some(c @ '\u{400}'..='\u{42F}') => c.to_lowercase().next(),
        _ => None,
    };
    match lower {
        Some(lower) => (std::iter::once(lower).chain(chars).collect(), true),
        None => (word.to_owned(), false),
    }
}

/// The Serbian Cyrillic letters, small and capital, in Latin script.
const CYRILLIC: [(char, char, &str); 30] = [
    ('а', 'А', "a"),
    ('б', 'Б', "b"),
    ('в', 'В', "v"),
    ('г', 'Г', "g"),
    ('д', 'Д', "d"),
    ('ђ', 'Ђ', "đ"),
    ('е', 'Е', "e"),
    ('ж', 'Ж', "ž"),
    ('з', 'З', "z"),
    ('и', 'И', "i"),
    ('ј', 'Ј', "j"),
    ('к', 'К', "k"),
    ('л', 'Л', "l"),
    ('љ', 'Љ', "lj"),
    ('м', 'М', "m"),
    ('н', 'Н', "n"),
    ('њ', 'Њ', "nj"),
    ('о', 'О', "o"),
    ('п', 'П', "p"),
    ('р', 'Р', "r"),
    ('с', 'С', "s"),
    ('т', 'Т', "t"),
    ('ћ', 'Ћ', "ć"),
    ('у', 'У', "u"),
    ('ф', 'Ф', "f"),
    ('х', 'Х', "h"),
    ('ц', 'Ц', "c"),
    ('ч', 'Ч', "č"),
    ('џ', 'Џ', "dž"),
    ('ш', 'Ш', "š"),
];

/// A word of the text in small Latin letters: Serbian Cyrillic transliterated
/// (the converter writes Latin words, which the front end of every language
/// reads in either script), an initial capital lowered; and whether there
/// was one.
pub(crate) fn latin_word(word: &str) -> (String, bool) {
    let mut out = String::with_capacity(word.len());
    let mut capital = false;
    for (k, c) in word.chars().enumerate() {
        match CYRILLIC.iter().find(|&&(small, large, _)| c == small || c == large) {
            Some(&(_, large, latin)) => {
                capital |= k == 0 && c == large;
                out += latin;
            }
            None => out.push(c),
        }
    }
    let (out, lowered) = lowercase_first(&out);
    (out, capital || lowered)
}

/// [`latin_word`] without the capital.
pub(crate) fn latin(word: &str) -> String {
    latin_word(word).0
}

/// A day and a month without a year: the ends of the day and of the month
/// and the start of the month.
pub(crate) struct DayMonth {
    pub day_end: usize,
    pub month: usize,
    pub month_end: usize,
}

/// Whether a number is a year where it has a period and stands before a small
/// letter: 1995. osnovan je klub. Of the 10,000 such numbers with four digits in
/// the news, leaflets and web pages the rule was read on, a handful are none (an
/// article, a resolution: the languages know those by the word before).
pub(crate) fn is_year(number: &str) -> bool {
    number.len() == 4 && (1000..=2100).contains(&group_value(number))
}

/// A number with its decimals: `fraction` is what stands behind the comma or
/// the period.
pub(crate) struct Decimal<'a> {
    pub whole: &'a str,
    pub comma: bool,
    pub fraction: Option<&'a str>,
    pub end: usize,
}

impl Decimal<'_> {
    fn is_less(&self, other: &Decimal) -> bool {
        // (three decimals at most: decimal_at())
        let value = |number: &Decimal| (group_value(number.whole), format!("{:0<3}", number.fraction.unwrap_or("")));
        value(self) < value(other)
    }
}

/// The two numbers of a range, one with decimals or both ([`Text::decimal_range`]).
pub(crate) struct DecimalRange<'a> {
    pub left: Decimal<'a>,
    pub right_begin: usize,
    pub right: Decimal<'a>,
}

/// A piece of [`ClassChain`]: the number of a class, or what is read as written.
pub(crate) enum ClassPart<'a> {
    Number(&'a str),
    Written(String),
}

/// The two numbers of a range with their units, and the minus of the second.
pub(crate) struct UnitRange<'a> {
    pub left: (Decimal<'a>, UnitAt),
    pub right: (Decimal<'a>, UnitAt),
    pub minus: &'static str,
}

/// Classes that share their noun ([`Text::class_chain`]): their noun and the end
/// of the last letter or number.
pub(crate) struct ClassChain<'a> {
    parts: Vec<ClassPart<'a>>,
    pub noun: &'a str,
    pub end: usize,
}

impl ClassChain<'_> {
    /// The chain in words: `say` gives those of one number.
    pub(crate) fn words(&self, say: impl Fn(&str) -> String) -> String {
        let part = |part: &ClassPart| match part {
            ClassPart::Number(number) => say(number),
            ClassPart::Written(text) => text.clone(),
        };
        self.parts.iter().map(part).collect()
    }
}

/// What joins two ordinals of a chain.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum ChainLink {
    Comma,
    Slash,
    Range,
    /// A conjunction with its blanks, and with the comma before it: 1., 4., i 7.
    Word(String),
}

impl ChainLink {
    /// What is written between the two. A slash has no name between numbers, so
    /// the short pause of a date keeps them apart: 2023./2024.
    pub(crate) fn join(&self) -> String {
        match self {
            ChainLink::Comma => ", ".to_owned(),
            ChainLink::Slash => part_break(),
            ChainLink::Range => " do ".to_owned(),
            ChainLink::Word(word) => word.clone(),
        }
    }
}

/// Ordinals that commas and slashes join ([`Text::ordinal_chain`]).
pub(crate) struct OrdinalChain<'a> {
    pub numbers: Vec<&'a str>,
    pub links: Vec<ChainLink>,
    /// All of them are years.
    pub years: bool,
    /// Where the last number begins and ends, and whether its period follows.
    pub last: usize,
    pub end: usize,
    pub dotted: bool,
    /// Whether the first number has no period: 3, 4. i 5. razred.
    pub plain: bool,
}

/// Two dates that a dash joins: the day, the month and perhaps the year of the
/// first, whether its last period is written, and where the second begins.
pub(crate) struct DateRange<'a> {
    pub left: Vec<&'a str>,
    pub dotted: bool,
    pub begin: usize,
}

impl OrdinalChain<'_> {
    /// The chain in words: `say` gives those of one number. Without the last
    /// one when something else reads it (a date).
    pub(crate) fn words(&self, with_last: bool, say: impl Fn(&str) -> String) -> String {
        let mut words = String::new();
        for (k, number) in self.numbers.iter().enumerate() {
            if k > 0 {
                words += &self.links[k - 1].join();
            }
            if with_last || k + 1 < self.numbers.len() {
                words += &say(number);
            }
        }
        words
    }
}

/// More bytes than a word has, also in Cyrillic letters.
const LONGEST_WORD: usize = 128;

/// The text a number stands in, and the names of programs in it that a
/// pronunciation dictionary has rewritten (`versioned_programs()`).
#[derive(Clone, Copy)]
pub(crate) struct Text<'a>(pub &'a str, pub &'a [String]);

impl<'a> Text<'a> {
    pub(crate) fn new(text: &'a str) -> Self {
        Self(text, &[])
    }

    pub(crate) fn len(self) -> usize {
        self.0.len()
    }

    /// The byte at `i`, 0 past the end.
    pub(crate) fn at(self, i: usize) -> u8 {
        self.0.as_bytes().get(i).copied().unwrap_or(0)
    }

    /// The text between two positions; empty when they are no boundaries of
    /// characters (the converter cuts only at ASCII bytes, so they are).
    pub(crate) fn str(self, from: usize, to: usize) -> &'a str {
        self.0.get(from..to).unwrap_or("")
    }

    /// The bytes between two positions, as far as the text reaches.
    pub(crate) fn bytes(self, from: usize, to: usize) -> &'a [u8] {
        let bytes = self.0.as_bytes();
        let to = to.min(bytes.len());
        &bytes[from.min(to)..to]
    }

    /// Whether `literal` stands at `pos`.
    pub(crate) fn has(self, pos: usize, literal: &str) -> bool {
        self.0.as_bytes().get(pos..).is_some_and(|rest| rest.starts_with(literal.as_bytes()))
    }

    /// Whether `literal` ends at `end`.
    pub(crate) fn has_before(self, end: usize, literal: &str) -> bool {
        end >= literal.len() && self.has(end - literal.len(), literal)
    }

    pub(crate) fn is_digit(self, i: usize) -> bool {
        self.at(i).is_ascii_digit()
    }

    /// Whether the byte at `i` belongs to a letter or digit (`is_word()`).
    pub(crate) fn is_word(self, i: usize) -> bool {
        is_word(self.0.as_bytes(), i)
    }

    /// Whether the byte at `i` belongs to a letter.
    pub(crate) fn is_letter(self, i: usize) -> bool {
        self.is_word(i) && !self.is_digit(i)
    }

    /// The letters that begin at `pos`, and those alone: not a dash, an arrow
    /// or a degree sign, which `is_letter()` takes for parts of a word.
    pub(crate) fn letters_at(self, pos: usize) -> &'a str {
        let rest = self.0.get(pos..).unwrap_or("");
        &rest[..rest.find(|c: char| !c.is_alphabetic()).unwrap_or(rest.len())]
    }

    /// Whether a letter stands right before `pos`: not a dash, an arrow or
    /// another sign, for which `is_letter(pos - 1)` is true too.
    pub(crate) fn after_letter(self, pos: usize) -> bool {
        self.0.get(..pos).and_then(|before| before.chars().next_back()).is_some_and(char::is_alphabetic)
    }

    /// Whether the number at `start` is written on to a word, a name or another number,
    /// which it then belongs to: T2, 20:03, MPEG‑4, A–2, 716–844. Any other sign sets it
    /// off, though `is_word()` counts it as a letter: •1. nagrada, →2 godine, ≥2, a dash
    /// that begins a line (ISSUES.md I-204).
    pub(crate) fn is_written_on(self, start: usize) -> bool {
        let mut before = self.0.get(..start).unwrap_or("").chars().rev();
        match before.next() {
            Some('\u{2010}'..='\u{2015}') => before.next().is_some_and(char::is_alphanumeric),
            Some(c) => c.is_alphanumeric(),
            None => false,
        }
    }

    /// Whether the number at `start` is the second one of a product: 3x1 tableta, where
    /// the 1 counts the tablets (ISSUES.md I-208).
    pub(crate) fn is_multiplied(self, start: usize) -> bool {
        start >= 2 && matches!(self.at(start - 1), b'x' | b'X') && self.is_digit(start - 2)
    }

    /// Whether another number is written on by a hyphen to the two that stand from `begin` to
    /// `end`: 4-2-3-1, 1-0-1.
    pub(crate) fn is_in_chain(self, begin: usize, end: usize) -> bool {
        begin >= 2 && self.at(begin - 1) == b'-' && self.is_digit(begin - 2)
            || self.at(end) == b'-' && self.is_digit(end + 1)
    }

    /// Whether the colon at `pos` is written on to a digit, as that of a time and of a ratio is:
    /// 10:30, 1:500. Before any other one a number is whole: bilo ih je 10.000: 6.000 žena,
    /// Cijena 20 EUR: niska, Sastanak u 14.45: dvorana 3. Until 2026-12-29 it hid the thousands,
    /// the currency and the time there (ISSUES.md I-306).
    pub(crate) fn is_colon_in_number(self, pos: usize) -> bool {
        self.at(pos) == b':' && self.is_digit(pos + 1)
    }

    /// Whether the word before which only blanks stand from `ahead` on begins a clause: at the
    /// beginning, behind a mark, an opening quotation mark, a bullet or a dash (»Imam 10 000
    /// evrov«, • Dodaj 2 žlici; ISSUES.md I-305). A capital there says nothing of a name.
    pub(crate) fn opens_clause(self, ahead: usize) -> bool {
        // (&KDE 2, #Tag 2, C:/Users 2: a sign of a name or a path)
        let of_name = |c: char| c.is_alphanumeric() || "&/#@$%+=_\\|".contains(c);
        !self.0.get(..ahead).and_then(|before| before.chars().next_back()).is_some_and(of_name)
    }

    /// Whether the word before which only blanks stand from `ahead` on goes on with a name: behind
    /// the hyphen of a compound (Half-Life 2), a mark that closes something, »Hit« Program 2,
    /// (posnetek) Fallout 2, or the sign of a trade mark, Windows® Vista 2.
    pub(crate) fn goes_on_with_name(self, ahead: usize) -> bool {
        let mut before = self.0.get(..ahead).unwrap_or("").chars().rev();
        let (Some(mark), Some(behind)) = (before.next(), before.next()) else { return false };
        let apart = self.at(ahead).is_ascii_whitespace();
        !behind.is_whitespace() && if apart { ")]}»«\"“”„‘’'®™©°".contains(mark) } else { mark == '-' }
    }

    /// Whether an en or em dash stands before `pos`, with blanks after it or
    /// without.
    pub(crate) fn after_dash(self, pos: usize) -> bool {
        self.0.get(..pos).is_some_and(|before| before.trim_end_matches([' ', '\t']).ends_with(['\u{2013}', '\u{2014}']))
    }

    /// Whether what is written on to a number in groups of thousands, which
    /// ends at `pos`, leaves it one number: anything but a letter (10.000–15.000,
    /// 1.000°C, ISSUES.md I-137), and a word after periods (1.500kg, 1.000ljudi).
    /// Blanks also stand between two numbers, so behind groups set off by them
    /// (`spaced`) only a unit is no sign of an identifier: 1 500kg, not 12 345a.
    pub(crate) fn may_follow_thousands(self, pos: usize, spaced: bool, units: [&[&str]; 2]) -> bool {
        let word = self.letters_at(pos);
        // (2 100-gramska paketa, but 10 000-metarski)
        let compound = spaced && self.at(pos) == b'-' && self.is_letter(pos + 1) && !self.has_before(pos, "000");
        word.is_empty() && !compound
            || self.times_end(pos).is_some()
            || !self.is_digit(pos + word.len())
                && (!spaced || units.iter().any(|units| units.contains(&word.to_ascii_lowercase().as_str())))
    }

    /// The end of a hexadecimal number written with 0x at `pos`, the code of an error
    /// or an address: 0x80070005, 0xC0000005. Two digits or more: 0x5 may be a product.
    pub(crate) fn hexadecimal_end(self, pos: usize) -> Option<usize> {
        if !(self.has(pos, "0x") || self.has(pos, "0X")) || pos > 0 && self.is_word(pos - 1) {
            return None;
        }
        let mut end = pos + 2;
        while self.at(end).is_ascii_hexdigit() {
            end += 1;
        }
        (end >= pos + 4 && !self.is_word(end)).then_some(end)
    }

    /// The end of the x or × written on to a number: 2x, 2×; not the first
    /// letter of a word.
    pub(crate) fn times_end(self, pos: usize) -> Option<usize> {
        let end = if self.at(pos) == b'x' {
            pos + 1
        } else if self.has(pos, "×") {
            pos + "×".len()
        } else {
            return None;
        };
        self.letters_at(end).is_empty().then_some(end)
    }

    /// The end of a number whose thousands are set off by periods: 1.000,
    /// 15.000, 1.000.000; with `spaced` also by single blanks, 15 000. A zero
    /// before them makes it a decimal (0.500).
    pub(crate) fn thousands_end(self, pos: usize, spaced: bool) -> Option<usize> {
        let first = self.digits_end(pos);
        let separator = self.at(first);
        let mut end = first;
        while self.at(end) == separator && self.digits_end(end + 1) == end + 4 {
            end += 4;
        }
        ((separator == b'.' || spaced && separator == b' ')
            && (1..=3).contains(&(first - pos))
            && self.at(pos) != b'0'
            && end > first
            && !self.is_separator_between_digits(end)
            && !self.is_colon_in_number(end))
        .then_some(end)
    }

    /// The end of the dash or hyphen at `pos`, between two numbers of which one
    /// has its thousands set off, when it is that of a range: 1.000–2.000,
    /// 500-1.000. `left` are the digits before it. A hyphen also joins the
    /// parts of an identifier, so behind it the thousands of a greater number
    /// have to stand.
    pub(crate) fn thousands_range(self, left: &str, pos: usize) -> Option<usize> {
        if self.has(pos, "\u{2013}") || self.has(pos, "\u{2014}") {
            let right = pos + 3;
            return (self.is_digit(right) && self.at(right) != b'0').then_some(right);
        }
        let right = pos + 1;
        let end = self.thousands_end(right, false).filter(|_| self.at(pos) == b'-')?;
        let digits = self.str(right, end).replace('.', "");
        let left = strip_zeros(left);
        ((digits.len(), digits.as_str()) > (left.len(), left)).then_some(right)
    }

    /// Whether the byte at `i` belongs to a typographic quotation mark or an
    /// ellipsis (`is_quotation()`).
    pub(crate) fn is_quotation(self, i: usize) -> bool {
        is_quotation(self.0.as_bytes(), i)
    }

    pub(crate) fn digits_end(self, mut i: usize) -> usize {
        while self.is_digit(i) {
            i += 1;
        }
        i
    }

    /// A period or comma glued between two digits: "3.14", "3,14", "192.168.1.1".
    pub(crate) fn is_separator_between_digits(self, i: usize) -> bool {
        i > 0 && matches!(self.at(i), b'.' | b',') && self.is_digit(i - 1) && self.is_digit(i + 1)
    }

    /// Whether the number at `start` is the lower one of a fraction: a slash
    /// stands before it and a number before that (1/2, 1 / 2). It counts
    /// nothing, so it does not agree with the noun after it (ISSUES.md I-127).
    pub(crate) fn is_denominator(self, start: usize) -> bool {
        let slash = self.blanks_begin(start);
        slash > 0 && self.at(slash - 1) == b'/' && {
            let above = self.blanks_begin(slash - 1);
            above > 0 && self.is_digit(above - 1)
        }
    }

    /// Whether a hyphen stands at `pos` and a number greater than `left`
    /// follows it: the dash of a range as it is typed on a keyboard (10. - 15.
    /// svibnja, ISSUES.md I-126).
    pub(crate) fn is_ascending_range(self, left: &str, pos: usize) -> bool {
        let right = self.skip_spaces(pos + 1);
        self.at(pos) == b'-'
            && small_value(self.str(right, self.digits_end(right)).trim_start_matches('0')) > small_value(left)
    }

    /// Whether an address of the internet begins at `i`: exactly four groups of
    /// digits up to 255 with periods between them, none with a zero before it
    /// (192.168.100.200, ISSUES.md I-150). It is read group by group, and never
    /// as 192 thousand millions; 1.200.000.000 is no address.
    pub(crate) fn is_ip_address(self, i: usize) -> bool {
        let mut pos = i;
        for part in 0..4 {
            let end = self.digits_end(pos);
            let group = self.str(pos, end);
            let zero_first = group.len() > 1 && group.starts_with('0');
            if !(1..=3).contains(&group.len()) || zero_first || group_value(group) > 255 {
                return false;
            }
            if part == 3 {
                return !self.is_separator_between_digits(end);
            }
            if self.at(end) != b'.' {
                return false;
            }
            pos = end + 1;
        }
        false
    }

    /// Whether the number at `i` is a version: behind the word for one or the
    /// name of a program, a system or a standard, with a case ending or without
    /// (Windowsu 8.1., iOS-a 18.2., v8.1.). Its parts are no day and month
    /// (ISSUES.md I-142).
    pub(crate) fn is_version(self, i: usize) -> bool {
        #[rustfmt::skip]
        const NAMES: &[&str] = &[
            // The systems, the screen readers, the programs, the standards. Not
            // what a date can stand behind too: Zoom 5.3., Opera 5.3.
            "ios", "ipados", "macos", "watchos", "tvos", "visionos", "android", "windows", "linux", "ubuntu",
            "debian", "fedora", "opensuse", "harmonyos", "nvda", "jaws", "voiceover", "talkback", "narrator",
            "laprdus", "espeak", "chrome", "chromium", "safari", "firefox", "thunderbird", "libreoffice", "excel", "outlook",
            "photoshop", "audacity", "goldwave", "winamp", "vlc", "itunes", "winrar", "kodi", "gimp", "blender",
            "python", "java", "javascript", "typescript", "kotlin", "php", "ruby", "rust", "html", "css",
            "usb", "hdmi", "bluetooth", "directx", "opengl", "vulkan", "gnome", "kde", "kernel", "gpt", "chatgpt",
            "claude", "gemini", "version",
            // Croatian, Serbian and Bosnian, and Slovenian
            "verzij", "inačic", "različic",
        ];
        const ENDINGS: [&str; 12] = ["", "a", "u", "e", "i", "o", "om", "em", "ju", "ja", "jem", "ima"];
        let mut prev = self.prev_word(i);
        // iOS-u 18.2.
        if prev.begin > 0 && self.at(prev.begin - 1) == b'-' && ENDINGS.contains(&prev.word.as_str()) {
            prev = self.prev_word(prev.begin - 1);
        }
        let word = latin(&prev.word).to_lowercase();
        // v8.1., written together: apart it is the Slovenian preposition
        word == "v" && prev.end == i
            || self.1.iter().any(|name| {
                let end = self.blanks_begin(i);
                self.has_before(end, name) && !self.after_letter(end - name.len())
            })
            || NAMES.iter().any(|name| word.strip_prefix(name).is_some_and(|ending| ENDINGS.contains(&ending)))
    }

    /// A range of which one number or both have a decimal point or comma, at
    /// `i`: 0,5-1 ml, 1,5–2 sata, 36,5–37,5 °C (ISSUES.md I-145). As between
    /// whole numbers, the dash is written on to both and the second number is
    /// the greater. Nothing else may be written on by a hyphen, a slash or a
    /// colon: that is an identifier, a date or a time.
    pub(crate) fn decimal_range(self, i: usize) -> Option<DecimalRange<'a>> {
        // Not the rest of a longer number, a word or an identifier
        if i > 0 && (matches!(self.at(i - 1), b'.' | b',' | b'-' | b'/' | b':' | b')') || self.after_letter(i)) {
            let minus = self.at(i - 1) == b'-' && (i == 1 || matches!(self.at(i - 2), b' ' | b'(' | b'\t' | b'\n'));
            if !minus {
                return None;
            }
        }
        let left = self.decimal_at(i)?;
        let right_begin = self.behind_dash(left.end)?;
        // The days before a date's month: 15-20.3. (Two dates, 5.10–15.10., are read
        // before this; Slike 5.10–5.12. are decimals)
        if left.fraction.is_none() && self.date_at(right_begin) {
            return None;
        }
        let right = self.decimal_at(right_begin)?;
        let behind = right.end;
        let goes_on = matches!(self.at(behind), b'-' | b'/' | b'\'')
            || self.is_colon_in_number(behind)
            || self.has(behind, "\u{2013}")
            || self.at(behind) == b'.' && self.is_digit(behind + 1);
        ((left.fraction.is_some() || right.fraction.is_some()) && !goes_on && left.is_less(&right))
            .then_some(DecimalRange { left, right_begin, right })
    }

    /// The number at `pos` with its decimals, if it has any, and up to three
    /// digits before them. Three digits after a period are thousands, but after
    /// a zero.
    fn decimal_at(self, pos: usize) -> Option<Decimal<'a>> {
        let whole_end = self.digits_end(pos);
        let whole = self.str(pos, whole_end);
        if !(1..=3).contains(&whole.len()) || whole.len() > 1 && whole.starts_with('0') {
            return None;
        }
        if !self.is_separator_between_digits(whole_end) {
            return Some(Decimal { whole, comma: false, fraction: None, end: whole_end });
        }
        let end = self.digits_end(whole_end + 1);
        let fraction = self.str(whole_end + 1, end);
        let comma = self.at(whole_end) == b',';
        let thousands = !comma && fraction.len() == 3 && whole != "0";
        (fraction.len() <= 3 && !thousands && !self.is_separator_between_digits(end)).then_some(Decimal {
            whole,
            comma,
            fraction: Some(fraction),
            end,
        })
    }

    /// The letter of a school class at or after `pos` (3. b razreda, u 3.a
    /// razredu, 4. C razred): its end. The noun behind it is what the ordinal
    /// before it counts (ISSUES.md I-152). The v is the Cyrillic one: the Latin is
    /// the Slovenian preposition (Bil je 1. v razredu).
    pub(crate) fn class_letter(self, pos: usize) -> Option<usize> {
        self.letter_of_class(pos).filter(|&end| self.class_noun(end).is_some())
    }

    /// The end of a letter that can name a class, alone at or after `pos`.
    fn letter_of_class(self, pos: usize) -> Option<usize> {
        let begin = self.skip_spaces(pos);
        let letter = self.letters_at(begin);
        let end = begin + letter.len();
        let name = latin(letter);
        // (the Slovenian classes are a, b, c, č, d)
        let named = name.len() == 1 && (matches!(name.as_bytes()[0], b'a'..=b'h') || letter == "в")
            || ["č", "Č"].contains(&letter);
        (named && !self.is_digit(end)).then_some(end)
    }

    /// The word for a class behind the blanks at `pos`.
    fn class_noun(self, pos: usize) -> Option<&'a str> {
        const CLASSES: [&str; 5] = ["razred", "odjel", "odelj", "odjelj", "oddel"];
        let class = self.next_word(pos);
        let named = || CLASSES.iter().any(|stem| latin(class.word).starts_with(stem));
        (class.begin > pos && class.lowercase && named()).then_some(class.word)
    }

    /// Several classes with letters that share their noun, from the first number
    /// at `i`: 5. a i 5. b razreda, 4.a/4.b razred, 5. a, b i c razred, od 5. a do
    /// 6. razreda (ISSUES.md I-163). `joining` are the words that may stand
    /// between two of them, with the preposition before the first again: u 5. a i
    /// u 5. b razredu.
    pub(crate) fn class_chain(self, i: usize, joining: &[&str]) -> Option<ClassChain<'a>> {
        // (a dash with blanks around it: 5. a – 5. c razreda, but the match 5. a – 5. b
        // razred)
        const APART: &str = " – ";
        let mut parts = Vec::new();
        let (mut letters, mut items) = (0, 0);
        let mut pos = i;
        loop {
            let digits = self.digits_end(pos);
            let numbered = digits > pos;
            if numbered {
                let is_ordinal = digits - pos <= 2 && self.at(pos) != b'0' && self.at(digits) == b'.';
                if !is_ordinal || self.is_digit(digits + 1) {
                    return None;
                }
                parts.push(ClassPart::Number(self.str(pos, digits)));
                pos = digits + 1;
            }
            let letter = self.letter_of_class(pos);
            if letter.is_none() && !numbered {
                return None;
            }
            if let Some(end) = letter {
                let blank = if numbered { " " } else { "" };
                parts.push(ClassPart::Written(format!("{blank}{}", self.str(self.skip_spaces(pos), end))));
                letters += 1;
                pos = end;
            }
            items += 1;
            if items > 16 {
                return None; // (a long list is read again from every number in it)
            }
            if let Some(noun) = self.class_noun(pos) {
                if latin(noun).ends_with('a') {
                    for part in &mut parts {
                        if matches!(part, ClassPart::Written(text) if text == APART) {
                            *part = ClassPart::Written(" do ".to_owned());
                        }
                    }
                }
                return (letters > 0 && items > 1).then_some(ClassChain { parts, noun, end: pos });
            }
            let word = self.next_word(pos);
            let mark = self.skip_spaces(pos);
            let behind_comma = self.next_word(pos + 1);
            // u 5. a i u 5. b, u 1. a, u 1. b i u 1. c razredu
            let again = |word: Next<'a>| {
                let next = self.skip_spaces(word.end);
                (word.begin < word.end && word.word == self.prev_word(i).word && self.is_digit(next)).then_some(next)
            };
            let (link, next) = if self.at(pos) == b',' {
                if behind_comma.lowercase && joining.contains(&latin(behind_comma.word).as_str()) {
                    (format!(", {} ", behind_comma.word), self.skip_spaces(behind_comma.end))
                } else if let Some(next) = again(behind_comma) {
                    (format!(", {} ", self.prev_word(i).word), next)
                } else {
                    (", ".to_owned(), self.skip_spaces(pos + 1))
                }
            } else if self.at(pos) == b'/' {
                (part_break(), pos + 1)
            } else if let Some(next) = self.behind_dash(mark) {
                let apart = mark > pos && self.skip_spaces(next) > next;
                (if apart { APART } else { " do " }.to_owned(), self.skip_spaces(next))
            } else if word.begin > pos && word.lowercase && joining.contains(&latin(word.word).as_str()) {
                if let Some(next) = again(self.next_word(word.end)) {
                    (format!(" {} {} ", word.word, self.prev_word(i).word), next)
                } else {
                    (format!(" {} ", word.word), self.skip_spaces(word.end))
                }
            } else {
                return None;
            };
            parts.push(ClassPart::Written(link));
            pos = next;
        }
    }

    /// Ordinals of one phrase that a comma or a slash joins, from the first at
    /// `i`: 1., 2. i 3. razred, 2023./2024., 24./25. prosinca, 1., 2., 5.-8.
    /// razred (ISSUES.md I-147, I-148). Every number has its period; the last
    /// behind a slash can be without one (2009./10). `joining` are the words
    /// that may stand between two of them. Nothing where neither a comma nor a
    /// slash joins them, which the ranges know, and nothing for two with a comma
    /// alone, which belong to two phrases (u stavku 3., 5. svibnja), unless
    /// both are years.
    pub(crate) fn ordinal_chain(self, i: usize, joining: &[&str]) -> Option<OrdinalChain<'a>> {
        let ordinal_end = |pos: usize| {
            let end = self.digits_end(pos);
            // (0 is the first week of a study: u 0., 2. i 6. tjednu)
            ((1..=4).contains(&(end - pos))
                && (self.at(pos) != b'0' || pos == i && end == pos + 1)
                && self.at(end) == b'.'
                && !self.is_digit(end + 1))
            .then_some(end)
        };
        let of_years = is_year(self.str(i, self.digits_end(i)));
        let mut numbers = Vec::new();
        let mut links: Vec<ChainLink> = Vec::new();
        let mut dotted = true;
        // Serbian writes no period before the comma: 3, 4. i 5. razred
        let mut first = i;
        while numbers.len() < 8
            && ordinal_end(first).is_none()
            && self.is_plain_before_comma(first)
            && numbers.last().is_none_or(|&(begin, end)| self.str(begin, end).len() <= self.digits_end(first) - first)
        {
            let end = self.digits_end(first);
            numbers.push((first, end));
            links.push(ChainLink::Comma);
            first = self.skip_spaces(end + 1);
        }
        let plain = numbers.len();
        numbers.push((first, ordinal_end(first)?));
        loop {
            let &(begin, last_end) = numbers.last()?;
            let after = last_end + usize::from(dotted);
            let comma = self.at(after) == b',' && self.skip_spaces(after + 1) > after + 1;
            let before_word = after + usize::from(comma);
            let word = self.next_word(before_word);
            let joins = latin(word.word);
            let (link, next) = if word.begin > before_word && word.lowercase && joining.contains(&joins.as_str()) {
                let link = format!("{} {joins} ", self.str(after, before_word));
                (ChainLink::Word(link), self.skip_spaces(word.end))
            } else if comma {
                (ChainLink::Comma, self.skip_spaces(after + 1))
            } else if self.at(after) == b'/' {
                (ChainLink::Slash, after + 1)
            } else if self.at(after) == b'-' {
                (ChainLink::Range, after + 1)
            } else if self.has(after, "\u{2013}") {
                (ChainLink::Range, after + 3)
            } else {
                break;
            };
            if numbers.len() == 32 {
                return None;
            }
            let slash = matches!(link, ChainLink::Slash);
            let end = if let Some(end) = ordinal_end(next) {
                // A season without its last period goes on only with another one
                // (2019./20 i 2020./21), and behind years a day is another phrase
                // (2010., 5. i 6. svibnja)
                if !slash && (of_years || !dotted) && !is_year(self.str(next, end)) || slash && !dotted {
                    break;
                }
                dotted = true;
                end
            } else if slash && dotted && last_end - begin == 4 && !matches!(links.last(), Some(ChainLink::Slash)) {
                // 2009./10, 2005./06., in every season of a list (ISSUES.md I-164)
                let end = self.digits_end(next);
                let glued = self.is_word(end) || matches!(self.at(end), b'/' | b'-') || self.is_digit(end + 1);
                if !matches!(end - next, 2 | 4) || glued {
                    return None;
                }
                dotted = self.at(end) == b'.';
                end
            } else if slash && links.is_empty() {
                return None;
            } else {
                break;
            };
            links.push(link);
            numbers.push((next, end));
        }
        let commas = links.iter().filter(|link| matches!(link, ChainLink::Comma)).count();
        let slashes = links.iter().filter(|link| matches!(link, ChainLink::Slash)).count();
        let texts: Vec<&str> = numbers.iter().map(|&(begin, end)| self.str(begin, end)).collect();
        // (2005./06. is one of years too)
        let second = |k: usize| k > 0 && links[k - 1] == ChainLink::Slash && is_year(texts[k - 1]);
        let years = texts.iter().enumerate().all(|(k, text)| is_year(text) || second(k) && text.len() == 2);
        // A year and a day are two phrases: 2010., 5. i 6. svibnja
        let mixed = !years && texts.iter().any(|text| is_year(text));
        if commas + slashes == 0 || mixed || commas == links.len() && commas == 1 && !years {
            return None;
        }
        // (... 4. i 5.: each greater than the one before)
        let values = || texts.iter().map(|text| group_value(text));
        let ascending = || values().zip(values().skip(1)).all(|(left, right)| left < right);
        if plain > 0 && !(slashes == 0 && matches!(links.get(plain), Some(ChainLink::Word(_))) && ascending()) {
            return None;
        }
        let &(last, end) = numbers.last()?;
        Some(OrdinalChain { numbers: texts, links, years, last, end, dotted, plain: plain > 0 })
    }

    /// Whether a number of up to three digits stands at `pos` that a comma and a
    /// blank set off from the next one.
    fn is_plain_before_comma(self, pos: usize) -> bool {
        let end = self.digits_end(pos);
        (1..=3).contains(&(end - pos))
            && self.at(pos) != b'0'
            && self.at(end) == b','
            && self.skip_spaces(end + 1) > end + 1
            && self.is_digit(self.skip_spaces(end + 1))
    }

    /// Where the second of two dates without a year begins, written on to the first
    /// by a slash: 31.12./1.1. `end` is the end of the first one's month.
    pub(crate) fn next_date_after_slash(self, end: usize) -> Option<usize> {
        (self.at(end) == b'.' && self.at(end + 1) == b'/' && self.parse_day_month(end + 2).is_some()).then_some(end + 2)
    }

    /// The noun of a later ordinal that the one before `after` shares, across a
    /// conjunction and up to three words: krajem 19. i početkom 20. stoljeća,
    /// u 4. i u 12. tjednu (ISSUES.md I-151). As written.
    pub(crate) fn shared_noun(self, after: usize, joining: &[&str]) -> Option<&'a str> {
        let conjunction = self.next_word(after);
        if conjunction.begin == after || !joining.contains(&latin(conjunction.word).as_str()) {
            return None;
        }
        let mut pos = conjunction.end;
        for _ in 0..4 {
            let next = self.next_word(pos);
            if next.begin == pos {
                return None; // a mark
            }
            if self.is_digit(next.begin) {
                let end = self.digits_end(next.begin);
                let noun = self.noun_at(end + 1);
                let is_ordinal = pos != conjunction.end && end - next.begin <= 2 && self.at(end) == b'.';
                return (is_ordinal && noun.begin > end + 1 && noun.lowercase).then_some(noun.word);
            }
            if !next.lowercase {
                return None;
            }
            pos = next.end;
        }
        None
    }

    /// An ordinal that another one follows behind a preposition of direction, both of
    /// one noun: s 24. na 25. prosinca, iz 2. u 3. razred. The noun as written; `after`
    /// is the end of the first one's period.
    pub(crate) fn noun_of_next(self, after: usize, directions: &[&str]) -> Option<&'a str> {
        let direction = self.next_word(after);
        if direction.begin == after || !directions.contains(&latin(direction.word).as_str()) {
            return None;
        }
        let next = self.skip_spaces(direction.end);
        let end = self.digits_end(next);
        let noun = self.noun_at(end + 1);
        let is_ordinal = next > direction.end && (1..=2).contains(&(end - next)) && self.at(end) == b'.';
        (is_ordinal && noun.begin > end + 1 && noun.lowercase).then_some(noun.word)
    }

    /// Where the number of the counted phrase begins that the conjunction at `begin`
    /// joins to what follows it: s 1 retkom i 1 stupcem, sa 2 retka, 3 stupca i 1 ćelijom.
    /// The phrase is the number and up to three words written small.
    pub(crate) fn counted_before(self, begin: usize) -> Option<usize> {
        let mut pos = self.blanks_begin(begin);
        for _ in 0..3 {
            let word = self.prev_word(pos);
            if word.begin == word.end || self.is_digit(word.begin) || !self.lowercase_at(word.begin) {
                return None;
            }
            pos = word.begin;
            let end = self.blanks_begin(pos);
            let number = self.digits_begin(end);
            if number < end && end < pos {
                return (number == 0 || !self.is_word(number - 1) && !b".,:/-".contains(&self.at(number - 1)))
                    .then_some(number);
            }
        }
        None
    }

    /// The end of the spaces and tabs that begin at `pos`.
    pub(crate) fn skip_spaces(self, mut pos: usize) -> usize {
        while matches!(self.at(pos), b' ' | b'\t') {
            pos += 1;
        }
        pos
    }

    /// The start of the spaces and tabs that end at `pos`.
    pub(crate) fn blanks_begin(self, mut pos: usize) -> usize {
        while pos > 0 && matches!(self.at(pos - 1), b' ' | b'\t') {
            pos -= 1;
        }
        pos
    }

    /// The code point at position `i` (0 at the end or at an invalid byte).
    pub(crate) fn code_point_at(self, i: usize) -> u32 {
        let b = self.at(i);
        let len = match b {
            _ if i >= self.len() => return 0,
            0..0x80 => return u32::from(b),
            _ if b & 0xE0 == 0xC0 => 2,
            _ if b & 0xF0 == 0xE0 => 3,
            _ if b & 0xF8 == 0xF0 => 4,
            _ => return 0,
        };
        if i + len > self.len() {
            return 0;
        }
        let mut c = u32::from(b & (0x7F >> len));
        for k in 1..len {
            let cont = self.at(i + k);
            if cont & 0xC0 != 0x80 {
                return 0;
            }
            c = c << 6 | u32::from(cont & 0x3F);
        }
        c
    }

    /// Whether a lowercase letter stands at `i`.
    pub(crate) fn lowercase_at(self, i: usize) -> bool {
        is_lowercase_letter(self.code_point_at(i))
    }

    /// Whether a dash (U+2010 to U+2015) begins or ends at `pos` inside a run of letters, which
    /// it parts as the hyphen of the keyboard does: 1. lipnja–31. kolovoza, ponedjeljak–petak.
    /// Until 2026-12-29 *lipnja–31* was one word, and no month (ISSUES.md I-279).
    fn is_dash_edge(self, pos: usize, inside: bool) -> bool {
        let dash_at = |i: usize| matches!(self.0.as_bytes().get(i..i + 3), Some([0xE2, 0x80, 0x90..=0x95]));
        inside && (dash_at(pos) || pos >= 3 && dash_at(pos - 3))
    }

    /// The word before `start`; of a longer run of letters and digits than any word (a key,
    /// a dump) its last [`LONGEST_WORD`] bytes. Every number of such a run asks for what
    /// stands before it: until 2026-12-28 each got the whole run, and 54 KB of it kept the
    /// engine silent for 12 s (ISSUES.md I-223).
    pub(crate) fn prev_word(self, start: usize) -> Prev {
        let end = self.blanks_begin(start.min(self.len()));
        let mut begin = end;
        while begin > 0
            && end - begin < LONGEST_WORD
            && self.is_word(begin - 1)
            && !self.is_dash_edge(begin, begin < end)
        {
            begin -= 1;
        }
        while !self.0.is_char_boundary(begin) {
            begin += 1;
        }
        let (word, capital) = lowercase_first(self.str(begin, end));
        Prev { word, capital, begin, end, ahead: self.blanks_begin(begin) }
    }

    /// Whether a screen reader's item ends at `pos`: NVDA ends every one with two blanks, and
    /// its driver puts one more between two (stupac 2   350; Rezultat 1   poveznica). Two
    /// alone are typed by mistake too. A tab stands between two cells of a table.
    pub(crate) fn is_item_end(self, pos: usize) -> bool {
        self.at(pos) == b'\t' || self.bytes(pos.min(self.len()), (pos + 3).min(self.len())) == b"   "
    }

    /// The word at or behind `pos`, not longer than that of [`Text::prev_word`]; none where a
    /// screen reader's item ends there, since the next one says nothing about it (*Rezultat 1
    /// poveznica* was *rezultat jedna poveznica* until 2026-12-29; ISSUES.md I-268).
    pub(crate) fn next_word(self, pos: usize) -> Next<'a> {
        if self.is_item_end(pos) {
            return Next { word: "", begin: pos, end: pos, lowercase: false };
        }
        let begin = self.skip_spaces(pos);
        let mut end = begin;
        while end < self.len()
            && end - begin < LONGEST_WORD
            && self.is_word(end)
            && !self.is_dash_edge(end, end > begin)
        {
            end += 1;
        }
        while !self.0.is_char_boundary(end) {
            end -= 1;
        }
        Next { word: self.str(begin, end), begin, end, lowercase: self.lowercase_at(begin) }
    }

    /// Whether the period right before the number at `i` is that of an abbreviation behind
    /// which numbers stand: br.5, str.10, Slovenian št.5. It ends the clause then as it does
    /// with a blank. The number is a word by the time the clauses are found, and until
    /// 2026-12-29 a short one was taken for a file extension: *br.5* was *be er točka pet*
    /// and *br.15* was not (ISSUES.md I-258). A capitalized name keeps its period (BT.709).
    pub(crate) fn behind_abbreviation(self, i: usize) -> bool {
        #[rustfmt::skip]
        const ABBREVIATIONS: &[&str] = &[
            "br", "rbr", "str", "čl", "st", "toč", "tač", "tč", "odst", "ul", "tel", "mob", "faks", "fax", "god", "sv",
            "kat", "vol", "sl", "tab", "pog", "pogl", "min", "maks", "max", "odl", "knj", "izd", "zv", "pril", "cca",
            "št", "no", "nr",
        ];
        if i < 3 || self.at(i - 1) != b'.' {
            return false;
        }
        let word = self.prev_word(i - 1);
        // (not the number of a drawing: SK.19-ST.35)
        // (r.br.5, kč.br.123: br is nothing but broj; čl.5.st.2.)
        let apart = word.begin == 0
            || word.ahead < word.begin
            || latin(&word.word).eq_ignore_ascii_case("br")
            || word.begin > 1 && self.at(word.begin - 1) == b'.' && self.is_digit(word.begin - 2)
            || self.is_quotation(word.begin - 1)
            || b"\n([\"',;:/".contains(&self.at(word.begin - 1));
        apart && word.end == i - 1 && ABBREVIATIONS.contains(&latin(&word.word).to_lowercase().as_str())
    }

    /// Whether a day with its period stands before the word `month`: 5. sij 2026.
    pub(crate) fn is_behind_day(self, month: &Prev) -> bool {
        month.ahead > 1 && self.at(month.ahead - 1) == b'.' && self.is_digit(month.ahead - 2)
    }

    /// Whether a year of four digits follows the month that ends at `end`, also behind the
    /// period of an abbreviation: 5. jan 2026, 5. jan. 2026.
    pub(crate) fn is_before_year(self, end: usize) -> bool {
        let year = self.skip_spaces(end + usize::from(self.at(end) == b'.'));
        year > end && is_year(self.str(year, self.digits_end(year)))
    }

    /// The word before the clock time with a period that `prev`, a word that joins, stands
    /// behind: između in "između 8.00 i 16.00".
    pub(crate) fn before_joined_time(self, prev: &Prev) -> Option<Prev> {
        let is_part = |k: &usize| self.is_digit(*k) || self.at(*k) == b'.';
        let length = (0..prev.ahead).rev().take(6).take_while(is_part).count();
        let (hours, minutes) = self.str(prev.ahead - length, prev.ahead).split_once('.')?;
        let is_time = (1..=2).contains(&hours.len()) && minutes.len() == 2 && small_value(minutes) < 60;
        (is_time && small_value(hours) <= 24).then(|| self.prev_word(prev.ahead - length))
    }

    /// The word `first` with the parts that hyphens join to it, the last of which is what is
    /// counted: 2 e-poruke, 1. web-stranica, 3. glazbeno-scenski recital. Until 2026-12-29 the
    /// first one was asked: dva e-poruke (ISSUES.md I-280). Neither an ending (2 CD-a) nor
    /// what keeps its form (2 on-line tečaja) is one.
    pub(crate) fn whole_compound(self, first: Next<'a>) -> Next<'a> {
        let (begin, mut whole) = (first.begin, first);
        while !whole.word.is_empty() && self.at(whole.end) == b'-' && self.lowercase_at(whole.end + 1) {
            let part = self.next_word(whole.end + 1);
            // (3 CD-ova, 1 BTU-jev)
            let name = latin(part.word);
            let ending = name.len() <= 5 && ["ov", "ev", "je", "ji"].iter().any(|end| name.starts_with(end));
            if name.chars().count() < 3 || ending || ["line", "offline", "online", "puta"].contains(&name.as_str()) {
                break;
            }
            whole = Next { begin, ..part };
        }
        whole
    }

    /// Whether `word` only describes the noun behind it and keeps its form: 2 SMS poruke, 1 PDF
    /// datoteka, 2 web stranice (ISSUES.md I-280). Not a unit, which the caller knows, nor the
    /// code of a currency.
    pub(crate) fn is_modifier(self, word: &Next) -> bool {
        const MONEY: [&str; 9] = ["EUR", "USD", "HRK", "RSD", "BAM", "CHF", "GBP", "SIT", "DIN"];
        let letters = word.word.chars().count();
        let abbreviation = (2..=5).contains(&letters) && word.word.chars().all(|c| c.is_ascii_uppercase());
        let behind = self.at(word.end) == b' ';
        behind
            && (abbreviation && !MONEY.contains(&word.word) || ["web", "video", "audio", "online"].contains(&word.word))
    }

    /// The word at or behind `pos` that an ordinal counts, past the abbreviation of svjetski:
    /// 2. sv. rat, nakon 1. svj. rata, Slovenian po 2. sv. vojni (ISSUES.md I-232).
    pub(crate) fn noun_at(self, pos: usize) -> Next<'a> {
        let word = self.whole_compound(self.next_word(pos));
        if self.at(word.end) != b'.' || !["sv", "svj", "svjet", "svet"].contains(&latin(word.word).as_str()) {
            return word;
        }
        let noun = self.next_word(word.end + 1);
        if noun.lowercase && noun.word.chars().count() > 2 { noun } else { word }
    }

    /// A clock time at position `i`: h or hh, a colon, exactly two minute
    /// digits, optionally a colon and two second digits, and no digit after
    /// that ("12:30", "9:05", "12:30:45"). The end and the groups.
    pub(crate) fn parse_time(self, i: usize) -> Option<(usize, Vec<&'a str>)> {
        let hours_end = self.digits_end(i);
        let hours = self.str(i, hours_end);
        if !(1..=2).contains(&hours.len()) || group_value(hours) > 23 {
            return None;
        }
        let mut groups = Vec::with_capacity(3);
        let mut pos = hours_end;
        for part in 0..2 {
            if self.at(pos) != b':' {
                break;
            }
            let start = pos + 1;
            let end = self.digits_end(start);
            if end - start != 2 || group_value(self.str(start, end)) > 59 {
                break;
            }
            if part == 0 {
                groups.push(hours);
            }
            groups.push(self.str(start, end));
            pos = end;
        }
        (!groups.is_empty()).then_some((pos, groups))
    }

    /// The word before the ranges of times that stand before `prev`, a comma, a slash
    /// or a word joining the next range to them: ure in "ure 8.00-12.00 in
    /// 13.00-15.00".
    pub(crate) fn before_joined_times(self, prev: &Prev) -> Option<Prev> {
        let mut found: Option<Prev> = None;
        for _ in 0..8 {
            let prev = found.as_ref().unwrap_or(prev);
            let joined = ["i", "in", "и"].contains(&prev.word.as_str());
            let mark = prev.word.is_empty() && prev.end > 0 && matches!(self.at(prev.end - 1), b',' | b'/');
            let end = if joined { prev.ahead } else { prev.end - usize::from(mark) };
            // (8.00 - 12.00 i 13.00 - 16.00: a blank beside the dash)
            let is_blank = |k: usize| {
                self.at(k) == b' '
                    && (matches!(self.at(k + 1), b'-' | 0xE2) || k > 0 && matches!(self.at(k - 1), b'-' | 0x93))
            };
            let is_time = |k: &usize| {
                matches!(self.at(*k), b'0'..=b'9' | b'.' | b':' | b'-' | 0xE2 | 0x80 | 0x93) || is_blank(*k)
            };
            let length = (0..end).rev().take(24).take_while(is_time).count();
            if !(joined || mark) || length < 9 {
                break;
            }
            found = Some(self.prev_word(end - length));
        }
        found
    }

    /// The word before the numbers of two parts that stand before `prev`, a comma or a
    /// word joining the next one to them: točkama in "točkama 3.1., 3.2. i 3.3.".
    pub(crate) fn before_joined_decimal(self, prev: &Prev) -> Option<Prev> {
        let mut found: Option<Prev> = None;
        for _ in 0..16 {
            let prev = found.as_ref().unwrap_or(prev);
            let joined = ["i", "ili", "te", "in", "ali", "ter", "do", "и"].contains(&prev.word.as_str());
            let comma = prev.word.is_empty() && prev.end > 0 && self.at(prev.end - 1) == b',';
            let end = if comma { prev.end - 1 } else { prev.ahead };
            let is_part = |k: &usize| matches!(self.at(*k), b'0'..=b'9' | b'.');
            let length = (0..end).rev().take(8).take_while(is_part).count();
            if !(joined || comma) || !self.str(end - length, end).trim_end_matches('.').contains('.') {
                break;
            }
            found = Some(self.prev_word(end - length));
        }
        found
    }

    /// Whether one of the words before `i` is one of time by `is_time_word`: the
    /// word right before it, or across a colon, the verb to be and other days:
    /// Radno vrijeme: 8.00-16.00, Delovni čas je 8.00-16.00.
    pub(crate) fn behind_time_word(self, i: usize, is_time_word: impl Fn(&str) -> bool) -> bool {
        let prev = self.prev_word(i);
        let mut word = self.before_joined_times(&prev).unwrap_or(prev);
        for _ in 0..3 {
            let name = latin(&word.word);
            if is_time_word(&name) {
                return true;
            }
            let mark = if name.is_empty() && word.end > 0 { self.at(word.end - 1) } else { 0 };
            if mark == b'.' {
                // (pon. 8.00-16.00)
                let day = latin(&self.prev_word(word.end - 1).word);
                return (3..=4).contains(&day.len()) && is_time_word(&day);
            }
            let colon = mark == b':';
            if !colon && name != "je" {
                return false;
            }
            word = self.prev_word(if colon { word.end - 1 } else { word.begin });
        }
        false
    }

    /// Whether a dash or a hyphen before `i` joins it to a number: the third one of
    /// 5:15-5:45-6:15.
    fn behind_joined_number(self, i: usize) -> bool {
        (0..i).rev().take(3).find(|&k| self.behind_dash(k) == Some(i)).is_some_and(|dash| {
            let sign = ["%", "°", "°C", "°F"].iter().any(|sign| self.str(0, dash).ends_with(sign));
            dash > 0 && (sign || self.is_digit(dash - 1))
        })
    }

    /// Whether the two percentages of a range at `i` are the shares of a whole:
    /// together a hundred, and a word that begins with one of `stems` before them in
    /// the clause (Posjed lopte: 45%-55%, Rezultat referenduma 48%-52%).
    pub(crate) fn are_shares(self, i: usize, range: &UnitRange, stems: &[&str]) -> bool {
        let tenths = |number: &Decimal| {
            let fraction = format!("{:0<3}", number.fraction.unwrap_or(""));
            1000 * group_value(number.whole) + group_value(&fraction)
        };
        let whole = tenths(&range.left.0) + tenths(&range.right.0) == 100_000;
        if range.left.1.0.symbol != "%" || !whole {
            return false;
        }
        let mut word = self.prev_word(i);
        for _ in 0..8 {
            let name = latin(&word.word).to_lowercase();
            if !name.is_empty() && stems.iter().any(|stem| name.starts_with(stem)) {
                return true;
            }
            if !name.is_empty() {
                word = self.prev_word(word.begin);
                continue;
            }
            let Some(mark) = self.str(0, word.end).chars().next_back() else { break };
            if matches!(mark, '.' | '!' | '?' | ';' | '\n') {
                break;
            }
            word = self.prev_word(word.end - mark.len_utf8());
        }
        false
    }

    /// Two clock times with a colon that a dash or a hyphen written on to both
    /// joins, at `i`: 8:30–16:00, 08:00-16:00, 9:00-24:00 (ISSUES.md I-156). The
    /// groups of both and the end. Behind a letter the second is the offset of a
    /// time zone (T11:09-05:00), and more than two are no range (the score
    /// 20:15-18:22-21:19), but for two ranges: 8:00-12:00/16:00-20:00.
    pub(crate) fn clock_range(self, i: usize) -> Option<([Vec<&'a str>; 2], usize)> {
        let (range, end) = self.clock_pair(i).filter(|_| !self.after_letter(i) && !self.behind_joined_number(i))?;
        if self.behind_score(i) || range[0][0] == range[1][0] && range[1][1] <= range[0][1] {
            return None;
        }
        let goes_on = match self.at(end) {
            b':' => self.is_digit(end + 1),
            b'/' => self.is_digit(end + 1) && self.clock_pair(end + 1).is_none(),
            _ => self.behind_dash(end).is_some_and(|next| self.is_digit(next)),
        };
        (!goes_on).then_some((range, end))
    }

    /// Whether the number at `i` is one of a score: Rezultat setova 21:18-21:15, Setovi:
    /// 21:18-19:21, 28:25 (14:12-14:13).
    pub(crate) fn behind_score(self, i: usize) -> bool {
        let mut prev = self.prev_word(i);
        let bracket = prev.word.is_empty() && self.at(prev.end.wrapping_sub(1)) == b'(';
        if bracket || prev.word.is_empty() && self.at(prev.end.wrapping_sub(1)) == b':' {
            prev = self.prev_word(prev.end - 1);
        }
        const SCORES: [&str; 8] = ["rezultat", "set", "gem", "poluvr", "polčas", "četvrtin", "trećin", "tretjin"];
        let name = latin(&prev.word);
        let behind_score = bracket
            && self.is_digit(prev.begin)
            && self.at(prev.begin.wrapping_sub(1)) == b':'
            && self.parse_time(self.digits_begin(prev.begin - 1)).is_none();
        behind_score || SCORES.iter().any(|stem| name.starts_with(stem))
    }

    /// Two clock times with a dash or a hyphen between them, whatever stands around
    /// them.
    fn clock_pair(self, i: usize) -> Option<([Vec<&'a str>; 2], usize)> {
        let time_at = |pos: usize| {
            let midnight = self.has(pos, "24:00") && !self.is_digit(pos + 5) && self.at(pos + 5) != b':';
            self.parse_time(pos).or_else(|| midnight.then(|| (pos + 5, vec!["24", "00"])))
        };
        let (left_end, left) = time_at(i)?;
        let (end, right) = time_at(self.behind_dash(left_end)?)?;
        (left.len() == right.len() || self.at(left_end) != b'-').then_some(([left, right], end))
    }

    /// A date at position `i`: day 1-31, a period, month 1-12, a period, a
    /// year of two or four digits, and no digit after that ("7.10.2026",
    /// "07.10.26"). One space may follow each period, as the orthography
    /// writes it ("7. 10. 2026."). A period after the year is left in the
    /// text: it ends the sentence or the clause as usual. The other written
    /// forms of a date (slashes, hyphens, the year first, a Roman month)
    /// arrive here in this one (`dates::normalize()`).
    pub(crate) fn parse_date(self, i: usize) -> Option<(usize, [&'a str; 3])> {
        let mut groups = [""; 3];
        let mut pos = i;
        for (part, slot) in groups.iter_mut().enumerate() {
            let end = self.digits_end(pos);
            let group = self.str(pos, end);
            let value = group_value(group);
            let fits = match part {
                0 => group.len() <= 2 && (1..=31).contains(&value),
                1 => group.len() <= 2 && (1..=12).contains(&value),
                _ => group.len() == 2 || group.len() == 4,
            };
            if !fits {
                return None;
            }
            *slot = group;
            pos = end;
            if part < 2 {
                if self.at(pos) != b'.' {
                    return None;
                }
                pos += 1;
                if self.at(pos) == b' ' {
                    pos += 1;
                }
                if !self.is_digit(pos) {
                    return None;
                }
            }
        }
        // More groups after the year: an address or a version, not a date
        // (10.10.10.10, 1.12.10.3)
        if self.is_separator_between_digits(pos) {
            return None;
        }
        // Sastanak 5.10. 18:00: the hour
        if self.at(pos) == b':' && self.is_digit(pos + 1) {
            return None;
        }
        // Chrome 18.2.12, verzija 10.5.12 (with a year of four digits it is the
        // date of the version)
        if groups[2].len() == 2 && self.is_version(i) {
            return None;
        }
        Some((pos, groups))
    }

    /// A day and a month without a year at `pos`: 7.10., 7. 10., 05.03.;
    /// nothing when the numbers are no day and month or a year follows (the
    /// full date).
    pub(crate) fn parse_day_month(self, pos: usize) -> Option<DayMonth> {
        let day_end = self.digits_end(pos);
        let day = self.str(pos, day_end);
        if !(1..=2).contains(&day.len()) || self.at(day_end) != b'.' || !(1..=31).contains(&group_value(day)) {
            return None;
        }
        let month = day_end + 1 + usize::from(self.at(day_end + 1) == b' ');
        let month_end = self.digits_end(month);
        let digits = self.str(month, month_end);
        if !(1..=2).contains(&digits.len()) || self.at(month_end) != b'.' || !(1..=12).contains(&group_value(digits)) {
            return None;
        }
        let year = month_end + 1 + usize::from(self.at(month_end + 1) == b' ');
        // Koristim iOS 18.2.: a version at the end of a sentence
        let ends = !self.is_digit(year) || year > month_end + 1 && self.is_time_or_score(year);
        (ends && !(month == day_end + 1 && self.is_version(pos))).then_some(DayMonth { day_end, month, month_end })
    }

    /// Whether what a date can have behind it, so that it is no year, stands at
    /// `pos`: a clock time or a score (5.10. 18:00, 31.12. 24:00, 5.10. 18.00, 5.10.
    /// 28:25).
    pub(crate) fn is_time_or_score(self, pos: usize) -> bool {
        let end = self.digits_end(pos);
        if !(1..=2).contains(&(end - pos)) {
            return false;
        }
        let minutes_end = self.digits_end(end + 1);
        let minutes = group_value(self.str(end + 1, minutes_end));
        let time = self.at(end) == b'.' && minutes_end == end + 3 && minutes < 60 && {
            // (5.10. 18.11.: two dates)
            let dotted = self.at(minutes_end) == b'.' && (1..=12).contains(&minutes);
            group_value(self.str(pos, end)) <= 24 && !dotted && !self.is_separator_between_digits(minutes_end)
        };
        time || self.at(end) == b':' && self.is_digit(end + 1)
    }

    /// Whether a numeric date ends before `i`, so that the number there is the hour:
    /// 5.10. 18.00, 5. 10. 2026. 18.00.
    pub(crate) fn behind_date(self, i: usize) -> bool {
        let end = self.blanks_begin(i);
        let mut pos = end;
        for group in 0..3 {
            let blank = group > 0 && self.at(pos.wrapping_sub(1)) == b' ';
            let mark = pos - usize::from(blank);
            let dotted = self.at(mark.wrapping_sub(1)) == b'.';
            if end == i || !dotted && group > 0 {
                return false;
            }
            let digits_end = mark - usize::from(dotted);
            pos = self.digits_begin(digits_end);
            if pos == digits_end || digits_end - pos > 4 {
                return false;
            }
            let date = self.parse_date(pos).map(|(stop, _)| stop);
            let date = date.or_else(|| self.parse_day_month(pos).map(|date| date.month_end));
            if group > 0 && date.is_some_and(|stop| stop == end || stop + 1 == end) {
                return true;
            }
        }
        false
    }

    /// Where the digits begin that end at `end`.
    pub(crate) fn digits_begin(self, end: usize) -> usize {
        end - (0..end).rev().take_while(|&k| self.is_digit(k)).count()
    }

    /// The same for a short number: of a longer one its last sixteen digits.
    pub(crate) fn digits_begin_near(self, end: usize) -> usize {
        end - (0..end).rev().take(16).take_while(|&k| self.is_digit(k)).count()
    }

    /// Whether the digits that end at `end` are the beginning of something longer: a letter,
    /// a decimal, a time or another part of an identifier follows.
    pub(crate) fn after_digit_goes_on(self, end: usize) -> bool {
        !self.letters_at(end).is_empty()
            || matches!(self.at(end), b'.' | b',' | b':' | b'/' | b'-') && self.is_digit(end + 1)
    }

    /// Where the number begins whose letter `word` is: 5.a, 5a.
    pub(crate) fn lettered_number(self, word: &Prev) -> Option<usize> {
        let letter = word.word.chars().next_back().filter(|letter| letter.is_alphabetic())?;
        let mut end = word.end - letter.len_utf8();
        if end > 1 && end == word.begin && self.at(end - 1) == b'.' {
            end -= 1;
        } else if end == word.begin {
            return None;
        }
        Some(self.digits_begin(end)).filter(|&begin| begin < end && begin <= word.begin)
    }

    /// Two dates that a dash or a hyphen written on to both joins, at `i`:
    /// 5.10.-15.10., 1.9-30.9., 1.10.2026.–31.12.2026. (ISSUES.md I-156).
    pub(crate) fn date_range(self, i: usize) -> Option<DateRange<'a>> {
        // (5.10.24.–12.10.24.: a year of two digits, where the second date has one too)
        let same_year = |end: usize, year: &str| {
            let begin = self.behind_dash(end + usize::from(self.at(end) == b'.'));
            year.len() == 4 || begin.and_then(|begin| self.parse_date(begin)).is_some()
        };
        let whole = self.parse_date(i).filter(|&(end, groups)| same_year(end, groups[2]));
        let (left, end) = if let Some((end, groups)) = whole {
            (groups.to_vec(), end)
        } else {
            // (15. 3.–20. 3. 2024.: with a blank only before a period)
            let day_end = self.digits_end(i);
            let blank = self.at(day_end + 1) == b' ' && self.at(self.digits_end(day_end + 2)) == b'.';
            let month = day_end + 1 + usize::from(blank);
            let end = self.digits_end(month);
            let (day, name) = (self.str(i, day_end), self.str(month, end));
            let fits = self.at(day_end) == b'.'
                && (1..=2).contains(&day.len())
                && (1..=31).contains(&group_value(day))
                && (1..=2).contains(&name.len())
                && (1..=12).contains(&group_value(name));
            fits.then(|| (vec![day, name], end))?
        };
        let dotted = self.at(end) == b'.';
        let begin = self.behind_dash(end + usize::from(dotted))?;
        self.date_at(begin).then_some(DateRange { left, dotted, begin })
    }

    /// The hours with their unit that a dash or a hyphen joins, at `i`: 8h-16h,
    /// 7:30h-15:30h. The end of the first number and where the second begins.
    pub(crate) fn hours_range(self, i: usize) -> Option<(usize, usize)> {
        let hour = |pos: usize| {
            let end = self.digits_end(pos);
            let minutes = matches!(self.at(end), b':' | b'.') && self.digits_end(end + 1) == end + 3;
            let stop = if minutes { end + 3 } else { end };
            let is_hour = (1..=2).contains(&(end - pos)) && group_value(self.str(pos, end)) <= 24;
            (is_hour && self.letters_at(stop) == "h").then_some(stop)
        };
        let end = hour(i)?;
        let begin = self.behind_dash(end + 1)?;
        hour(begin).map(|_| (end, begin))
    }

    /// A date, with or without a year, at `pos`.
    pub(crate) fn date_at(self, pos: usize) -> bool {
        self.is_digit(pos) && (self.parse_date(pos).is_some() || self.parse_day_month(pos).is_some())
    }

    /// The period after the year of a date is the ordinal's, as the
    /// orthography writes it (10. 11. 2026.), and before a lowercase word it
    /// ends no sentence: "10.11.2026. godine", "od 1.12.2026. do 5.12.2026.",
    /// "Rođen je 10.11.1985. u Zagrebu" fell to the bottom of the voice and
    /// paused after the year. The same line as for "7. listopada"
    /// (`silent_dot_end()`). Returns the end of what the date takes, the
    /// period included when it is silent.
    pub(crate) fn date_period_end(self, end: usize, words: &mut String) -> usize {
        if self.at(end) != b'.' {
            return end;
        }
        let mut next = end + 1;
        while matches!(self.at(next), b' ' | b'\t') {
            next += 1;
        }
        if !self.lowercase_at(next) {
            return end;
        }
        if next == end + 1 {
            words.push(' ');
        }
        end + 1
    }

    /// A unit's sign at or after `pos` (spaces allowed): %, €, $, °, °C, °F,
    /// not glued to a letter. `celsius` is the scale's word in the language.
    pub(crate) fn unit_at(self, pos: usize, units: &'static [Unit; 4], celsius: &'static str) -> Option<UnitAt> {
        let pos = self.skip_spaces(pos);
        let (k, unit) = units.iter().enumerate().find(|(_, unit)| self.has(pos, unit.symbol))?;
        let mut end = pos + unit.symbol.len();
        let mut scale = "";
        // The degree's scale: °C, °F
        let ends_at = |pos: usize| self.letters_at(pos).is_empty() && !self.is_digit(pos);
        if k == 3 && end < self.len() && ends_at(end + 1) {
            scale = match self.at(end) {
                b'C' | b'c' => celsius,
                b'F' | b'f' => " Fahrenheita",
                _ => "",
            };
            end += usize::from(!scale.is_empty());
        }
        self.letters_at(end).is_empty().then_some((unit, end, scale))
    }

    /// A range whose two numbers have the same unit's sign, percent or degrees,
    /// at `i`: 5 °C–10 °C, 10%-20%, 17°–19°C (ISSUES.md I-167). As in every other
    /// range the dash is written on to both and the second number is the greater,
    /// also behind a minus: -10 °C–5 °C, -10 °C–-5 °C.
    pub(crate) fn unit_range(
        self,
        i: usize,
        units: &'static [Unit; 4],
        celsius: &'static str,
    ) -> Option<UnitRange<'a>> {
        if self.behind_joined_number(i) {
            return None;
        }
        let minus_at = |pos: usize| {
            // (–10 °C–5 °C: the en dash is written for the minus too)
            let long = self.has(pos, "\u{2212}") || self.has(pos, "\u{2013}");
            if long { 3 } else { usize::from(self.at(pos) == b'-') }
        };
        let below_zero = [1, 3].iter().any(|&n| {
            let joined = i > n && (self.after_letter(i - n) || self.is_digit(i - n - 1));
            i >= n && minus_at(i - n) == n && !joined
        });
        // (1000 °C-1200 °C)
        let number_at = |pos: usize| {
            let end = self.digits_end(pos);
            let whole = end - pos == 4 && self.at(pos) != b'0' && !self.is_separator_between_digits(end);
            self.decimal_at(pos)
                .or_else(|| whole.then(|| Decimal { whole: self.str(pos, end), comma: false, fraction: None, end }))
        };
        let left = number_at(i)?;
        let left_unit = self.unit_at(left.end, units, celsius)?;
        let begin = self.behind_dash(left_unit.1)?;
        let minus = minus_at(begin);
        let right = number_at(begin + minus)?;
        let right_unit = self.unit_at(right.end, units, celsius)?;
        let same = left_unit.0.symbol == right_unit.0.symbol
            && (left_unit.2 == right_unit.2 || left_unit.2.is_empty())
            && ["%", "°"].contains(&left_unit.0.symbol);
        let ascending = match (below_zero, minus > 0) {
            (false, false) => left.is_less(&right),
            (below_left, below_right) => below_left && (!below_right || right.is_less(&left)),
        };
        // (the angles 30°-60°-90°)
        let goes_on = self.behind_dash(right_unit.1).is_some_and(|next| self.is_digit(next));
        (same && ascending && !goes_on).then_some(UnitRange {
            left: (left, left_unit),
            right: (right, right_unit),
            minus: if minus > 0 { "minus " } else { "" },
        })
    }

    /// Where what a dash or a hyphen at `pos` joins to the text before it begins.
    pub(crate) fn behind_dash(self, pos: usize) -> Option<usize> {
        if self.has(pos, "\u{2013}") || self.has(pos, "\u{2014}") {
            Some(pos + 3)
        } else {
            (self.at(pos) == b'-').then_some(pos + 1)
        }
    }
}

/// The converted text. Bytes, because the converter takes back what it wrote
/// when a later number shows what it was (a minus, a currency's sign, the
/// letters of a cell's address).
#[derive(Default)]
pub(crate) struct Out(pub Vec<u8>);

impl Out {
    pub(crate) fn push_str(&mut self, text: &str) {
        self.0.extend_from_slice(text.as_bytes());
    }

    pub(crate) fn push(&mut self, byte: u8) {
        self.0.push(byte);
    }

    pub(crate) fn len(&self) -> usize {
        self.0.len()
    }

    /// The last byte, 0 when there is none.
    pub(crate) fn last(&self) -> u8 {
        self.0.last().copied().unwrap_or(0)
    }

    /// Takes `literal` back when the output ends in it.
    pub(crate) fn take_back(&mut self, literal: &[u8]) -> bool {
        let ends = self.0.ends_with(literal);
        if ends {
            self.0.truncate(self.0.len() - literal.len());
        }
        ends
    }

    /// A space after a letter or digit, before a word that replaces a sign.
    pub(crate) fn set_off(&mut self) {
        if self.0.len().checked_sub(1).is_some_and(|last| is_word(&self.0, last)) {
            self.push(b' ');
        }
    }

    /// Whether the byte at `i` belongs to a letter.
    pub(crate) fn is_letter(&self, i: usize) -> bool {
        is_word(&self.0, i) && !self.0[i].is_ascii_digit()
    }

    /// The length of the letters the output ends with.
    pub(crate) fn letters_at_end(&self) -> usize {
        (0..self.0.len()).rev().take_while(|&i| self.is_letter(i)).count()
    }

    pub(crate) fn trim_blanks(&mut self) {
        while matches!(self.0.last(), Some(b' ' | b'\t')) {
            self.0.pop();
        }
    }

    /// Whether a comma already ends what stands before a dash, a slash or a
    /// bracket at the end of the output: the telephone number's.
    pub(crate) fn is_behind_comma(&self) -> bool {
        let mut rest = &self.0[..];
        while let Some(shorter) = [" ", "\t", "-", "/", "(", "\u{2011}", "\u{2013}"]
            .iter()
            .find_map(|mark| rest.strip_suffix(mark.as_bytes()))
        {
            rest = shorter;
        }
        rest.ends_with(b",")
    }

    pub(crate) fn into_string(self) -> String {
        String::from_utf8(self.0).unwrap_or_else(|error| String::from_utf8_lossy(error.as_bytes()).into_owned())
    }
}

/// Whether the sign at `at` stands behind a comma or a semicolon between two numbers in
/// brackets: (0,-1), A(-3;-2).
fn is_coordinate(t: Text, at: usize) -> bool {
    if at < 2 || !matches!(t.at(at - 1), b',' | b';') || !t.is_digit(at - 2) {
        return false;
    }
    let near = at.saturating_sub(24);
    let bracket = (near..at).rev().find(|&k| !(t.is_digit(k) || matches!(t.at(k), b',' | b';' | b'.' | b'-')));
    bracket.is_some_and(|k| matches!(t.at(k), b'(' | b'[' | b'{'))
}

/// A minus glued to the number at `i` becomes the word: the hyphen-minus, the
/// minus sign or the en dash, after a space, a bracket, the sign of a
/// calculation (T=-5 °C, x<-5, 3*-2; ISSUES.md I-259) or at the start, so
/// that T-2, A-2 and 1991-2000 keep their hyphen (Pravopis 8.0, § 26: –10 °C;
/// SP 2001 mínus "temperatura ~ deset stopinj Celzija"; Hrvatski pravopis:
/// −5 °C).
pub(crate) fn read_glued_minus(t: Text, i: usize, out: &mut Out) {
    let sign = if i > 0 && t.at(i - 1) == b'-' {
        1
    } else if t.has_before(i, "\u{2212}") || t.has_before(i, "\u{2013}") {
        3
    } else {
        return;
    };
    let at = i - sign;
    let stands_apart = at == 0
        || t.blanks_begin(at) != at
        || t.is_quotation(at - 1)
        || b"\n([{\"':=<>|*+~/".contains(&t.at(at - 1))
        || ["≤", "≥", "≈", "≠", "×", "·"].iter().any(|sign| t.has_before(at, sign))
        || is_coordinate(t, at);
    if !stands_apart {
        return;
    }
    // set_off_from_letters() set the dash off
    let r = out.len() - usize::from(sign == 3 && out.last() == b' ');
    if r >= sign && out.0[r - sign..r] == *t.bytes(at, i) {
        out.0.truncate(r - sign);
        if !out.0.is_empty() {
            out.set_off();
        }
        out.push_str("minus ");
    }
}

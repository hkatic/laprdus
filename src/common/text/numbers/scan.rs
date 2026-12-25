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

/// Lowercases an initial capital (ASCII or Č Ć Đ Š Ž); true when there was one.
pub(crate) fn lowercase_first(word: &str) -> (String, bool) {
    let mut chars = word.chars();
    let lower = match chars.next() {
        Some(c) if c.is_ascii_uppercase() => Some(c.to_ascii_lowercase()),
        // The small letter is the next code point
        Some(c @ ('Č' | 'Ć' | 'Đ' | 'Š' | 'Ž')) => char::from_u32(c as u32 + 1),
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

/// What joins two ordinals of a chain.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum ChainLink {
    Comma,
    Slash,
    Range,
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
            ChainLink::Word(word) => format!(" {word} "),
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

/// The text a number stands in.
#[derive(Clone, Copy)]
pub(crate) struct Text<'a>(pub &'a str);

impl<'a> Text<'a> {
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
        word.is_empty()
            || self.times_end(pos).is_some()
            || !self.is_digit(pos + word.len())
                && (!spaced || units.iter().any(|units| units.contains(&word.to_ascii_lowercase().as_str())))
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
            && self.at(end) != b':')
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
        let right_begin = match self.at(left.end) {
            b'-' => left.end + 1,
            _ if self.has(left.end, "\u{2013}") || self.has(left.end, "\u{2014}") => left.end + 3,
            _ => return None,
        };
        // The days before a date's month: 15-20.3.
        if self.date_at(right_begin) {
            return None;
        }
        let right = self.decimal_at(right_begin)?;
        let behind = right.end;
        let goes_on = matches!(self.at(behind), b'-' | b'/' | b':' | b'\'')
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
        const CLASSES: [&str; 5] = ["razred", "odjel", "odelj", "odjelj", "oddel"];
        let letter = self.next_word(pos);
        let name = latin(letter.word);
        let class = self.next_word(letter.end);
        (name.len() == 1
            && (matches!(name.as_bytes()[0], b'a'..=b'h') || letter.word == "в")
            && class.begin > letter.end
            && class.lowercase
            && CLASSES.iter().any(|stem| latin(class.word).starts_with(stem)))
        .then_some(letter.end)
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
        let mut numbers = vec![(i, ordinal_end(i)?)];
        let mut links: Vec<ChainLink> = Vec::new();
        let mut dotted = true;
        while dotted {
            let after = numbers.last()?.1 + 1;
            let word = self.next_word(after);
            let joins = latin(word.word);
            let (link, next) = if self.at(after) == b',' && self.skip_spaces(after + 1) > after + 1 {
                (ChainLink::Comma, self.skip_spaces(after + 1))
            } else if self.at(after) == b'/' {
                (ChainLink::Slash, after + 1)
            } else if self.at(after) == b'-' {
                (ChainLink::Range, after + 1)
            } else if self.has(after, "\u{2013}") {
                (ChainLink::Range, after + 3)
            } else if word.begin > after && word.lowercase && joining.contains(&joins.as_str()) {
                (ChainLink::Word(joins), self.skip_spaces(word.end))
            } else {
                break;
            };
            let end = if let Some(end) = ordinal_end(next) {
                end
            } else if matches!(link, ChainLink::Slash) && links.is_empty() {
                // 2009./10, 2005./06.
                let end = self.digits_end(next);
                let year = numbers[0].1 - i == 4 && matches!(end - next, 2 | 4);
                if !year || self.is_word(end) || matches!(self.at(end), b'/' | b'-') || self.is_digit(end + 1) {
                    return None;
                }
                dotted = self.at(end) == b'.';
                end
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
        let years =
            texts.iter().enumerate().all(|(k, text)| is_year(text) || slashes == 1 && k == 1 && text.len() == 2)
                && is_year(texts[0]);
        // A year and a day are two phrases: 2010., 5. i 6. svibnja
        let mixed = !years && texts.iter().any(|text| is_year(text));
        if commas + slashes == 0 || mixed || commas == links.len() && commas == 1 && !years {
            return None;
        }
        let &(last, end) = numbers.last()?;
        Some(OrdinalChain { numbers: texts, links, years, last, end, dotted })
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
                let noun = self.next_word(end + 1);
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

    pub(crate) fn prev_word(self, start: usize) -> Prev {
        let end = self.blanks_begin(start.min(self.len()));
        let mut begin = end;
        while begin > 0 && self.is_word(begin - 1) {
            begin -= 1;
        }
        let (word, capital) = lowercase_first(self.str(begin, end));
        Prev { word, capital, begin, end, ahead: self.blanks_begin(begin) }
    }

    pub(crate) fn next_word(self, pos: usize) -> Next<'a> {
        let begin = self.skip_spaces(pos);
        let mut end = begin;
        while end < self.len() && self.is_word(end) {
            end += 1;
        }
        Next { word: self.str(begin, end), begin, end, lowercase: self.lowercase_at(begin) }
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
        (!self.is_digit(year) && !(month == day_end + 1 && self.is_version(pos))).then_some(DayMonth {
            day_end,
            month,
            month_end,
        })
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
        if k == 3 && end < self.len() && !self.is_word(end + 1) {
            scale = match self.at(end) {
                b'C' | b'c' => celsius,
                b'F' | b'f' => " Fahrenheita",
                _ => "",
            };
            end += usize::from(!scale.is_empty());
        }
        (!self.is_letter(end)).then_some((unit, end, scale))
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

/// A minus glued to the number at `i` becomes the word: the hyphen-minus, the
/// minus sign or the en dash, after a space, a bracket or at the start, so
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
        || matches!(t.at(at - 1), b'\n' | b'(' | b'[' | b'"' | b'\'' | b':');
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

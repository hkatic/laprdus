//! Numbers to words, and the text normalization around numbers: ordinals,
//! dates, clock times, telephone numbers, currency amounts, the addresses of
//! spreadsheet cells and the agreement of a number with its noun.
//!
//! The language gives the number words ([`cardinal::Numerals`]) and the
//! grammar ([`Grammar`]), both from its folder under `crate::languages`.
//! What is written the same way in every language is here.

pub(crate) mod cardinal;
mod cells;
mod currency;
mod dates;
mod formulas;
mod phone;
pub(crate) mod roman;
pub(crate) mod scan;
pub(crate) mod signs;
pub(crate) mod spacing;
#[cfg(test)]
mod tests;

use crate::language::Language;
use crate::text::addresses::mark_periods;
use crate::text::marks::LETTER_CODE_MARK;
use cardinal::Numerals;
use scan::{Out, Text, Unit, join_parts};
use std::borrow::Cow;
use std::collections::HashSet;

/// The one dot leader (U+2024): the number converter writes a period between
/// digits as it, and a host may carry such a period through a screen reader
/// as it ([`restore_carried_signs`]).
pub(crate) const DOT_LEADER: char = '\u{2024}';
const DOT_LEADER_STR: &str = "\u{2024}";
/// The other signs a host may carry so: the full width slash and percent, the
/// Arabic decimal separator (a comma), the hyphen that breaks no line, which is
/// U+2010 behind NVDA's Unicode normalization, and two that normalization leaves
/// alone (ISSUES.md I-198): the ring point (a degree sign; the ring above, which
/// it splits into a blank and a loose mark, is read too) and the raised dot (the
/// period between a number and a letter, and the one behind a number at the end of
/// a quotation).
const CARRIED_SLASH: char = '\u{FF0F}';
const CARRIED_PERCENT: char = '\u{FF05}';
const CARRIED_COMMA: char = '\u{066B}';
const CARRIED_DEGREES: [char; 2] = ['\u{2E30}', '\u{02DA}'];
const CARRIED_LETTER_PERIOD: char = '\u{2E33}';
const CARRIED_HYPHENS: [char; 2] = ['\u{2010}', '\u{2011}'];

/// The text with the signs of its numbers as they were written, so that every
/// number rule (dates, clock times, decimals, thousands, ranges, ordinals) and
/// the dictionaries see what the page says.
///
/// NVDA processes the symbols of a text before any synthesizer gets it. Its
/// Slovenian table turns a period between digits into a space (18.11.2026
/// reached the engine as "18 11 2026") and a decimal comma into the word
/// *celih*; every table drops, with the punctuation off, the slash of
/// 2023./2024., the period of *1., 2. i 3. razred* and the signs of
/// 10%-20%, and says *minus* for the hyphen of 10.-15. svibnja (ISSUES.md I-196).
/// No table of NVDA names the signs above, so the NVDA add-on writes one of
/// them for a sign NVDA would take away (`globalPlugins/laprdus/_signs.py` and
/// `_speechFilter.py`), with Laprdus's own NVDA driver and with its SAPI5
/// voices alike. Where no number is concerned they are left as they are.
pub(crate) fn restore_carried_signs(text: &str) -> Cow<'_, str> {
    let carried = |c: char| {
        matches!(c, DOT_LEADER | CARRIED_LETTER_PERIOD | CARRIED_SLASH | CARRIED_PERCENT | CARRIED_COMMA)
            || CARRIED_DEGREES.contains(&c)
            || CARRIED_HYPHENS.contains(&c)
    };
    let joined = signs::join_fractions(text);
    if !joined.contains(carried) {
        return joined;
    }
    let text = &*joined;
    // What a period at the end of a clause or a quotation stands before (1., 2. i 3., 10.-15. svibnja,
    // „do 18.2.“); a blank is what NVDA makes of the quotation mark
    let ends = |c: char| {
        matches!(c, ',' | ';' | ':' | '!' | '?' | ']' | '}' | '“' | '‘' | '«' | '»' | '‹' | '›' | '-' | '\u{2013}')
            || CARRIED_HYPHENS.contains(&c)
            || c.is_whitespace()
    };
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    // Where a carried period writes a word on to a number
    let mut glued = Vec::new();
    while let Some(c) = chars.next() {
        let next = chars.peek().copied().unwrap_or(' ');
        let behind = out.chars().next_back().unwrap_or(' ');
        let digit_behind = behind.is_ascii_digit();
        let number_behind = || out.trim_end_matches([' ', '\u{A0}']).ends_with(|c: char| c.is_ascii_digit());
        // (I., II. i III. razred, XIX./XX. stoljeće; u 18. st., kada)
        let numeral_behind = || {
            let word = out.rsplit(|c: char| !c.is_alphanumeric()).next();
            word.is_some_and(|word| roman::value_of(word).is_some() || ["st", "stolj", "ст", "стољ"].contains(&word))
        };
        // „Imam ih 5.“ rekao je: that a quotation ends there says that the number is a cardinal.
        // NVDA makes a blank of the mark, so it is put back
        let closed = c == CARRIED_LETTER_PERIOD && !next.is_alphanumeric() && (digit_behind || numeral_behind());
        out.push(match c {
            // 18.11.2026, and the period of an ordinal: 1., 2. i 3., 2023./2024.,
            // 10.-15. svibnja, 7.listopada, 5.a
            DOT_LEADER if digit_behind && (next.is_ascii_digit() || next == CARRIED_SLASH || ends(next)) => '.',
            DOT_LEADER if (matches!(next, '/' | CARRIED_SLASH) || ends(next)) && numeral_behind() => '.',
            DOT_LEADER | CARRIED_LETTER_PERIOD if digit_behind && next.is_alphabetic() => {
                // 1.º and 2.ª are ordinals in Spanish, and nowhere a file name
                if next.is_lowercase() && !matches!(next, 'º' | 'ª') {
                    glued.push(out.len());
                }
                '.'
            }
            CARRIED_LETTER_PERIOD if closed => '.',
            CARRIED_COMMA if digit_behind && next.is_ascii_digit() => ',',
            // 24/7, 2023./2024., 5.a/5.b
            CARRIED_SLASH
                if (behind == '.' || behind.is_alphanumeric())
                    && (next.is_ascii_digit() || matches!(next, 'I' | 'V' | 'X')) =>
            {
                '/'
            }
            CARRIED_PERCENT if number_behind() => '%',
            _ if CARRIED_DEGREES.contains(&c) && number_behind() => '\u{B0}',
            // 10%-20%, 10.-15., €-30
            _ if CARRIED_HYPHENS.contains(&c)
                && next.is_ascii_digit()
                && (digit_behind || matches!(behind, '.' | '%' | '\u{B0}' | '€' | '$' | '£')) =>
            {
                '-'
            }
            _ => c,
        });
        if closed {
            out.push('\u{201C}');
        }
    }
    // The period of a file name (125.pdf) belongs to no ordinal: it was carried
    // because only the engine knows the two apart, and with the punctuation off
    // it is not spoken
    for &period in glued.iter().rev() {
        let digits = out[..period].bytes().rev().take_while(u8::is_ascii_digit).count();
        if silent_dot_end(Text::new(&out), period - digits, period).is_none() {
            out.replace_range(period..=period, " ");
        }
    }
    Cow::Owned(out)
}

/// The names of the programs, systems and standards behind which a version
/// stands in `text` (iOS 18.2., Windows 8.1.), each as `rewrite` leaves it.
///
/// The numbers are read after the pronunciation dictionaries, and those rewrite
/// many of these names (iOS is *AjOEs* by then, and with an entry of the user's
/// Claude may be *Klod*), so [`Text::is_version`] did not know them, and at the
/// end of a sentence the version was read as a date (ISSUES.md I-193).
///
/// Only the last words before each version are rewritten, all of them in one go.
/// Until 2026-12-28 it was the whole text before each: 5 s for 200 KB with many
/// versions, in which nothing was heard and no stop had an effect (ISSUES.md I-203).
pub(crate) fn versioned_programs(text: &str, rewrite: impl Fn(&str) -> String) -> Vec<String> {
    /// More words than an entry has that rewrites the name of a program
    const WORDS: usize = 8;
    const LONGEST: usize = 200;
    /// Between the pieces: no blank, no letter, and in no text
    const SEPARATOR: char = '\u{1E}';
    let t = Text::new(text);
    let mut pieces: Vec<&str> = Vec::new();
    let mut known = HashSet::new();
    let mut i = 0;
    while i < t.len() {
        if !t.is_digit(i) {
            i += 1;
            continue;
        }
        let end = t.digits_end(i);
        if t.at(end) == b'.' && t.is_digit(end + 1) && t.is_version(i) {
            let far = (i.saturating_sub(LONGEST)..=i).find(|&pos| text.is_char_boundary(pos)).unwrap_or(i);
            let near = t.str(far, i);
            let mut blanks = near.trim_end().rmatch_indices(char::is_whitespace);
            let piece = blanks.nth(WORDS - 1).map_or(near, |(blank, _)| &near[blank..]);
            if known.insert(piece) {
                pieces.push(piece);
            }
        }
        i = end;
        while t.is_separator_between_digits(i) {
            i = t.digits_end(i + 1);
        }
    }
    if pieces.is_empty() {
        return Vec::new();
    }
    let separator = SEPARATOR.to_string();
    let rewritten = rewrite(&pieces.join(&separator));
    let mut names: Vec<String> = Vec::new();
    for (written, rewritten) in pieces.iter().zip(rewritten.split(SEPARATOR)) {
        if let Some(name) = rewritten.split_whitespace().next_back()
            && written.split_whitespace().next_back() != Some(name)
            && !names.iter().any(|n| n == name)
        {
            names.push(name.to_owned());
        }
    }
    names
}

/// The text with every other space made an ordinary blank, one for one: the
/// no-break space of a web page (7. listopada, 1 000 000, 091 234 5678), the
/// narrow no-break, thin and figure spaces of typesetters. So the rules of the
/// numbers need to know the blank alone.
///
/// Until 2026-12-25 (I-121) some rules knew three of these spaces, and to the
/// others they were letters, as every character that is not ASCII is
/// (`scan::is_word()`): with a no-break space *do 7. listopada* was *do sedam.
/// listopada*. The ends of lines stay what they are.
fn ordinary_blanks(text: &str) -> Cow<'_, str> {
    let other = |c: char| !c.is_ascii() && c.is_whitespace() && !matches!(c, '\u{85}' | '\u{2028}' | '\u{2029}');
    if text.contains(other) { Cow::Owned(text.replace(other, " ")) } else { Cow::Borrowed(text) }
}

/// What the number converter asks of a language: its number words and the
/// grammar of a number in a sentence. `r` is the reader of the language, for
/// the words of a number.
pub(crate) trait Grammar: Sync {
    /// The number words.
    fn numerals(&self) -> &'static Numerals;

    /// The nouns of the unit signs: %, €, $, °.
    fn units(&self) -> &'static [Unit; 4];

    /// The country code of a domestic telephone number.
    fn home_country(&self) -> &'static str;

    /// The decimal comma read by name, with the spaces around it.
    fn decimal_comma(&self) -> &'static str;

    /// The language's own constructs at the number at `i`: a minus, a date
    /// in its case, a range, thousands with spaces, a number compounded with
    /// a word, a unit's noun. Writes the words and returns the end of what
    /// it read, or nothing to leave the number to the shared paths.
    fn number_at(&self, r: &NumberReader, t: Text, i: usize, out: &mut Out) -> Option<usize>;

    /// The last word of a number's words agrees with what the number in
    /// [start, end) counts.
    fn agree(&self, t: Text, start: usize, end: usize, words: &mut String);

    /// The ordinal for the number in [start, end) before a lowercase word, in
    /// the case the sentence asks for; empty to keep the cardinal. `after` is
    /// the position after the number's period.
    fn ordinal_before(&self, r: &NumberReader, t: Text, start: usize, end: usize, after: usize) -> String;

    /// A date of day, month and year, read without the separators.
    fn date_to_words(&self, r: &NumberReader, groups: &[&str; 3]) -> String;

    /// The hours, minutes or seconds of a clock time, in the form the clock
    /// asks for.
    fn clock_part(&self, _part: &mut String) {}

    /// Whether the period after a date's year before a lowercase word is the
    /// ordinal's and ends no sentence.
    fn date_takes_its_period(&self) -> bool {
        false
    }

    /// Whether the word at `next`, behind the number at `start` and its period,
    /// is a command, before which the number is that of a step and counts
    /// nothing: 1. otvorite aplikaciju. The period then ends the clause, as
    /// before a capital.
    fn is_command(&self, _t: Text, _start: usize, _next: usize) -> bool {
        false
    }

    /// The text with the abbreviations written out that a number is read by and the Roman
    /// numerals as numbers, before anything reads its numbers: iz XVIII. st. is iz 18.
    /// stoljeća.
    fn write_out<'a>(&self, _r: &NumberReader, text: &'a str) -> Cow<'a, str> {
        Cow::Borrowed(text)
    }

    /// The words by which a range written with blanks around its dash is known
    /// (`spacing`); nothing where the language leaves such a dash as it is.
    fn range_words(&self) -> Option<&'static spacing::RangeWords> {
        None
    }

    /// The words of the signs ½, ², ‰ (`signs`); nothing where the language leaves them out.
    fn sign_words(&self) -> Option<&'static signs::SignWords> {
        None
    }

    /// The text with its square and cubic metres in words, before `sign_words()` reads the
    /// signs one by one; nothing where the language leaves them to it.
    fn write_metres<'a>(&self, text: &'a str) -> Cow<'a, str> {
        Cow::Borrowed(text)
    }

    /// The words of a range of amounts whose currency stands before the first
    /// (€5–10); nothing where the language has none for it.
    fn currency_range(&self, _r: &NumberReader, _t: Text, _start: usize, _range: &PriceRange) -> Option<String> {
        None
    }

    /// Whether the shared path reads a period between groups of three digits
    /// as the thousands separator. (A language may also read it so in
    /// `number_at`.)
    fn groups_thousands_by_period(&self) -> bool {
        false
    }

    /// Whether a number with a decimal comma is read by `decimal` and not
    /// with the comma's name.
    fn names_decimals(&self) -> bool {
        false
    }

    /// A whole amount of money with the noun of its currency; the amount
    /// begins at `start`.
    fn currency_amount(&self, r: &NumberReader, t: Text, start: usize, whole: &str, unit: &Unit) -> String;

    /// A number with a decimal comma, in words.
    fn decimal(&self, r: &NumberReader, whole: &str, fraction: &str) -> String;

    /// The whole text with its numbers in words, for a language that reads
    /// its numbers by rules of its own; `by_digit` in the digit mode. `None`
    /// leaves the text to the shared paths.
    fn read_text(&self, _text: &str, _by_digit: bool) -> Option<String> {
        None
    }

    /// A number written with digits alone, in words, for a language whose
    /// number words the shared [`Numerals`] cannot describe.
    fn cardinal(&self, _number: &str) -> Option<String> {
        None
    }
}

/// A range of amounts of one currency: the whole numbers and what stands behind
/// the decimal comma, if anything does.
pub(crate) struct PriceRange<'a> {
    pub left: (&'a str, Option<&'a str>),
    pub right: (&'a str, Option<&'a str>),
    pub unit: &'static Unit,
}

/// Reads the numbers of a text in one language.
#[derive(Clone, Copy)]
pub struct NumberReader {
    language: Language,
    grammar: &'static dyn Grammar,
    numerals: &'static Numerals,
}

impl NumberReader {
    pub fn new(language: Language) -> Self {
        let grammar = crate::languages::rules(language).numbers();
        NumberReader { language, grammar, numerals: grammar.numerals() }
    }

    pub fn language(&self) -> Language {
        self.language
    }

    /// The nouns of the unit signs in the language: %, €, $, °.
    fn units(&self) -> &'static [Unit; 4] {
        self.grammar.units()
    }

    /// The language's own constructs at the number at `i`.
    fn number_at(&self, t: Text, i: usize, out: &mut Out) -> Option<usize> {
        self.grammar.number_at(self, t, i, out)
    }

    /// The last word of a number's words agrees with what the number in
    /// [start, end) counts.
    fn agree(&self, t: Text, start: usize, end: usize, words: &mut String) {
        self.grammar.agree(t, start, end, words);
    }

    /// "12:30" -> dvanaest trideset, "9:05" -> devet nula pet, with a short
    /// pause where the colon stood, so that the hours, minutes and seconds
    /// are told apart.
    pub(crate) fn time_to_words(&self, groups: &[&str]) -> String {
        join_parts(groups.iter().enumerate().map(|(k, group)| {
            let mut part = if k == 0 { self.number_to_words(group) } else { self.digit_group_to_words(group) };
            self.grammar.clock_part(&mut part); // the hour and the minute: dve trideset
            part
        }))
    }

    /// "7.10.2026" -> sedmog desetog dvije tisuće dvadeset šeste. Slovenian
    /// reads a date in the genitive, which does not depend on the sentence:
    /// sedmega desetega dva tisoč šestindvajset (Jezikovna svetovalnica, ZRC
    /// SAZU: "šestega julija dva tisoč deset").
    pub(crate) fn date_to_words(&self, groups: &[&str; 3]) -> String {
        self.grammar.date_to_words(self, groups)
    }

    /// A time or date at position `i`, read without the separators; the end
    /// of what was consumed.
    fn convert_time_or_date(&self, t: Text, i: usize, out: &mut Out) -> Option<usize> {
        if let Some((end, groups)) = t.parse_time(i) {
            out.push_str(&self.time_to_words(&groups));
            return Some(end);
        }
        let (mut end, groups) = t.parse_date(i)?;
        let mut words = self.date_to_words(&groups);
        if self.grammar.date_takes_its_period() {
            end = t.date_period_end(end, &mut words);
        }
        out.push_str(&words);
        Some(end)
    }

    /// Words for a group of digits: every leading zero is "nula", the rest is
    /// one number ("007" -> "nula nula sedam", "000" -> "nula nula nula").
    pub(crate) fn digit_group_to_words(&self, group: &str) -> String {
        if let &[digit] = group.as_bytes() {
            return self.digit_name(digit).to_owned(); // 3.2: tri pika dve
        }
        let zeros = group.bytes().take_while(|&b| b == b'0').count().min(group.len().saturating_sub(1));
        format!("{}{}", format!("{} ", self.zero_word()).repeat(zeros), self.number_to_words(&group[zeros..]))
    }

    /// The digits after a decimal comma: up to two as one number, more one by
    /// one ("3,14" -> četrnaest, "3,14159" -> jedan četiri jedan pet devet),
    /// leading zeros each as "nula".
    pub(crate) fn decimal_fraction(&self, fraction: &str) -> String {
        let zeros = fraction.bytes().take_while(|&b| b == b'0').count().min(fraction.len().saturating_sub(1));
        let rest = &fraction[zeros..];
        let mut words: Vec<String> = vec![self.zero_word().to_owned(); zeros];
        match rest.as_bytes() {
            &[digit] => words.push(self.digit_name(digit).to_owned()), // 3.2, 3.02
            [_, _] => words.push(self.number_to_words(rest)),
            digits => words.extend(digits.iter().map(|&digit| self.digit_name(digit).to_owned())),
        }
        words.join(" ")
    }

    /// The digits of a number, each by its name.
    fn digit_names(&self, digits: &str) -> String {
        digits.bytes().map(|digit| self.digit_name(digit)).collect::<Vec<_>>().join(" ")
    }

    /// The separator itself, as the front end will read it. A period between
    /// digits becomes the one dot leader (U+2024) glued to the digits on both
    /// sides: the clause splitter does not know it, so it stays inside the
    /// clause, and the front end names it in the voice's language (točka /
    /// tačka). A period itself would be the end of a clause there, as every
    /// period in the text that is not a decimal point or part of a file name
    /// now is. The decimal comma is "zarez" in every language, so the word is
    /// written here; a comma in the text would otherwise be a clause
    /// break. Slovenian reads the decimal comma as "vejica" (and the front end
    /// names the dot leader "pika").
    pub(crate) fn separator_words(&self, separator: u8) -> &'static str {
        match separator {
            b'.' => DOT_LEADER_STR,
            _ => self.grammar.decimal_comma(),
        }
    }

    /// Reads a hexadecimal number (`Text::hexadecimal_end()`) character by character,
    /// as the code of an error is dictated: 0x80070005 is nula x osam nula nula sedam
    /// ... Its letters are marked as those of a designation. Until 2026-12-26 its x was
    /// taken for that of 2x, and the rest for a number (ISSUES.md I-179).
    fn read_hexadecimal(&self, t: Text, i: usize, out: &mut Out) -> Option<usize> {
        let end = t.hexadecimal_end(i)?;
        for k in i..end {
            if k > i {
                out.push(b' ');
            }
            if t.is_digit(k) {
                out.push_str(self.digit_name(t.at(k)));
            } else {
                out.push(t.at(k).to_ascii_uppercase());
                out.push_str(LETTER_CODE_MARK.encode_utf8(&mut [0; 4]));
            }
        }
        Some(end)
    }

    /// Convert all numbers in text to words (whole number mode): "123" ->
    /// "sto dvadeset tri".
    pub fn convert_numbers(&self, text: &str) -> String {
        self.convert_numbers_with(text, &[])
    }

    /// The same in a text whose program names a pronunciation dictionary has
    /// rewritten: `programs` are the names as they are written now, behind which
    /// a number is a version ([`versioned_programs`]).
    pub(crate) fn convert_numbers_with(&self, text: &str, programs: &[String]) -> String {
        let text = &*ordinary_blanks(text);
        if let Some(read) = self.grammar.read_text(text, false) {
            return read;
        }
        // 65 m², 10 €/m²
        let text = &*self.grammar.write_metres(text);
        // 1½, CO₂
        let signs = self.grammar.sign_words().map(|words| signs::write_out(text, words));
        let text = signs.as_deref().unwrap_or(text);
        // www.zagreb.hr: its periods end no sentence
        let text = &*mark_periods(text);
        // A date written with slashes, hyphens, the year first or a Roman
        // month is read as the dotted one
        let text = &*dates::normalize(text);
        // 5-3=2
        let text = &*formulas::write_minus(text);
        // (first, while the months of a line in capitals are still in capitals: a line with a
        // small letter is none, and its VI and I are numbers; ISSUES.md I-263)
        let text = &*self.grammar.write_out(self, text);
        // (15. 3. – 20. 3., 08-16h, 1:25 000)
        let closed = self.grammar.range_words().and_then(|words| spacing::close(Text(text, programs), words));
        let text = closed.as_deref().unwrap_or(text);
        let t = Text(text, programs);
        let length = t.len();
        let mut out = Out(Vec::with_capacity(length * 2));
        let mut i = 0;
        let mut after_number = false;

        while i < length {
            // Non-digit text is appended unchanged, set off from a number it
            // is glued to ("20:03h", "2x")
            let text_start = i;
            while i < length && !t.is_digit(i) {
                i += 1;
            }
            if i > text_start {
                if after_number && t.is_letter(text_start) {
                    out.push(b' ');
                }
                out.0.extend_from_slice(t.bytes(text_start, i));
            }
            if i >= length {
                break;
            }
            if t.behind_abbreviation(i) {
                out.push(b' '); // br.5
            }

            cells::mark_cell_address(t, i, &mut out);
            if let Some(end) = self.read_hexadecimal(t, i, &mut out) {
                i = end;
                after_number = true;
                continue;
            }
            if let Some(end) = currency::convert(self, t, i, &mut out, false) {
                i = end;
                after_number = true;
                continue;
            }
            set_off_from_letters(&mut out, is_compound(t, i));
            after_number = true;

            if let Some(end) = phone::convert(self, t, i, &mut out, false) {
                i = end;
                continue;
            }

            // What a language reads in its own way: a minus, the hours after
            // ob, a range, a date without a year, thousands with spaces,
            // 2-krat and 2-letni, a unit's noun
            if let Some(end) = self.number_at(t, i, &mut out) {
                i = end;
                continue;
            }

            // A clock time or a date is read as such, without the separators:
            // the colon of "12:30" and the periods of "7.10.2026." are silent.
            if let Some(end) = self.convert_time_or_date(t, i, &mut out) {
                i = end;
                continue;
            }

            // Slovenian writes a period between the groups of three digits of
            // a large number (132.457: sto dvaintrideset tisoč štiristo
            // sedeminpetdeset; Slovenski pravopis 2001, § 253), so such a
            // number is read whole. A period before fewer digits (3.14) is the
            // decimal point, read by name, as below.
            if self.grammar.groups_thousands_by_period() && t.at(i) != b'0' && !t.is_ip_address(i) {
                let first_end = t.digits_end(i);
                let mut end = first_end;
                while end + 3 < length && t.at(end) == b'.' && t.digits_end(end + 1) == end + 4 {
                    end += 4;
                }
                if end > first_end
                    && first_end - i <= 3
                    && !t.is_separator_between_digits(end)
                    && !t.is_colon_in_number(end)
                {
                    let digits: String = t.str(i, end).chars().filter(char::is_ascii_digit).collect();
                    let mut words = self.number_to_words(&digits);
                    self.agree(t, i, end, &mut words);
                    out.push_str(&words);
                    i = end;
                    continue;
                }
            }

            // Each leading zero becomes "nula ", set off from a preceding
            // letter but glued to a separator ("25:00" must stay one token)
            while t.at(i) == b'0' && t.is_digit(i + 1) {
                out.set_off();
                out.push_str(self.zero_word());
                out.push(b' ');
                i += 1;
            }

            let num_start = i;
            i = t.digits_end(i);
            let number = t.str(num_start, i);

            // "7. listopada", "1990. godine": the period is silent, and the
            // ordinal is read in the case the noun and the preposition show
            // (sedmog listopada, prvo mjesto, na prvem mestu)
            let is_step = |end: &usize| {
                let next = t.skip_spaces(*end);
                next > *end && self.grammar.is_command(t, num_start, next)
            };
            if let Some(end) = silent_dot_end(t, num_start, i).filter(|end| !is_step(end)) {
                let ordinal = self.grammar.ordinal_before(self, t, num_start, i, end);
                out.push_str(&if ordinal.is_empty() { self.number_to_words(number) } else { ordinal });
                if !matches!(t.at(end), b' ' | b'\t') {
                    out.push(b' '); // "7.listopada"
                }
                i = end;
                continue;
            }

            let mut words = self.number_to_words(number);
            if !words.is_empty() {
                self.agree(t, num_start, i, &mut words);
                out.push_str(&words);
            }

            // Digits after a period or comma glued to the number. A period is
            // read by name and every group of digits as a whole number, as
            // synthesizer B reads it ("1.317" -> jedan.tristo sedamnaest,
            // "3.14" -> tri.četrnaest, "192.168.1.1" and "2.0.1" group by
            // group), leading zeros each as "nula" ("3.05" -> tri.nula pet).
            // One comma is the decimal comma (synthesizer B's rule for
            // Croatian): up to two digits after it are read as one number,
            // more are read one by one ("3,14" -> tri zarez četrnaest,
            // "3,14159" -> tri zarez jedan četiri jedan pet devet); with two
            // or more commas every group is a whole number. In a phone number
            // spelled out digit by digit the comma is a pause between the
            // groups.
            if is_grouping_comma(t, i) {
                out.push_str(", ");
                i += 1;
                continue;
            }
            let mut separators = 0;
            let mut k = i;
            while t.is_separator_between_digits(k) {
                separators += 1;
                k = t.digits_end(k + 1);
            }
            while t.is_separator_between_digits(i) {
                let separator = t.at(i);
                let group_end = t.digits_end(i + 1);
                let group = t.str(i + 1, group_end);
                if self.grammar.names_decimals() && separator == b',' && separators == 1 && i > num_start {
                    // tri cele štirinajst: the whole part was already written
                    let whole = t.str(num_start, i);
                    out.0.truncate(out.len().saturating_sub(self.number_to_words(whole).len()));
                    out.push_str(&self.grammar.decimal(self, whole, group));
                } else {
                    out.push_str(self.separator_words(separator));
                    if separator == b'.' || separators >= 2 {
                        out.push_str(&self.digit_group_to_words(group));
                    } else {
                        out.push_str(&self.decimal_fraction(group));
                    }
                }
                i = group_end;
            }
            // A period before a small letter ends no sentence, as behind a date
            // (date_period_end()): u verziji 8.1. dodano je, vidi 4.3.2. ovog
            if separators > 0
                && t.at(last_separator(t, i)) == b'.'
                && t.at(i) == b'.'
                && matches!(t.at(i + 1), b' ' | b'\t')
                && t.lowercase_at(t.skip_spaces(i + 1))
            {
                i += 1;
            }
        }
        out.into_string()
    }

    /// Convert all numbers in text to words digit by digit: "123" -> "jedan
    /// dva tri".
    pub fn convert_digits(&self, text: &str) -> String {
        self.convert_digits_with(text, &[])
    }

    /// The same with the names of programs, as [`Self::convert_numbers_with`].
    pub(crate) fn convert_digits_with(&self, text: &str, programs: &[String]) -> String {
        let text = &*ordinary_blanks(text);
        if let Some(read) = self.grammar.read_text(text, true) {
            return read;
        }
        let text = &*self.grammar.write_metres(text);
        let signs = self.grammar.sign_words().map(|words| signs::write_out(text, words));
        let text = signs.as_deref().unwrap_or(text);
        let text = &*mark_periods(text);
        let text = &*dates::normalize(text);
        let text = &*formulas::write_minus(text);
        let t = Text(text, programs);
        let length = t.len();
        let mut out = Out(Vec::with_capacity(length * 4));
        let mut i = 0;
        let mut after_number = false;

        while i < length {
            let text_start = i;
            while i < length && !t.is_digit(i) {
                i += 1;
            }
            // 5kg, 20:03h: the letters are no part of the last digit's name
            // (ISSUES.md I-205)
            if after_number && !t.letters_at(text_start).is_empty() && out.0.last() != Some(&b' ') {
                out.push(b' ');
            }
            after_number = true;
            out.0.extend_from_slice(t.bytes(text_start, i));
            if i >= length {
                break;
            }
            if t.behind_abbreviation(i) {
                out.push(b' ');
            }

            cells::mark_cell_address(t, i, &mut out);
            if let Some(end) = self.read_hexadecimal(t, i, &mut out) {
                i = end;
                continue;
            }
            if let Some(end) = currency::convert(self, t, i, &mut out, true) {
                i = end;
                continue;
            }
            if let Some(end) = phone::convert(self, t, i, &mut out, true) {
                i = end;
                continue;
            }
            currency::read_digit_mode_minus(t, i, &mut out);

            // Digits glued to letters are set off from them as in the
            // whole-number mode ("u20:03", "5kg", "COVID19"), or the first
            // digit's name ran into the word before it ("Ajedan sedam" for A17)
            set_off_from_letters(&mut out, is_compound(t, i));

            // A time or a date is not a string of digits: read it as in the
            // whole-number mode
            if let Some(end) = self.convert_time_or_date(t, i, &mut out) {
                i = end;
                continue;
            }

            // Each digit by its name; a period or comma glued between digits
            // is read by name ("3.14" -> tri.jedan četiri), except the comma
            // between the groups of a phone number
            let mut first_digit = true;
            while t.is_digit(i) || t.is_separator_between_digits(i) {
                if t.is_digit(i) {
                    if !first_digit {
                        out.push(b' ');
                    }
                    out.push_str(self.digit_name(t.at(i)));
                    first_digit = false;
                } else {
                    out.push_str(if is_grouping_comma(t, i) { ", " } else { self.separator_words(t.at(i)) });
                    first_digit = true; // glued to the period, or after the spaces of " zarez "
                }
                i += 1;
            }
        }
        out.into_string()
    }
}

/// The separator before the last group of digits of the number that ends at
/// `end`.
fn last_separator(t: Text, end: usize) -> usize {
    let mut begin = end;
    while begin > 0 && t.is_digit(begin - 1) {
        begin -= 1;
    }
    begin.saturating_sub(1)
}

/// Whether the number at `i` is the first part of a time, a date or a
/// decimal: a colon or a separator follows its digits.
fn is_compound(t: Text, i: usize) -> bool {
    let digits = t.digits_end(i);
    t.at(digits) == b':' || t.is_separator_between_digits(digits)
}

/// A number of up to four digits without a leading zero, standing at the
/// start of a word and followed by a period and a lowercase word, is an
/// ordinal ("7. listopada", "u 19. stoljeću", "1990. godine"). The period is
/// silent and does not end the clause. Before an uppercase word the period
/// ends the sentence as usual ("Ima ih 7. Sutra ..."); synthesizer B draws
/// the same line. Never the number of a name (the maintainer's report of
/// 2026-11-25: MP3, MP4, MPEG4, ID3 are never ordinals, in any language):
/// not after letters and a hyphen (MPEG-4. datoteka), not after MP, MPEG or
/// ID written apart (MP 3. datoteka), and not before a file's extension
/// glued to the period, which is read by name: one with a digit in it (1.mp3)
/// or a known one (125.pdf, 3.com; ISSUES.md I-143), where any other word written
/// on to the period is a counted one (7.listopada, 2.katu).
/// Returns the position after the period.
fn silent_dot_end(t: Text, start: usize, end: usize) -> Option<usize> {
    /// Names of formats whose number may be written apart from them
    const FORMAT_NAMES: [&str; 3] = ["MP", "MPEG", "ID"];
    /// The extensions of files and the ends of addresses that are no word of a
    /// language (bat, log, sub and dat can be)
    #[rustfmt::skip]
    const EXTENSIONS: &[&str] = &[
        "pdf", "doc", "docx", "docm", "dot", "dotx", "odt", "ods", "odp", "rtf", "txt", "md", "csv", "tsv", "xls",
        "xlsx", "xlsm", "ppt", "pptx", "pps", "ppsx", "epub", "mobi", "azw", "djvu", "tex",
        "jpg", "jpeg", "png", "gif", "bmp", "svg", "webp", "tif", "tiff", "ico", "heic", "raw", "psd", "xcf", "cdr",
        "wav", "flac", "ogg", "oga", "opus", "wma", "aac", "aiff", "midi", "mpg", "mpeg", "avi", "mkv", "mov",
        "wmv", "flv", "webm", "vob", "srt", "ssa",
        "zip", "rar", "tar", "tgz", "gz", "bz", "xz", "zst", "iso", "img", "cab", "deb", "rpm", "apk", "aab", "ipa",
        "exe", "msi", "dll", "sys", "dmg", "pkg", "jar", "bin", "cmd", "ini", "cfg", "conf", "json",
        "xml", "yml", "yaml", "toml", "html", "htm", "xhtml", "css", "js", "ts", "php", "asp", "aspx", "jsp", "py",
        "rs", "rb", "cpp", "java", "kt", "swift", "sql", "db", "bak", "tmp", "lnk", "url", "eml", "msg", "vcf",
        "ics", "ttf", "otf", "woff",
        "com", "net", "org", "info", "biz", "edu", "gov", "eu", "hr", "ba", "io", "tv", "dev", "app",
    ];
    if end - start > 4 || t.at(start) == b'0' || t.is_written_on(start) || t.at(end) != b'.' {
        return None;
    }
    if start >= 2 && t.at(start - 1) == b'-' && t.is_letter(start - 2) {
        return None;
    }
    let prev = t.prev_word(start);
    if prev.end < start && FORMAT_NAMES.contains(&t.str(prev.begin, prev.end)) {
        return None;
    }
    let mut glued = end + 1;
    while t.is_word(glued) {
        glued += 1;
    }
    // (Zadatak 1.   poveznica: another item)
    if t.is_item_end(end + 1) {
        return None;
    }
    if t.bytes(end + 1, glued).iter().any(u8::is_ascii_digit) || EXTENSIONS.contains(&t.str(end + 1, glued)) {
        return None;
    }
    // (4. C razred: the capital is the letter of a class)
    let next = t.skip_spaces(end + 1);
    (t.lowercase_at(next) || t.class_letter(end + 1).is_some()).then_some(end + 1)
}

/// A number glued to letters ("u20:03", "5kg", "COVID19") is set off from
/// them, or the letters would be read as part of the number word
/// ("udvadeset", stressed on the u). When the number is a time, a date or
/// a decimal (compound), a period that joins a word to the letter run
/// ("listopada.u20:03", the way a screen reader glues the parts of a
/// label) is a word break, not a period to read by name; before a plain
/// number it stays, for the file extensions "pjesma.mp3", "film.mp4".
fn set_off_from_letters(out: &mut Out, compound: bool) {
    let letters = out.letters_at_end();
    if letters == 0 {
        return;
    }
    let k = out.len() - letters;
    if compound && k >= 2 && out.0[k - 1] == b'.' && out.is_letter(k - 2) {
        out.0[k - 1] = b' ';
    }
    out.push(b' ');
}

/// A comma between two single digits of a spaced-out digit string is a
/// grouping mark, not a decimal comma: screen readers write a phone number
/// digit by digit, with a comma where a group ends ("+ 1 2 3,5 6,7 8 9,8 7 6").
/// Such a string is a run of single digits, each separated from the next by
/// one space or a glued comma, with at least six digits and at least two of
/// them touching no comma, so that a list of decimals ("4,5 3,5 5,0") stays
/// a list of decimals.
fn is_grouping_comma(t: Text, i: usize) -> bool {
    if !t.is_separator_between_digits(i) || t.at(i) != b',' {
        return false;
    }
    let single = |d: usize| (d == 0 || !t.is_digit(d - 1)) && !t.is_digit(d + 1);
    // The digit at d is followed by one at d + 2
    let linked = |d: usize| matches!(t.at(d + 1), b' ' | b',') && t.is_digit(d + 2) && single(d + 2);
    if !single(i - 1) || !single(i + 1) {
        return false;
    }

    // Of a longer run only what stands near the comma: a telephone number has fifteen
    // digits, and looking at the whole run from every comma of it took 6 s for a list of
    // 100 KB (ISSUES.md I-236)
    const NEAR: usize = 24;
    let mut first = i - 1;
    let mut steps = 0;
    while steps < NEAR && first >= 2 && t.is_digit(first - 2) && single(first - 2) && linked(first - 2) {
        first -= 2;
        steps += 1;
    }
    let cut = steps == NEAR;
    let (mut digits, mut lone) = (0, 0);
    let mut d = first;
    while digits < 2 * NEAR {
        digits += 1;
        if !((d > first || cut) && d > 0 && t.at(d - 1) == b',') && t.at(d + 1) != b',' {
            lone += 1;
        }
        if digits >= 6 && lone >= 2 {
            return true;
        }
        if !linked(d) {
            break;
        }
        d += 2;
    }
    false
}

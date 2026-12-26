//! The numbers of an English text in words: what the engine's shared number
//! converter, whose rules are those of the South Slavic languages, would
//! read in their way.
//!
//! Where a word or a number begins, in this order: a telephone number
//! (`phone.rs`), a date (`dates.rs`), a time of day (`clock.rs`), an amount
//! of money (`money.rs`), and then a number by itself: a decimal, an
//! ordinal, a year, a range, an identifier, a whole number with its unit.
//! Each of them is told by how it is written, and what does not fit is left
//! to the next: figures that are no date in the locale's order are never
//! read as a date in another order.
//!
//! The words go on to the front end as text. A short pause inside a number
//! (between the groups of a telephone number, before the year of a date) is
//! `MINOR_BREAK_MARK`; the letters of am and pm are marked as letters.

mod clock;
mod dates;
mod money;
pub(super) mod phone;

use super::accent::Accent;
use super::numerals::{by_digit, cardinal, ordinal, year};
use crate::text::marks::{LETTER_CODE_MARK, MINOR_BREAK_MARK};

/// A short pause inside a clause.
const PAUSE: char = MINOR_BREAK_MARK;
/// Before a letter that is said by its name.
const LETTER: char = LETTER_CODE_MARK;

fn is_word_char(c: char) -> bool {
    c.is_alphanumeric() || c == '\''
}

/// Where the figures that begin at `i` end.
fn digits_end(chars: &[char], i: usize) -> usize {
    let mut end = i.min(chars.len());
    while end < chars.len() && chars[end].is_ascii_digit() {
        end += 1;
    }
    end
}

/// Whether a word ends at `i`: no letter or figure follows.
fn ends_word(chars: &[char], i: usize) -> bool {
    chars.get(i).is_none_or(|&c| !is_word_char(c))
}

/// The word before `i`, in small letters: past spaces, a colon and a period.
fn word_before(chars: &[char], i: usize) -> String {
    let mut end = i;
    while end > 0 && matches!(chars[end - 1], ' ' | ':' | '.') {
        end -= 1;
    }
    let mut start = end;
    while start > 0 && chars[start - 1].is_alphabetic() {
        start -= 1;
    }
    chars[start..end].iter().collect::<String>().to_lowercase()
}

/// The suffix an ordinal written with digits must have: 1st, 2nd, 3rd, 4th,
/// 11th, 12th, 13th, 21st.
fn ordinal_suffix(digits: &str) -> &'static str {
    let n = digits.as_bytes();
    let last = n.last().copied().unwrap_or(b'0');
    let teen = n.len() >= 2 && n[n.len() - 2] == b'1';
    match last {
        b'1' if !teen => "st",
        b'2' if !teen => "nd",
        b'3' if !teen => "rd",
        _ => "th",
    }
}

/// Words before which a number of four figures is a year (in 1999, since
/// 2015, the year 2000). A year and the plain number are the same quantity
/// said in two ways, so a number that is no year loses nothing by it.
const YEAR_CUES: &[&str] = &[
    "in",
    "since",
    "by",
    "from",
    "until",
    "till",
    "during",
    "year",
    "years",
    "circa",
    "around",
    "before",
    "after",
    "early",
    "late",
    "mid",
    "copyright",
    "to",
    "between",
    "and",
    "of",
];

/// Words before which a number of four figures or more names something and
/// counts nothing: it is said figure by figure.
const IDENTIFIER_CUES: &[&str] = &[
    "id",
    "pin",
    "code",
    "zip",
    "postcode",
    "account",
    "acct",
    "order",
    "ref",
    "reference",
    "serial",
    "tracking",
    "ticket",
    "case",
    "invoice",
    "booking",
    "confirmation",
    "passcode",
    "otp",
    "password",
];

/// Units written after a number, the longer first where one begins another:
/// sign, one, many. Only signs that are nothing else (m, g, l and s are too
/// many other things).
const UNITS: &[(&str, &str, &str)] = &[
    ("km/h", "kilometer per hour", "kilometers per hour"),
    ("mph", "mile per hour", "miles per hour"),
    ("kHz", "kilohertz", "kilohertz"),
    ("MHz", "megahertz", "megahertz"),
    ("GHz", "gigahertz", "gigahertz"),
    ("Hz", "hertz", "hertz"),
    ("kg", "kilogram", "kilograms"),
    ("km", "kilometer", "kilometers"),
    ("cm", "centimeter", "centimeters"),
    ("mm", "millimeter", "millimeters"),
    ("ml", "milliliter", "milliliters"),
    ("mL", "milliliter", "milliliters"),
    ("KB", "kilobyte", "kilobytes"),
    ("kB", "kilobyte", "kilobytes"),
    ("MB", "megabyte", "megabytes"),
    ("GB", "gigabyte", "gigabytes"),
    ("TB", "terabyte", "terabytes"),
    ("ms", "millisecond", "milliseconds"),
    ("px", "pixel", "pixels"),
    ("dB", "decibel", "decibels"),
    ("kW", "kilowatt", "kilowatts"),
    ("lbs", "pound", "pounds"),
    ("lb", "pound", "pounds"),
    ("oz", "ounce", "ounces"),
    ("°C", "degree Celsius", "degrees Celsius"),
    ("°F", "degree Fahrenheit", "degrees Fahrenheit"),
];

/// A unit after a number that ends at `end`, glued to it or after one
/// space: where it ends and its word.
fn unit_at(chars: &[char], end: usize, one: bool) -> Option<(usize, &'static str)> {
    let start = if chars.get(end) == Some(&' ') { end + 1 } else { end };
    let rest: String = chars[start..].iter().take(4).collect();
    let &(sign, singular, plural) = UNITS.iter().find(|(sign, _, _)| rest.starts_with(sign))?;
    let stop = start + sign.chars().count();
    ends_word(chars, stop).then_some((stop, if one { singular } else { plural }))
}

/// The plural of the last word of a year, for a decade: nineteen nineties,
/// two thousands, twenty tens.
fn decade(words: &str) -> String {
    match words.strip_suffix('y') {
        Some(stem) => format!("{stem}ies"),
        None => format!("{words}s"),
    }
}

fn is_year(digits: &str) -> bool {
    digits.len() == 4 && digits.parse::<u32>().is_ok_and(|n| (1000..=2999).contains(&n))
}

/// A number by itself at `i`: where it ends and its words.
fn number_at(chars: &[char], i: usize, accent: Accent) -> (usize, String) {
    let mut end = digits_end(chars, i);
    let mut digits: String = chars[i..end].iter().collect();
    // Thousands with commas: 1,234,567
    let mut grouped = false;
    if digits.len() <= 3 && !digits.starts_with('0') {
        while chars.get(end) == Some(&',') && digits_end(chars, end + 1) == end + 4 {
            digits.extend(&chars[end + 1..end + 4]);
            end += 4;
            grouped = true;
        }
    }
    let after = chars.get(end).copied();
    let with_unit = |end: usize, words: String, one: bool| match unit_at(chars, end, one) {
        Some((stop, unit)) => (stop, format!("{words} {unit}")),
        None => (end, words),
    };

    // A decimal: 3.14 three point one four
    if after == Some('.') && chars.get(end + 1).is_some_and(char::is_ascii_digit) {
        let fraction_end = digits_end(chars, end + 1);
        // 1.2.3 is no decimal: a version or an address, group by group
        let more =
            chars.get(fraction_end) == Some(&'.') && chars.get(fraction_end + 1).is_some_and(char::is_ascii_digit);
        if more {
            return (end + 1, format!("{} point", cardinal(&digits, accent)));
        }
        let fraction: String = chars[end + 1..fraction_end].iter().collect();
        if let Some(found) = money::after(chars, fraction_end, &digits, &fraction, accent) {
            return found;
        }
        let words = format!("{} point {}", cardinal(&digits, accent), by_digit(&fraction));
        return with_unit(fraction_end, words, false);
    }
    // An ordinal: 1st, 22nd, 103rd, 1,000th; a wrong suffix (1th, 2st) is
    // read as the number and its letters
    let suffix: String = chars[end..].iter().take(2).collect::<String>().to_lowercase();
    if ends_word(chars, end + 2) && suffix == ordinal_suffix(&digits) && !digits.starts_with('0') {
        return (end + 2, ordinal(&digits, accent));
    }
    if let Some(found) = money::after(chars, end, &digits, "", accent) {
        return found;
    }
    // The fractions that have a name: 1/2, 1/3, 2/3, 1/4, 3/4
    if after == Some('/') && !grouped && (i == 0 || chars[i - 1] != '/') {
        let bottom_end = digits_end(chars, end + 1);
        let bottom: String = chars[end + 1..bottom_end].iter().collect();
        let name = match (digits.as_str(), bottom.as_str()) {
            ("1", "2") => Some("one half"),
            ("1", "3") => Some("one third"),
            ("2", "3") => Some("two thirds"),
            ("1", "4") => Some("one quarter"),
            ("3", "4") => Some("three quarters"),
            _ => None,
        };
        if let Some(name) = name.filter(|_| ends_word(chars, bottom_end) && chars.get(bottom_end) != Some(&'/')) {
            return (bottom_end, name.to_string());
        }
    }
    if is_year(&digits) && !grouped {
        // A decade: the 1990s
        if matches!(after, Some('s')) && ends_word(chars, end + 1) {
            return (end + 1, decade(&year(&digits, accent)));
        }
        // From one year to another: 1990-1995, 1990–95
        if matches!(after, Some('-' | '\u{2013}')) {
            let second_end = digits_end(chars, end + 1);
            let second: String = chars[end + 1..second_end].iter().collect();
            let full = if second.len() == 2 { format!("{}{second}", &digits[..2]) } else { second.clone() };
            let goes_on = matches!(chars.get(second_end), Some('-' | '\u{2013}' | '/' | ':'))
                && chars.get(second_end + 1).is_some_and(char::is_ascii_digit);
            if is_year(&full) && full > digits && ends_word(chars, second_end) && !goes_on {
                return (second_end, format!("{} to {}", year(&digits, accent), year(&full, accent)));
            }
        }
        if YEAR_CUES.contains(&word_before(chars, i).as_str()) || (i > 0 && chars[..i].ends_with(&['\u{a9}', ' '])) {
            return with_unit(end, year(&digits, accent), false);
        }
    }
    // From one number to another: 10–20, and 10-20 where the second is the
    // larger
    if matches!(after, Some('-' | '\u{2013}')) && !digits.starts_with('0') {
        let second_end = digits_end(chars, end + 1);
        let second: String = chars[end + 1..second_end].iter().collect();
        let larger = second.len() > digits.len() || second.len() == digits.len() && second > digits;
        let goes_on = matches!(chars.get(second_end), Some('-' | '\u{2013}' | '/' | ':' | '.' | ','))
            && chars.get(second_end + 1).is_some_and(char::is_ascii_digit);
        if second_end > end + 1
            && !second.starts_with('0')
            && (larger || after == Some('\u{2013}'))
            && !goes_on
            && (ends_word(chars, second_end) || unit_at(chars, second_end, false).is_some())
        {
            let words = format!("{} to {}", cardinal(&digits, accent), cardinal(&second, accent));
            return with_unit(second_end, words, false);
        }
    }
    // What names and does not count: after a word that says so, with a zero
    // first, and seven figures or more written together that are no round
    // number
    let named = digits.len() >= 4
        && !grouped
        && (IDENTIFIER_CUES.contains(&word_before(chars, i).as_str()) || (i > 0 && chars[i - 1] == '#'));
    let long = digits.len() >= 7 && !grouped && !digits.ends_with("000");
    if named || long || digits.len() > 1 && digits.starts_with('0') {
        return (end, phone::figures(&digits, accent));
    }
    with_unit(end, cardinal(&digits, accent), digits == "1")
}

/// A hexadecimal number written with 0x at `i`, the code of an error or an address,
/// and where it ends: dictated character by character, 0x80070005 zero x eight zero
/// zero seven ... Two digits or more: 0x5 may be a product (ISSUES.md I-179).
fn hexadecimal(chars: &[char], i: usize) -> Option<(usize, String)> {
    if chars[i] != '0' || !matches!(chars.get(i + 1), Some('x' | 'X')) {
        return None;
    }
    let end = (i + 2..chars.len()).find(|&k| !chars[k].is_ascii_hexdigit()).unwrap_or(chars.len());
    if end < i + 4 || chars.get(end).copied().is_some_and(is_word_char) {
        return None;
    }
    let name = |c: &char| if c.is_ascii_digit() { by_digit(&c.to_string()) } else { format!("{LETTER}{c}") };
    Some((end, chars[i..end].iter().map(name).collect::<Vec<_>>().join(" ")))
}

fn push_words(out: &mut String, words: &str, after: Option<char>) {
    if out.chars().next_back().is_some_and(is_word_char) {
        out.push(' ');
    }
    out.push_str(words);
    if after.is_some_and(is_word_char) {
        out.push(' ');
    }
}

/// The text with its numbers in words.
pub(super) fn read(text: &str, digit_mode: bool, accent: Accent) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len() + 16);
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        let at_start = i == 0 || !is_word_char(chars[i - 1]);
        if at_start && let Some((end, words)) = hexadecimal(&chars, i) {
            push_words(&mut out, &words, chars.get(end).copied());
            i = end;
            continue;
        }
        if at_start && !digit_mode {
            let found = phone::at(&chars, i, accent)
                .or_else(|| dates::at(&chars, i, accent))
                .or_else(|| clock::at(&chars, i, accent))
                .or_else(|| money::at(&chars, i, accent));
            if let Some((end, words)) = found {
                push_words(&mut out, &words, chars.get(end).copied());
                i = end;
                continue;
            }
            // A number below zero: -5, -$5, where nothing but a space stands before the sign
            if matches!(c, '-' | '\u{2212}')
                && chars.get(i + 1).is_some_and(|&next| next.is_ascii_digit() || "$£€¥".contains(next))
                && (i == 0 || matches!(chars[i - 1], ' ' | '(' | '\n' | '\t'))
            {
                out.push_str("minus ");
                i += 1;
                continue;
            }
        }
        if !c.is_ascii_digit() {
            out.push(c);
            i += 1;
            continue;
        }
        // Digits inside a token of letters (HTML5Parser, IPv6, MP3) are the
        // tokenizer's: the token must reach it whole
        if i > 0 && chars[i - 1].is_alphabetic() {
            let end = digits_end(&chars, i);
            out.extend(&chars[i..end]);
            i = end;
            continue;
        }
        if digit_mode {
            // Every number figure by figure, as the setting asks
            let end = digits_end(&chars, i);
            let digits: String = chars[i..end].iter().collect();
            push_words(&mut out, &by_digit(&digits), chars.get(end).copied());
            i = end;
            continue;
        }
        let (end, words) = number_at(&chars, i, accent);
        push_words(&mut out, &words, chars.get(end).copied());
        i = end;
    }
    out
}

#[cfg(test)]
mod tests;

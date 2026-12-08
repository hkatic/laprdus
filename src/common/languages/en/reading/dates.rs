//! Dates: with the month written out, with figures alone (03/04/2027), and
//! in the ISO form (2027-03-04).
//!
//! - The order of figures is the locale's: the month first in American
//!   English, the day first in British and Australian English ("Date and
//!   time notation in the United States", "... in the United Kingdom", "...
//!   in Australia", Wikipedia, read 2026-12-08). 03/04/2027 is March the
//!   fourth to an American and the third of April to the others.
//! - Figures that are no date in the locale's order are not read in another
//!   order: 13/04/2027 is no American date and stays three numbers, as does
//!   31/04/2027 anywhere, and 29/02 of a year that is no leap year.
//! - Said: American "January twenty-first, twenty twenty-four", the day an
//!   ordinal after the month; British "the thirty-first of December", and
//!   "December the third" where the month is written first (the same
//!   articles). No description of how Australians say a date was read; the
//!   day is written first there, and it is said as in British English.

use super::super::accent::Accent;
use super::super::numerals::{cardinal, ordinal, year};
use super::{PAUSE, digits_end, ends_word, ordinal_suffix, word_before};

/// The months: name, the abbreviation that is written, days.
const MONTHS: [(&str, &str, u32); 12] = [
    ("January", "Jan", 31),
    ("February", "Feb", 29),
    ("March", "Mar", 31),
    ("April", "Apr", 30),
    ("May", "May", 31),
    ("June", "Jun", 30),
    ("July", "Jul", 31),
    ("August", "Aug", 31),
    ("September", "Sep", 30),
    ("October", "Oct", 31),
    ("November", "Nov", 30),
    ("December", "Dec", 31),
];

fn leap(year: u32) -> bool {
    year % 4 == 0 && (year % 100 != 0 || year % 400 == 0)
}

/// Whether a day and a month are a date; the 29th of February only in a
/// leap year, where the year is given.
pub(super) fn valid(day: u32, month: u32, year: Option<u32>) -> bool {
    if !(1..=12).contains(&month) || day == 0 {
        return false;
    }
    let days = match (month, year) {
        (2, Some(year)) if !leap(year) => 28,
        _ => MONTHS[month as usize - 1].2,
    };
    day <= days
}

/// How a date was written.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Written {
    /// With figures alone: said in the locale's own way.
    Figures,
    /// March 4.
    MonthFirst,
    /// 4 March.
    DayFirst,
}

fn number(digits: &[char]) -> u32 {
    digits.iter().collect::<String>().parse().unwrap_or(0)
}

fn spoken(day: Option<u32>, month: u32, year_digits: Option<&str>, written: Written, accent: Accent) -> String {
    let name = MONTHS[month as usize - 1].0;
    let mut out = match day {
        None => name.to_string(),
        Some(day) => {
            let day = ordinal(&day.to_string(), accent);
            match (written, accent) {
                (Written::DayFirst, _) | (Written::Figures, Accent::Gb | Accent::Au) => format!("the {day} of {name}"),
                (Written::MonthFirst, Accent::Gb | Accent::Au) => format!("{name} the {day}"),
                (Written::MonthFirst | Written::Figures, Accent::Us) => format!("{name} {day}"),
            }
        }
    };
    if let Some(digits) = year_digits {
        // A short pause before the year, where a day stands before it
        out.push(if day.is_some() { PAUSE } else { ' ' });
        if day.is_some() {
            out.push(' ');
        }
        out.push_str(&if digits.len() == 4 { year(digits, accent) } else { cardinal(digits, accent) });
    }
    out
}

/// The month a name or abbreviation at `i` is, and where it ends (an
/// abbreviation may have its period). Written with a capital, as months are.
fn month_at(chars: &[char], i: usize) -> Option<(u32, usize)> {
    if !chars.get(i).is_some_and(|c| c.is_ascii_uppercase()) {
        return None;
    }
    let mut end = i;
    while end < chars.len() && chars[end].is_ascii_alphabetic() {
        end += 1;
    }
    let word: String = chars[i..end].iter().collect();
    for (index, (name, short, _)) in MONTHS.iter().enumerate() {
        if word == *name {
            return Some((index as u32 + 1, end));
        }
        if word == *short || (index == 8 && word == "Sept") {
            let end = if chars.get(end) == Some(&'.') { end + 1 } else { end };
            return Some((index as u32 + 1, end));
        }
    }
    None
}

/// A year of four figures at `i`, after a space or a comma and a space;
/// where it ends.
fn year_after(chars: &[char], i: usize) -> Option<(usize, usize)> {
    let start = match (chars.get(i), chars.get(i + 1)) {
        (Some(','), Some(' ')) => i + 2,
        (Some(' '), _) => i + 1,
        _ => return None,
    };
    let end = digits_end(chars, start);
    let n = number(&chars[start..end]);
    (end - start == 4 && (1000..=2999).contains(&n) && ends_word(chars, end) && !glued_number(chars, end))
        .then_some((start, end))
}

/// Whether what follows a number goes on as a number: a colon, slash, point
/// or hyphen before a figure (10:30, 4/5, 4.5).
fn glued_number(chars: &[char], end: usize) -> bool {
    matches!(chars.get(end), Some(':' | '/' | '.' | '-' | ',')) && chars.get(end + 1).is_some_and(char::is_ascii_digit)
}

/// A day at `i`: one or two figures, with the ending of its ordinal or
/// without (4, 4th); the day and where it ends. A wrong ending is no day.
fn day_at(chars: &[char], i: usize) -> Option<(u32, usize)> {
    let end = digits_end(chars, i);
    if end == i || end - i > 2 {
        return None;
    }
    let digits: String = chars[i..end].iter().collect();
    let day = number(&chars[i..end]);
    if chars.get(end).is_some_and(|c| c.is_ascii_alphabetic()) {
        let suffix: String = chars[end..].iter().take(2).collect::<String>().to_ascii_lowercase();
        return (suffix == ordinal_suffix(&digits) && ends_word(chars, end + 2)).then_some((day, end + 2));
    }
    (ends_word(chars, end) && !glued_number(chars, end)).then_some((day, end))
}

/// A date at `i`, where a word or a number begins: where it ends and its
/// words.
pub(super) fn at(chars: &[char], i: usize, accent: Accent) -> Option<(usize, String)> {
    let text = |from: usize, to: usize| chars[from..to].iter().collect::<String>();

    // March 4, 2027; March 4th; March 2027
    if let Some((month, after_month)) = month_at(chars, i) {
        if chars.get(after_month) != Some(&' ') {
            return None;
        }
        if let Some((day, after_day)) = day_at(chars, after_month + 1) {
            let (year_digits, end) = match year_after(chars, after_day) {
                Some((start, end)) => (Some(text(start, end)), end),
                None => (None, after_day),
            };
            let year_number = year_digits.as_deref().and_then(|digits| digits.parse().ok());
            if !valid(day, month, year_number) {
                return None;
            }
            return Some((end, spoken(Some(day), month, year_digits.as_deref(), Written::MonthFirst, accent)));
        }
        // The month and its year
        let (start, end) = year_after(chars, after_month)?;
        return Some((end, spoken(None, month, Some(&text(start, end)), Written::Figures, accent)));
    }
    if !chars.get(i).is_some_and(char::is_ascii_digit) {
        return None;
    }

    // 2027-03-04
    let first_end = digits_end(chars, i);
    if first_end - i == 4 && chars.get(first_end) == Some(&'-') {
        let month_end = digits_end(chars, first_end + 1);
        let day_end = if chars.get(month_end) == Some(&'-') { digits_end(chars, month_end + 1) } else { 0 };
        if month_end - first_end == 3 && day_end == month_end + 3 {
            let (year_digits, month, day) =
                (text(i, first_end), number(&chars[first_end + 1..month_end]), number(&chars[month_end + 1..day_end]));
            if !valid(day, month, year_digits.parse().ok()) || glued_number(chars, day_end) {
                return None;
            }
            let mut words = spoken(Some(day), month, Some(&year_digits), Written::Figures, accent);
            // The time of a timestamp follows after T: 2027-03-04T10:30:00Z
            if chars.get(day_end) == Some(&'T') {
                let (mut end, time) = super::clock::at(chars, day_end + 1, accent)?;
                if chars.get(end) == Some(&'Z') && ends_word(chars, end + 1) {
                    end += 1;
                }
                words.push(PAUSE);
                words.push(' ');
                words.push_str(&time);
                return Some((end, words));
            }
            return ends_word(chars, day_end).then_some((day_end, words));
        }
        return None;
    }

    // 4 March 2027, 4th of March
    if let Some((day, after_day)) = day_at(chars, i) {
        if chars.get(after_day) == Some(&' ') {
            let mut month_start = after_day + 1;
            if text(month_start, (month_start + 3).min(chars.len())) == "of " {
                month_start += 3;
            }
            if let Some((month, after_month)) = month_at(chars, month_start) {
                if ends_word(chars, after_month) {
                    let (year_digits, end) = match year_after(chars, after_month) {
                        Some((start, end)) => (Some(text(start, end)), end),
                        None => (None, after_month),
                    };
                    let year_number = year_digits.as_deref().and_then(|digits| digits.parse().ok());
                    if valid(day, month, year_number) {
                        let words = spoken(Some(day), month, year_digits.as_deref(), Written::DayFirst, accent);
                        // "the 4th of March" has its article already
                        let words = match words.strip_prefix("the ") {
                            Some(rest) if word_before(chars, i) == "the" => rest.to_string(),
                            _ => words,
                        };
                        return Some((end, words));
                    }
                }
            }
        }
    }

    // 03/04/2027, 3/4/27, 03.04.2027, 03-04-2027
    if first_end == i || first_end - i > 2 {
        return None;
    }
    let separator = *chars.get(first_end)?;
    if !matches!(separator, '/' | '.' | '-') {
        return None;
    }
    let second_end = digits_end(chars, first_end + 1);
    if second_end == first_end + 1 || second_end - first_end > 3 || chars.get(second_end) != Some(&separator) {
        return None;
    }
    let year_end = digits_end(chars, second_end + 1);
    let year_digits = text(second_end + 1, year_end);
    let year_number: u32 = year_digits.parse().ok()?;
    let year_fits = match year_digits.len() {
        4 => (1000..=2999).contains(&year_number),
        // A year of two figures only between slashes: 1.2.27 and 1-2-27 are
        // too often something else
        2 => separator == '/',
        _ => false,
    };
    if !year_fits || !ends_word(chars, year_end) || glued_number(chars, year_end) {
        return None;
    }
    let (first, second) = (number(&chars[i..first_end]), number(&chars[first_end + 1..second_end]));
    let (day, month) = if accent == Accent::Us { (second, first) } else { (first, second) };
    // A year of two figures is of this century for the leap day
    let full_year = if year_digits.len() == 4 { year_number } else { 2000 + year_number };
    if !valid(day, month, Some(full_year)) {
        return None;
    }
    Some((year_end, spoken(Some(day), month, Some(&year_digits), Written::Figures, accent)))
}

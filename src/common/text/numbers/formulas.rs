//! The minus of a calculation: 5-3=2, 100 - 50 = 50, x = 10 - 4.
//!
//! A hyphen between two numbers joins a range or two parts of a sentence and is
//! silent or *do*; the plus and the equals sign are always named. So until
//! 2026-12-29 *5-3=2* was *pet tri jednako dva* and *3-5=-2* *tri do pet jednako dva*
//! (ISSUES.md I-259). In an equation it is the word, in every language *minus*, which
//! is written before the numbers are read.

use std::borrow::Cow;

/// How far from its dash the equals sign of a calculation is looked for (bytes).
const NEAR: usize = 60;

/// What a calculation is written with besides its equals sign.
fn is_of_calculation(c: char) -> bool {
    c.is_ascii_digit() || matches!(c, ' ' | '.' | ',' | '(' | ')') || is_operator(c) || is_dash(c)
}

fn is_operator(c: char) -> bool {
    matches!(c, '+' | '*' | '/' | ':' | '^' | '×' | '·' | '÷')
}

fn is_dash(c: char) -> bool {
    matches!(c, '-' | '\u{2212}' | '\u{2013}')
}

/// The equals sign at the beginning of `text`, or its name, which NVDA puts there.
fn equals(text: &str) -> Option<usize> {
    ["=", "jednako ", "enako "].iter().find(|sign| text.starts_with(**sign)).map(|sign| sign.len())
}

fn value(number: &str) -> Option<f64> {
    number.replace(',', ".").parse().ok()
}

/// The number `text` begins with, and its length.
fn number_at(text: &str) -> Option<(f64, usize)> {
    let end = text.find(|c: char| !(c.is_ascii_digit() || matches!(c, '.' | ','))).unwrap_or(text.len());
    let number = text[..end].trim_end_matches(['.', ',']);
    value(number).map(|value| (value, number.len()))
}

/// Whether the dash between `before` and `after` takes away: an equals sign with a
/// number behind it, or nothing, ends the calculation, and the numbers are none of a
/// range (5-7 = dobar, 1-2 = 5 bodova, dob = 5-10).
fn takes_away(before: &str, after: &str) -> bool {
    let (left_text, right_text) = (before.trim_end_matches(' '), after.trim_start_matches(' '));
    if before.len() - left_text.len() > 1 || after.len() - right_text.len() > 1 {
        return false;
    }
    // Everything behind the last character of another kind
    let behind_last = |other: fn(char) -> bool| {
        left_text.char_indices().rfind(|&(_, c)| other(c)).map_or(0, |(at, c)| at + c.len_utf8())
    };
    let left = &left_text[behind_last(|c| !(c.is_ascii_digit() || matches!(c, '.' | ',')))..];
    // (Skupina A (n=25) - muškarci: a number or a bracket on both sides)
    let (first, second) = (value(left), number_at(right_text));
    if first.is_none() && !left_text.ends_with(')') || second.is_none() && !right_text.starts_with('(') {
        return false;
    }

    // To the right up to the equals sign, to the left back to one
    let calculation = right_text.char_indices().find(|&(at, c)| !is_of_calculation(c) || at >= NEAR);
    let run = calculation.map_or(right_text.len(), |(at, _)| at);
    let result = right_text.get(run..).and_then(|rest| Some(rest[equals(rest)?..].trim_start()));
    let run_before = behind_last(|c| !is_of_calculation(c));
    let near = left_text.len() - run_before <= NEAR;
    // (x = 10 - 4 and the formula of a cell, =5-3; not id=50-3, Dinamo - Hajduk = 3-1 and
    // (n=25) - (kontrola))
    let (before_run, run_left) = left_text.split_at(run_before);
    let name = before_run.strip_suffix('=').map(|text| text.trim_end().rsplit(|c: char| !c.is_alphanumeric()).next());
    let short = name.is_some_and(|name| name.unwrap_or("").chars().count() <= 1);
    let behind = near && short && run_left.matches(')').count() <= run_left.matches('(').count();
    let solved = result.is_some_and(|result| {
        result.is_empty()
            || result.starts_with(['?', '_', '…', '\n'])
            || result.trim_start_matches(is_dash).trim_start().starts_with(|c: char| c.is_ascii_digit())
    });
    if !(solved || behind) {
        return false;
    }
    let (Some(first), Some((second, length))) = (first, second) else { return true };
    let calculated = |text: &str| text.contains(is_operator) || text.contains(['(', ')']);
    let alone = !calculated(&right_text[length.min(run)..run]) && !calculated(&left_text[run_before..]);
    // A range goes up: 3-5=-2 is one only where the result says otherwise
    first > second
        || !alone
        || result.is_some_and(|result| {
            let sign = if result.starts_with(is_dash) { -1.0 } else { 1.0 };
            let number = number_at(result.trim_start_matches(is_dash).trim_start());
            number.is_some_and(|(number, _)| (first - second - sign * number).abs() < 1e-9)
        })
}

/// The text with the dashes of its calculations as the word.
pub(super) fn write_minus(text: &str) -> Cow<'_, str> {
    if !text.contains(is_dash) || !(text.contains('=') || text.contains("jednako ") || text.contains("enako ")) {
        return Cow::Borrowed(text);
    }
    let mut out = String::new();
    let mut copied = 0;
    for (at, dash) in text.match_indices(is_dash) {
        // (what stands far away says nothing, and is not read again for every dash)
        let far = |from: usize| (from..=text.len()).find(|&pos| text.is_char_boundary(pos)).unwrap_or(text.len());
        let before = &text[far(at.saturating_sub(2 * NEAR))..at];
        let after = &text[at + dash.len()..far((at + dash.len() + 2 * NEAR).min(text.len()))];
        if at >= copied && takes_away(before, after) {
            out.push_str(text[copied..at].trim_end_matches(' '));
            out.push_str(" minus ");
            copied = at + dash.len() + usize::from(after.starts_with(' '));
        }
    }
    if copied == 0 {
        return Cow::Borrowed(text);
    }
    out.push_str(&text[copied..]);
    Cow::Owned(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_dash_of_a_calculation_is_the_word() {
        for (text, expected) in [
            ("5-3=2", "5 minus 3=2"),
            ("5 - 3 = 2", "5 minus 3 = 2"),
            ("3-5=-2", "3 minus 5=-2"),
            ("100-50=50 €", "100 minus 50=50 €"),
            ("Koliko je 8-3=?", "Koliko je 8 minus 3=?"),
            ("8–3=", "8 minus 3="),
            ("12-7+3=8", "12 minus 7+3=8"),
            ("3-5+4=2", "3 minus 5+4=2"),
            ("2-2=0", "2 minus 2=0"),
            ("5,5-2,5=3", "5,5 minus 2,5=3"),
            ("(3+4)-2=5", "(3+4) minus 2=5"),
            ("x = 10 - 4", "x = 10 minus 4"),
            ("=5-3", "=5 minus 3"),
            // As NVDA hands it on
            ("5-3 jednako 2", "5 minus 3 jednako 2"),
            ("10-5-2=3", "10 minus 5 minus 2=3"),
            // Behind a letter or a mark of more than one byte
            ("„7-5=2“", "„7 minus 5=2“"),
            ("Račun č 7-5=2", "Račun č 7 minus 5=2"),
            ("Слика 3-1=2", "Слика 3 minus 1=2"),
            ("» = 7-5", "» = 7 minus 5"),
        ] {
            assert_eq!(write_minus(text), expected);
        }
        for text in [
            "5-3",
            "2020-2021 = sezona",
            "5-7 = dobar",
            "1-2 = 5 bodova",
            "1991-2000 = 10 godina",
            "dob = 5-10",
            "x=-5",
            "A = B - C",
            "--option=5",
            "tel. 01-234-567, id=5",
            "-x = 3-",
            "=-",
            "-=-=-",
            // Dates, telephone numbers, codes and results behind an equals sign
            "datum=2025-12-29",
            "https://x.hr/?date=2025-12-29",
            "telefon = 385-91-1234567",
            "id=50-3",
            "ISBN = 978-953-6",
            "sezona=2020-21",
            "Skupina A (n=25) - kontrolna skupina",
            "Dinamo - Hajduk = 3-1",
        ] {
            assert!(matches!(write_minus(text), Cow::Borrowed(_)), "{text}: {}", write_minus(text));
        }
        // A letter or a mark of more than one byte before the calculation
        for (text, expected) in
            [("„7-5=2“", "„7 minus 5=2“"), ("Слика 3-1=2", "Слика 3 minus 1=2"), ("š 7-5=2", "š 7 minus 5=2")]
        {
            assert_eq!(write_minus(text), expected);
        }
        // Whatever stands where the search ends
        for n in 50..70 {
            let text = format!("{}5-3{}×·«č=2", "×".repeat(n), " ".repeat(n));
            write_minus(&text);
            write_minus(&format!("5-3{}«×»=2", "1".repeat(n)));
            write_minus(&format!("{}«×»=2-1", "1".repeat(n)));
        }
    }
}

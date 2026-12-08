//! The numbers of an English text in words: what the engine's shared number
//! converter, whose rules are those of the South Slavic languages, would
//! read in their way.
//!
//! This is the first part: whole numbers, decimals, ordinals and the digit
//! mode. Dates, times, money and telephone numbers by locale follow
//! (`TODO.md`, the English list, item 9).

use super::accent::Accent;
use super::numerals::{by_digit, cardinal, ordinal};

fn is_word_char(c: char) -> bool {
    c.is_alphanumeric() || c == '\''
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

/// The text with its numbers in words.
pub(super) fn read(text: &str, digit_mode: bool, accent: Accent) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len() + 16);
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if !c.is_ascii_digit() {
            out.push(c);
            i += 1;
            continue;
        }
        // Digits inside a token of letters (HTML5Parser, IPv6, MP3) are the
        // tokenizer's: the token must reach it whole
        let glued_before = i > 0 && chars[i - 1].is_alphabetic();
        let mut end = i;
        while end < chars.len() && chars[end].is_ascii_digit() {
            end += 1;
        }
        if glued_before {
            out.extend(&chars[i..end]);
            i = end;
            continue;
        }
        // Thousands with commas: 1,234,567
        let mut digits: String = chars[i..end].iter().collect();
        if digits.len() <= 3 && !digits.starts_with('0') {
            while end + 3 < chars.len()
                && chars[end] == ','
                && chars[end + 1..end + 4].iter().all(char::is_ascii_digit)
                && chars.get(end + 4).is_none_or(|c| !c.is_ascii_digit())
            {
                digits.extend(&chars[end + 1..end + 4]);
                end += 4;
            }
        }
        let after = chars.get(end).copied();
        let pad = |out: &mut String| {
            if out.chars().next_back().is_some_and(is_word_char) {
                out.push(' ');
            }
        };
        if digit_mode {
            pad(&mut out);
            out.push_str(&by_digit(&digits));
            i = end;
            if after.is_some_and(is_word_char) {
                out.push(' ');
            }
            continue;
        }
        // A decimal: 3.14 three point one four
        if after == Some('.') && chars.get(end + 1).is_some_and(char::is_ascii_digit) {
            let mut fraction_end = end + 1;
            while fraction_end < chars.len() && chars[fraction_end].is_ascii_digit() {
                fraction_end += 1;
            }
            // 1.2.3 is no decimal: a version or an address, group by group
            let more =
                chars.get(fraction_end) == Some(&'.') && chars.get(fraction_end + 1).is_some_and(char::is_ascii_digit);
            let fraction: String = chars[end + 1..fraction_end].iter().collect();
            pad(&mut out);
            if more {
                out.push_str(&cardinal(&digits, accent));
                out.push_str(" point ");
                i = end + 1;
            } else {
                out.push_str(&cardinal(&digits, accent));
                out.push_str(" point ");
                out.push_str(&by_digit(&fraction));
                i = fraction_end;
                if chars.get(i).copied().is_some_and(is_word_char) {
                    out.push(' ');
                }
            }
            continue;
        }
        // An ordinal: 1st, 22nd, 103rd; a wrong suffix (1th, 2st) is read as
        // the number and its letters
        let suffix: String = chars[end..].iter().take(2).collect::<String>().to_lowercase();
        let suffix_ends = chars.get(end + 2).is_none_or(|&c| !is_word_char(c));
        if suffix_ends && suffix == ordinal_suffix(&digits) && !digits.starts_with('0') {
            pad(&mut out);
            out.push_str(&ordinal(&digits, accent));
            i = end + 2;
            continue;
        }
        pad(&mut out);
        // A number that begins with a zero is no amount: digit by digit
        if digits.len() > 1 && digits.starts_with('0') {
            out.push_str(&by_digit(&digits));
        } else {
            out.push_str(&cardinal(&digits, accent));
        }
        i = end;
        if after.is_some_and(is_word_char) {
            out.push(' ');
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_in_a_text() {
        for (text, us) in [
            ("I have 3 cats.", "I have three cats."),
            ("1,234,567 people", "one million two hundred thirty four thousand five hundred sixty seven people"),
            ("pi is 3.14", "pi is three point one four"),
            ("the 1st, 2nd, 3rd and 4th", "the first, second, third and fourth"),
            ("the 21st of May", "the twenty first of May"),
            ("on the 11th", "on the eleventh"),
            ("the 2st", "the two st"),
            ("version 1.2.3", "version one point two point three"),
            ("HTML5Parser and IPv6", "HTML5Parser and IPv6"),
            ("007", "zero zero seven"),
            ("5kg", "five kg"),
        ] {
            assert_eq!(read(text, false, Accent::Us), us, "{text}");
        }
        assert_eq!(read("105 days", false, Accent::Gb), "one hundred and five days");
        assert_eq!(read("call 911 now", true, Accent::Us), "call nine one one now");
    }
}

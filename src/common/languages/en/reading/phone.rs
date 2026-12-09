//! Telephone numbers: every figure is said, one by one, in the groups the
//! number is written in, and a plus is said. A telephone number is never one
//! large number.
//!
//! What is a telephone number is told by how it is written, the same in the
//! three locales:
//!
//! - a plus before it (+1 212 555 0123, +44 20 7946 0958, +61 2 5550 1234);
//! - an area code in parentheses ((212) 555-0123, (02) 5550 1234);
//! - a zero first and nine to eleven figures in groups (020 7946 0958,
//!   01632 960123, 0491 570 156), or ten or eleven written together;
//! - the North American groups of three, three and four with hyphens or
//!   points, with or without a 1 before them (212-555-0123, 1-800-555-0199),
//!   and three and four with a hyphen where the four begin with a zero
//!   (555-0123);
//! - the Australian 1800 and 1300 numbers (1800 160 401);
//! - after a word that announces a number to call, five figures or more
//!   (tel: 13 11 14) and the short numbers that are called (call 911, dial
//!   999).
//!
//! An extension after the number is said as one: ext. 123, x123.
//!
//! The plus may come as the word: a screen reader that names symbols writes
//! "plus 44 20 7946 0958" for +44 20 7946 0958 before the text gets here
//! (NVDA's English table from the level "some" up), and the add-on's speech
//! filter writes the same where NVDA would drop the sign.
//!
//! How the figures are said:
//!
//! - British: 0 is "oh" and two equal figures are "double" ("British people
//!   will usually use the terms double followed by the repeated number.
//!   Hence 007 is double oh seven", with 999 "always nine nine nine";
//!   "English numerals", Wikipedia, read 2026-12-08). Three equal figures are
//!   said one by one, four as two doubles.
//! - American: each figure by itself ("911 ... is usually read nine one
//!   one", the same article), 0 as "zero". Both "zero" and "oh" are heard in
//!   American numbers ("Names for the number 0 in English"); "zero" cannot
//!   be mistaken.
//! - Australian: as British. No description of Australian usage was read:
//!   this is a question for a native listener.
//!
//! The numbers in the tests are from the ranges kept free for fiction:
//! 555-0100 to 555-0199 in North America, Ofcom's 020 7946 0xxx, 01632
//! 960xxx and 07700 900xxx, ACMA's (02) 5550 xxxx, 0491 570 156 and 1800 160
//! 401 ("Fictitious telephone number", Wikipedia, which cites the three
//! regulators; their own pages could not be read on 2026-12-08).

use super::super::accent::Accent;
use super::super::numerals::digit;
use super::{PAUSE, digits_end, ends_word, word_before};

/// Words after which figures are a number to call.
const CUES: &[&str] = &["call", "dial", "ring", "tel", "telephone", "fax", "sms", "whatsapp", "hotline", "helpline"];

/// The numbers of three figures that are called: after one of the words
/// above they are said figure by figure (call 911, dial 999), while "call
/// 100 people" stays a hundred.
const SHORT_NUMBERS: &[&str] =
    &["000", "101", "111", "112", "311", "411", "511", "611", "711", "811", "911", "988", "999"];

/// The figures of an identifier or a telephone number, one by one, as the
/// accent says them.
pub(in super::super) fn figures(digits: &str, accent: Accent) -> String {
    let digits: Vec<char> = digits.chars().filter(char::is_ascii_digit).collect();
    let name = |c: char| if c == '0' && accent != Accent::Us { "oh" } else { digit(c) };
    let mut out: Vec<&str> = Vec::with_capacity(digits.len());
    let mut i = 0;
    while i < digits.len() {
        let mut run = 1;
        while i + run < digits.len() && digits[i + run] == digits[i] {
            run += 1;
        }
        let one = name(digits[i]);
        match run {
            2 if accent != Accent::Us => out.extend(["double", one]),
            4 if accent != Accent::Us => out.extend(["double", one, "double", one]),
            _ => out.extend(std::iter::repeat_n(one, run)),
        }
        i += run;
    }
    out.join(" ")
}

/// An extension at `i`: where its figures begin and end.
fn extension_at(chars: &[char], i: usize) -> Option<(usize, usize)> {
    let mut j = i;
    if chars.get(j) == Some(&',') {
        j += 1;
    }
    while chars.get(j) == Some(&' ') {
        j += 1;
    }
    let rest: String = chars[j..].iter().take(10).collect::<String>().to_lowercase();
    let word = ["extension", "ext.", "ext", "x"].into_iter().find(|word| rest.starts_with(word))?;
    j += word.len();
    if chars.get(j) == Some(&' ') {
        j += 1;
    }
    let end = digits_end(chars, j);
    (end > j && end - j <= 6 && ends_word(chars, end)).then_some((j, end))
}

/// A telephone number at `i`, where a word begins: where it ends and its
/// words.
pub(super) fn at(chars: &[char], i: usize, accent: Accent) -> Option<(usize, String)> {
    let sign = chars.get(i) == Some(&'+');
    // The word a screen reader wrote for the sign
    let word = !sign
        && chars[i..].starts_with(&['p', 'l', 'u', 's', ' '])
        && chars.get(i + 5).is_some_and(char::is_ascii_digit);
    let plus = sign || word;
    let mut j = match (sign, word) {
        (true, _) => i + 1,
        (_, true) => i + 5,
        _ => i,
    };
    let mut groups: Vec<String> = Vec::new();
    let mut separators: Vec<char> = Vec::new();
    let mut parenthesis = false;
    let mut end = j;
    loop {
        // A group, in parentheses or not
        let open = chars.get(j) == Some(&'(');
        let start = if open { j + 1 } else { j };
        let stop = digits_end(chars, start);
        if stop == start {
            break;
        }
        let mut after = stop;
        if open {
            if chars.get(stop) != Some(&')') {
                break;
            }
            parenthesis = true;
            after += 1;
        }
        groups.push(chars[start..stop].iter().collect());
        end = after;
        // One separator before the next group
        let separator = match chars.get(after) {
            Some(&c @ (' ' | '-' | '.')) => c,
            _ => break,
        };
        let next = after + 1;
        let next_group = if chars.get(next) == Some(&'(') { next + 1 } else { next };
        if !chars.get(next_group).is_some_and(char::is_ascii_digit) {
            break;
        }
        separators.push(separator);
        j = next;
    }
    if groups.is_empty() || !ends_word(chars, end) {
        return None;
    }
    // More of a number after it (a decimal, a date, a time): no telephone
    if matches!(chars.get(end), Some('/' | ':' | ',')) && chars.get(end + 1).is_some_and(char::is_ascii_digit) {
        return None;
    }
    let lengths: Vec<usize> = groups.iter().map(String::len).collect();
    let total: usize = lengths.iter().sum();
    let first = groups[0].as_str();
    let joined = |c: char| separators.iter().all(|&separator| separator == c);
    let north_american = |lengths: &[usize], groups: &[String]| {
        lengths == [3, 3, 4] && !groups[0].starts_with(['0', '1'])
            || lengths == [1, 3, 3, 4] && groups[0] == "1" && !groups[1].starts_with(['0', '1'])
    };
    let cue = CUES.contains(&word_before(chars, i).as_str());
    let is_phone = (plus && (8..=15).contains(&total))
        || (parenthesis && total >= 7 && groups.len() >= 2)
        || (first.starts_with('0') && (9..=11).contains(&total) && (groups.len() >= 2 || total >= 10))
        || (north_american(&lengths, &groups) && (joined('-') || joined('.')))
        || (lengths == [3, 4] && joined('-') && groups[1].starts_with('0'))
        || (lengths == [4, 3, 3] && (first == "1800" || first == "1300"))
        || (cue && ((5..=15).contains(&total) || groups.len() == 1 && SHORT_NUMBERS.contains(&first)));
    if !is_phone {
        return None;
    }
    // The short numbers figure by figure, without "double": "999, which is
    // always nine nine nine" ("English numerals"). The Australian emergency
    // number has a name of its own: "Triple Zero (000) is the primary
    // emergency telephone number for Australia", and its recorded greeting
    // says "You have dialled emergency Triple Zero" ("000 (emergency
    // telephone number)", Wikipedia, read 2026-12-08).
    if groups.len() == 1 && SHORT_NUMBERS.contains(&first) && !plus {
        let words = match (first, accent) {
            ("000", Accent::Au) => "triple zero".to_string(),
            _ => {
                let name = |c: char| if c == '0' && accent != Accent::Us { "oh" } else { digit(c) };
                first.chars().map(name).collect::<Vec<_>>().join(" ")
            }
        };
        return Some((end, words));
    }
    let mut words = String::new();
    if plus {
        words.push_str("plus ");
    }
    for (k, group) in groups.iter().enumerate() {
        if k > 0 {
            words.push(PAUSE);
            words.push(' ');
        }
        words.push_str(&figures(group, accent));
    }
    if let Some((start, stop)) = extension_at(chars, end) {
        words.push(PAUSE);
        words.push_str(" extension ");
        words.push_str(&figures(&chars[start..stop].iter().collect::<String>(), accent));
        end = stop;
    }
    Some((end, words))
}

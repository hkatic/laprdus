//! Times of day: 12:30, 9:05 am, 14:00, 5 pm.
//!
//! How they are said, from "Date and time notation in the United Kingdom",
//! "... in the United States" and "Names for the number 0 in English"
//! (Wikipedia, read 2026-12-08):
//!
//! - 12:30 "twelve thirty", 12:09 "twelve oh nine" ("Minutes :01 through
//!   :09 are usually pronounced as oh one through oh nine"), 9:18 "nine
//!   eighteen";
//! - a full hour "may be pronounced as the numbered hour followed by
//!   o'clock"; in the 24-hour clock it is "hundred" (British "the fifteen
//!   hundred service", American "ten hundred hours");
//! - a zero before the hour is "oh" (08:30 "oh eight thirty", in all three
//!   articles), 00:30 is "zero thirty" (the American article; nothing was
//!   read for the others) and 00:00 "midnight" (the British table);
//! - am and pm are their letters.
//!
//! What is no time is left alone: 25:00, 12:75, 3:2.

use super::super::accent::Accent;
use super::super::numerals::{cardinal, digit};
use super::{LETTER, digits_end, ends_word};

/// am or pm at `i`, after one space or none: whether it is pm, and where it
/// ends. The last period of "p.m." is left where a sentence may end on it.
pub(super) fn meridiem_at(chars: &[char], i: usize) -> Option<(bool, usize)> {
    let mut j = if chars.get(i) == Some(&' ') { i + 1 } else { i };
    let pm = match chars.get(j)? {
        'a' | 'A' => false,
        'p' | 'P' => true,
        _ => return None,
    };
    j += 1;
    let dotted = chars.get(j) == Some(&'.');
    if dotted {
        j += 1;
    }
    if !matches!(chars.get(j), Some('m' | 'M')) {
        return None;
    }
    j += 1;
    if dotted && chars.get(j) == Some(&'.') {
        // The period is the abbreviation's alone where the sentence goes on
        let goes_on =
            chars.get(j + 1) == Some(&' ') && chars.get(j + 2).is_some_and(|c| c.is_lowercase() || c.is_ascii_digit());
        if goes_on {
            j += 1;
        }
        return Some((pm, j));
    }
    ends_word(chars, j).then_some((pm, j))
}

fn two(chars: &[char], i: usize) -> Option<usize> {
    (digits_end(chars, i) == i + 2).then(|| chars[i..i + 2].iter().collect::<String>().parse().unwrap_or(99))
}

/// A time at `i`, where a number begins: where it ends and its words.
pub(super) fn at(chars: &[char], i: usize, accent: Accent) -> Option<(usize, String)> {
    let hour_end = digits_end(chars, i);
    if hour_end == i || hour_end - i > 2 {
        return None;
    }
    let hour_digits: String = chars[i..hour_end].iter().collect();
    let hour: usize = hour_digits.parse().ok()?;
    let mut end = hour_end;
    let mut minutes = None;
    let mut seconds = None;
    match chars.get(end) {
        Some(':') => {
            minutes = Some(two(chars, end + 1)?);
            end += 3;
            if chars.get(end) == Some(&':') {
                seconds = Some(two(chars, end + 1)?);
                end += 3;
            }
        }
        // 4.30 pm, the British way of writing: only with am or pm after it
        Some('.') => {
            let minute = two(chars, end + 1)?;
            meridiem_at(chars, end + 3)?;
            minutes = Some(minute);
            end += 3;
        }
        _ => {}
    }
    let meridiem = meridiem_at(chars, end);
    if minutes.is_none() && meridiem.is_none() {
        return None;
    }
    // The Z of a timestamp may follow: 10:30:00Z
    let zulu = chars.get(end) == Some(&'Z') && ends_word(chars, end + 1);
    if let Some((_, after)) = meridiem {
        end = after;
    } else if !(ends_word(chars, end) || zulu)
        || matches!(chars.get(end), Some(':' | '.' | '/')) && chars.get(end + 1).is_some_and(char::is_ascii_digit)
    {
        return None;
    }
    let in_range = match meridiem {
        Some(_) => (1..=12).contains(&hour),
        None => hour <= 23,
    };
    if !in_range || minutes.is_some_and(|minute| minute > 59) || seconds.is_some_and(|second| second > 59) {
        return None;
    }

    let leading_zero = hour_digits.len() == 2 && hour_digits.starts_with('0');
    let twenty_four = meridiem.is_none() && (hour >= 13 || leading_zero);
    let mut words: Vec<String> = Vec::new();
    if meridiem.is_none() && hour == 0 && minutes == Some(0) && seconds.is_none_or(|second| second == 0) {
        words.push("midnight".into());
    } else {
        match hour {
            0 => words.push("zero".into()),
            _ if leading_zero && meridiem.is_none() => {
                words.push(format!("oh {}", cardinal(&hour.to_string(), accent)))
            }
            _ => words.push(cardinal(&hour.to_string(), accent)),
        }
        match minutes {
            None => {}
            Some(0) if meridiem.is_some() => {}
            Some(0) if twenty_four || hour == 0 => words.push("hundred".into()),
            Some(0) => words.push("o'clock".into()),
            Some(minute @ 1..=9) => words.push(format!("oh {}", digit(char::from(b'0' + minute as u8)))),
            Some(minute) => words.push(cardinal(&minute.to_string(), accent)),
        }
    }
    if let Some(second) = seconds.filter(|&second| second > 0) {
        words.push(format!(
            "and {} second{}",
            cardinal(&second.to_string(), accent),
            if second == 1 { "" } else { "s" }
        ));
    }
    if let Some((pm, _)) = meridiem {
        words.push(format!("{LETTER}{} {LETTER}m", if pm { 'p' } else { 'a' }));
    }
    Some((end, words.join(" ")))
}

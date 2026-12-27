//! Amounts of money: $5.99, £3.50, €20, $1,234.56, $5 million, 50p, USD 20.
//!
//! The unit is said after the amount, and the hundredths as the smaller
//! unit: five dollars and ninety-nine cents, three pounds and fifty pence,
//! one dollar, one penny. That is the full way of saying an amount, which
//! every accent has; the shorter ways (three pounds fifty, five ninety-nine)
//! are not used here. No description of how amounts are said was read: the
//! words are plain arithmetic.

use super::super::accent::Accent;
use super::super::numerals::{by_digit, cardinal};
use super::{digits_end, ends_word};

#[derive(Clone, Copy)]
struct Currency {
    one: &'static str,
    many: &'static str,
    /// The hundredth, one and many; empty where there is none (yen).
    cent: &'static str,
    cents: &'static str,
}

const fn currency(one: &'static str, many: &'static str, cent: &'static str, cents: &'static str) -> Currency {
    Currency { one, many, cent, cents }
}

const DOLLAR: Currency = currency("dollar", "dollars", "cent", "cents");
const POUND: Currency = currency("pound", "pounds", "penny", "pence");

/// What is written before an amount, the longest first.
const BEFORE: &[(&str, Currency)] = &[
    ("US$", currency("US dollar", "US dollars", "cent", "cents")),
    ("AU$", currency("Australian dollar", "Australian dollars", "cent", "cents")),
    ("NZ$", currency("New Zealand dollar", "New Zealand dollars", "cent", "cents")),
    ("A$", currency("Australian dollar", "Australian dollars", "cent", "cents")),
    ("C$", currency("Canadian dollar", "Canadian dollars", "cent", "cents")),
    ("$", DOLLAR),
    ("£", POUND),
    ("€", currency("euro", "euros", "cent", "cents")),
    ("¥", currency("yen", "yen", "", "")),
];

/// The codes, written before or after an amount.
const CODES: &[(&str, Currency)] = &[
    ("USD", currency("US dollar", "US dollars", "cent", "cents")),
    ("AUD", currency("Australian dollar", "Australian dollars", "cent", "cents")),
    ("NZD", currency("New Zealand dollar", "New Zealand dollars", "cent", "cents")),
    ("CAD", currency("Canadian dollar", "Canadian dollars", "cent", "cents")),
    ("GBP", POUND),
    ("EUR", currency("euro", "euros", "cent", "cents")),
    ("JPY", currency("yen", "yen", "", "")),
];

/// An amount in figures at `i`: where it ends, its whole part without
/// commas, and what stands after the point.
fn amount_at(chars: &[char], i: usize) -> Option<(usize, String, String)> {
    let mut end = digits_end(chars, i);
    if end == i {
        return None;
    }
    let mut whole: String = chars[i..end].iter().collect();
    if whole.len() <= 3 {
        while chars.get(end) == Some(&',') && digits_end(chars, end + 1) == end + 4 {
            whole.extend(&chars[end + 1..end + 4]);
            end += 4;
        }
    }
    let mut fraction = String::new();
    if chars.get(end) == Some(&'.') {
        let fraction_end = digits_end(chars, end + 1);
        if fraction_end > end + 1 {
            fraction = chars[end + 1..fraction_end].iter().collect();
            end = fraction_end;
        }
    }
    Some((end, whole, fraction))
}

/// thousand, million, billion after an amount: the word and where it ends.
fn scale_at(chars: &[char], i: usize) -> Option<(&'static str, usize)> {
    let rest: String = chars[i..].iter().take(10).collect();
    for (written, word) in [
        (" thousand", "thousand"),
        (" million", "million"),
        (" billion", "billion"),
        (" trillion", "trillion"),
        ("bn", "billion"),
        ("k", "thousand"),
        ("K", "thousand"),
        ("m", "million"),
        ("M", "million"),
        ("B", "billion"),
    ] {
        if rest.starts_with(written) && ends_word(chars, i + written.chars().count()) {
            return Some((word, i + written.chars().count()));
        }
    }
    None
}

fn words(whole: &str, fraction: &str, scale: Option<&str>, unit: Currency, accent: Accent) -> String {
    let plural =
        |n: &str, one: &'static str, many: &'static str| if n.trim_start_matches('0') == "1" { one } else { many };
    if let Some(scale) = scale {
        let number = if fraction.is_empty() {
            cardinal(whole, accent)
        } else {
            format!("{} point {}", cardinal(whole, accent), by_digit(fraction))
        };
        return format!("{number} {scale} {}", unit.many);
    }
    // Hundredths are the smaller unit; any other fraction is said as one
    if fraction.len() != 2 || unit.cent.is_empty() {
        if fraction.is_empty() {
            return format!("{} {}", cardinal(whole, accent), plural(whole, unit.one, unit.many));
        }
        return format!("{} point {} {}", cardinal(whole, accent), by_digit(fraction), unit.many);
    }
    let small =
        format!("{} {}", cardinal(fraction.trim_start_matches('0'), accent), plural(fraction, unit.cent, unit.cents));
    match (whole.chars().all(|c| c == '0'), fraction == "00") {
        (_, true) => format!("{} {}", cardinal(whole, accent), plural(whole, unit.one, unit.many)),
        (true, false) => small,
        (false, false) => format!("{} {} and {small}", cardinal(whole, accent), plural(whole, unit.one, unit.many)),
    }
}

/// An amount with its currency before it, at `i`: where it ends and its
/// words.
pub(super) fn at(chars: &[char], i: usize, accent: Accent) -> Option<(usize, String)> {
    let rest: String = chars[i..].iter().take(4).collect();
    let (unit, mut start) = BEFORE
        .iter()
        .find(|(sign, _)| rest.starts_with(sign))
        .map(|&(sign, unit)| (unit, i + sign.chars().count()))
        .or_else(|| {
            CODES.iter().find(|(code, _)| rest.starts_with(code)).map(|&(code, unit)| (unit, i + code.len()))
        })?;
    if chars.get(start) == Some(&' ') {
        start += 1;
    }
    let (mut end, whole, fraction) = amount_at(chars, start)?;
    let scale = scale_at(chars, end);
    if let Some((_, after)) = scale {
        end = after;
    }
    if !ends_word(chars, end) {
        return None;
    }
    Some((end, words(&whole, &fraction, scale.map(|(word, _)| word), unit, accent)))
}

/// The currency written after an amount that ends at `end`: where it ends
/// and the words of the amount. 20 USD, 99c, 99¢, and the British 50p.
pub(super) fn after(
    chars: &[char],
    end: usize,
    whole: &str,
    fraction: &str,
    accent: Accent,
) -> Option<(usize, String)> {
    let start = if chars.get(end) == Some(&' ') { end + 1 } else { end };
    let rest: String = chars[start..].iter().take(3).collect();
    if let Some(&(code, unit)) = CODES.iter().find(|(code, _)| rest.starts_with(code)) {
        let stop = start + code.len();
        return ends_word(chars, stop).then(|| (stop, words(whole, fraction, None, unit, accent)));
    }
    if !fraction.is_empty() || start != end {
        return None;
    }
    let (one, many) = match chars.get(end)? {
        '¢' => ("cent", "cents"),
        'c' if accent != Accent::Gb => ("cent", "cents"),
        'p' if accent == Accent::Gb => ("penny", "pence"),
        _ => return None,
    };
    ends_word(chars, end + 1)
        .then(|| (end + 1, format!("{} {}", cardinal(whole, accent), if whole == "1" { one } else { many })))
}

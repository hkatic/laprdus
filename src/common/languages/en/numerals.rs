//! English number words.
//!
//! The words are the same in the three accents; what differs is the *and*
//! after the hundreds, which British and Australian English say (one hundred
//! and five) and American English usually leaves out (one hundred five).
//! `docs/english.md`, "Numbers", has the sources and what is unresolved.

use super::accent::Accent;
use crate::text::numbers::cardinal::{Numerals, ScaleAgreement};
use crate::text::numbers::scan::{Out, Text, Unit};
use crate::text::numbers::{Grammar, NumberReader};

const ONES: [&str; 20] = [
    "zero",
    "one",
    "two",
    "three",
    "four",
    "five",
    "six",
    "seven",
    "eight",
    "nine",
    "ten",
    "eleven",
    "twelve",
    "thirteen",
    "fourteen",
    "fifteen",
    "sixteen",
    "seventeen",
    "eighteen",
    "nineteen",
];
const TENS: [&str; 10] = ["", "ten", "twenty", "thirty", "forty", "fifty", "sixty", "seventy", "eighty", "ninety"];
/// The short scale, which the three countries use today: a thousand millions
/// are a billion.
const SCALES: [&str; 12] = [
    "",
    "thousand",
    "million",
    "billion",
    "trillion",
    "quadrillion",
    "quintillion",
    "sextillion",
    "septillion",
    "octillion",
    "nonillion",
    "decillion",
];
const ORDINAL_ONES: [&str; 20] = [
    "zeroth",
    "first",
    "second",
    "third",
    "fourth",
    "fifth",
    "sixth",
    "seventh",
    "eighth",
    "ninth",
    "tenth",
    "eleventh",
    "twelfth",
    "thirteenth",
    "fourteenth",
    "fifteenth",
    "sixteenth",
    "seventeenth",
    "eighteenth",
    "nineteenth",
];
const ORDINAL_TENS: [&str; 10] =
    ["", "tenth", "twentieth", "thirtieth", "fortieth", "fiftieth", "sixtieth", "seventieth", "eightieth", "ninetieth"];

/// 1 to 99.
fn below_hundred(n: usize, out: &mut Vec<&'static str>) {
    if n < 20 {
        out.push(ONES[n]);
    } else {
        out.push(TENS[n / 10]);
        if n % 10 > 0 {
            out.push(ONES[n % 10]);
        }
    }
}

/// 1 to 999. `and` joins the hundreds to what follows them.
fn below_thousand(n: usize, and: bool, out: &mut Vec<&'static str>) {
    if n >= 100 {
        out.push(ONES[n / 100]);
        out.push("hundred");
        if n % 100 > 0 && and {
            out.push("and");
        }
    }
    if n % 100 > 0 {
        below_hundred(n % 100, out);
    }
}

fn words_of(digits: &str, accent: Accent) -> Option<Vec<&'static str>> {
    let digits = digits.trim_start_matches('0');
    if digits.is_empty() {
        return Some(vec![ONES[0]]);
    }
    if digits.len() > 3 * SCALES.len() || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let and = accent != Accent::Us;
    let groups: Vec<usize> = digits
        .as_bytes()
        .rchunks(3)
        .map(|group| group.iter().fold(0, |value, digit| value * 10 + usize::from(digit - b'0')))
        .collect();
    let mut out = Vec::new();
    for (k, &value) in groups.iter().enumerate().rev() {
        if value == 0 {
            continue;
        }
        // one thousand and five: the *and* also stands before a last group
        // without hundreds
        if k == 0 && and && value < 100 && groups.len() > 1 {
            out.push("and");
        }
        below_thousand(value, and, &mut out);
        if k > 0 {
            out.push(SCALES[k]);
        }
    }
    Some(out)
}

/// Whether a word is a number under a hundred, or the first word of a greater
/// one.
pub(super) fn is_number_word(word: &str) -> bool {
    ONES.contains(&word) || TENS[1..].contains(&word)
}

/// A whole number in words; `digits` are digits alone. A number beyond the
/// scale (10^36 and more) is read digit by digit.
pub(super) fn cardinal(digits: &str, accent: Accent) -> String {
    match words_of(digits, accent) {
        Some(words) => words.join(" "),
        None => by_digit(digits),
    }
}

/// The ordinal of a whole number: first, twenty-first, one hundredth.
pub(super) fn ordinal(digits: &str, accent: Accent) -> String {
    let Some(mut words) = words_of(digits, accent) else { return by_digit(digits) };
    let last = words.pop().unwrap_or(ONES[0]);
    let ordinal = ONES
        .iter()
        .position(|&word| word == last)
        .map(|n| ORDINAL_ONES[n])
        .or_else(|| TENS.iter().position(|&word| word == last).map(|n| ORDINAL_TENS[n]));
    match ordinal {
        Some(ordinal) => words.push(ordinal),
        // hundred, thousand, million: hundredth, thousandth
        None => {
            let mut text = words.join(" ");
            if !text.is_empty() {
                text.push(' ');
            }
            return format!("{text}{last}th");
        }
    }
    words.join(" ")
}

/// The name of a digit.
pub(super) fn digit(c: char) -> &'static str {
    c.to_digit(10).map_or("", |n| ONES[n as usize])
}

/// Digits one by one.
pub(super) fn by_digit(digits: &str) -> String {
    digits.chars().filter(char::is_ascii_digit).map(digit).collect::<Vec<_>>().join(" ")
}

/// A year: nineteen ninety-nine, two thousand, two thousand and five (twenty
/// oh five is as usual; the first is what a number of that size is called),
/// twenty twenty-seven, nineteen hundred, nineteen oh five.
pub(super) fn year(digits: &str, accent: Accent) -> String {
    let Some(n) = digits.parse::<usize>().ok().filter(|n| (1000..=2999).contains(n) && digits.len() == 4) else {
        return cardinal(digits, accent);
    };
    let (century, rest) = (n / 100, n % 100);
    if (2000..2010).contains(&n) || century % 10 == 0 && rest == 0 {
        return cardinal(digits, accent);
    }
    let mut out = Vec::new();
    below_hundred(century, &mut out);
    match rest {
        0 => out.push("hundred"),
        1..=9 => {
            out.push("oh");
            out.push(ONES[rest]);
        }
        _ => below_hundred(rest, &mut out),
    }
    out.join(" ")
}

/// The number words of one accent.
pub(super) struct Numbers {
    pub accent: Accent,
}

pub(super) static US: Numbers = Numbers { accent: Accent::Us };
pub(super) static GB: Numbers = Numbers { accent: Accent::Gb };
pub(super) static AU: Numbers = Numbers { accent: Accent::Au };

impl Grammar for Numbers {
    fn numerals(&self) -> &'static Numerals {
        &NUMERALS
    }

    fn units(&self) -> &'static [Unit; 4] {
        match self.accent {
            Accent::Us => &UNITS_US,
            Accent::Gb => &UNITS_GB,
            Accent::Au => &UNITS_AU,
        }
    }

    fn home_country(&self) -> &'static str {
        ""
    }

    fn decimal_comma(&self) -> &'static str {
        " comma "
    }

    fn number_at(&self, _r: &NumberReader, _t: Text, _i: usize, _out: &mut Out) -> Option<usize> {
        None
    }

    fn agree(&self, _t: Text, _start: usize, _end: usize, _words: &mut String) {}

    fn ordinal_before(&self, _r: &NumberReader, _t: Text, _start: usize, _end: usize, _after: usize) -> String {
        String::new()
    }

    fn date_to_words(&self, _r: &NumberReader, groups: &[&str; 3]) -> String {
        groups.iter().map(|group| cardinal(group, self.accent)).collect::<Vec<_>>().join(" ")
    }

    fn currency_amount(&self, _r: &NumberReader, _t: Text, _start: usize, whole: &str, _unit: &Unit) -> String {
        cardinal(whole, self.accent)
    }

    fn decimal(&self, _r: &NumberReader, whole: &str, fraction: &str) -> String {
        format!("{} point {}", cardinal(whole, self.accent), by_digit(fraction))
    }

    fn read_text(&self, text: &str, by_digit: bool) -> Option<String> {
        Some(super::reading::read(text, by_digit, self.accent))
    }

    fn cardinal(&self, number: &str) -> Option<String> {
        Some(cardinal(number, self.accent))
    }
}

/// A noun that only has a number: the cases of the other languages are one
/// form in English.
const fn unit(symbol: &'static str, singular: &'static str, plural: &'static str) -> Unit {
    Unit {
        symbol,
        feminine: false,
        singular,
        dual: plural,
        plural,
        accusative_plural: plural,
        genitive_plural: plural,
        genitive_singular: singular,
        accusative_singular: singular,
        dative_singular: singular,
        instrumental_singular: singular,
        dual_dative: plural,
        plural_dative: plural,
        plural_locative: plural,
        plural_instrumental: plural,
    }
}

static UNITS_US: [Unit; 4] = [
    unit("%", "percent", "percent"),
    unit("€", "euro", "euros"),
    unit("$", "dollar", "dollars"),
    unit("°", "degree", "degrees"),
];
static UNITS_GB: [Unit; 4] = [
    unit("%", "percent", "percent"),
    unit("€", "euro", "euros"),
    unit("$", "dollar", "dollars"),
    unit("°", "degree", "degrees"),
];
static UNITS_AU: [Unit; 4] = [
    unit("%", "percent", "percent"),
    unit("€", "euro", "euros"),
    unit("$", "dollar", "dollars"),
    unit("°", "degree", "degrees"),
];

/// The shared description cannot hold the English numbers (twenty-one, the
/// *and*, the short scale): it has the digits alone, and
/// [`Grammar::cardinal`] answers for the rest.
static NUMERALS: Numerals = Numerals {
    digits: ["zero", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine"],
    two_alone: "two",
    teens: ["", "eleven", "twelve", "thirteen", "fourteen", "fifteen", "sixteen", "seventeen", "eighteen", "nineteen"],
    tens: ["", "ten", "twenty", "thirty", "forty", "fifty", "sixty", "seventy", "eighty", "ninety"],
    hundreds: [
        "",
        "one hundred",
        "two hundred",
        "three hundred",
        "four hundred",
        "five hundred",
        "six hundred",
        "seven hundred",
        "eight hundred",
        "nine hundred",
    ],
    thousand: ["thousand"; 4],
    million: ["llion"; 4],
    milliard: ["llion"; 4],
    scales: &[],
    feminine_thousand: false,
    plural_after_compound_one: false,
    ones_first: false,
    scale_agreement: ScaleAgreement::OneAndTwo { one: "one", two: "two" },
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cardinals_and_the_and_of_british_and_australian_english() {
        for (digits, us, gb) in [
            ("0", "zero", "zero"),
            ("7", "seven", "seven"),
            ("13", "thirteen", "thirteen"),
            ("21", "twenty one", "twenty one"),
            ("100", "one hundred", "one hundred"),
            ("105", "one hundred five", "one hundred and five"),
            ("999", "nine hundred ninety nine", "nine hundred and ninety nine"),
            ("1000", "one thousand", "one thousand"),
            ("1005", "one thousand five", "one thousand and five"),
            ("1100", "one thousand one hundred", "one thousand one hundred"),
            ("12345", "twelve thousand three hundred forty five", "twelve thousand three hundred and forty five"),
            ("1000000", "one million", "one million"),
            ("2000001", "two million one", "two million and one"),
            ("1000000000", "one billion", "one billion"),
        ] {
            assert_eq!(cardinal(digits, Accent::Us), us, "{digits}");
            assert_eq!(cardinal(digits, Accent::Gb), gb, "{digits}");
            assert_eq!(cardinal(digits, Accent::Au), gb, "{digits}");
        }
        // Beyond the scale: every digit, none lost
        let long = "1".repeat(40);
        assert_eq!(cardinal(&long, Accent::Us).split(' ').count(), 40);
    }

    #[test]
    fn ordinals() {
        for (digits, words) in [
            ("1", "first"),
            ("2", "second"),
            ("3", "third"),
            ("4", "fourth"),
            ("5", "fifth"),
            ("8", "eighth"),
            ("9", "ninth"),
            ("11", "eleventh"),
            ("12", "twelfth"),
            ("13", "thirteenth"),
            ("20", "twentieth"),
            ("21", "twenty first"),
            ("22", "twenty second"),
            ("23", "twenty third"),
            ("40", "fortieth"),
            ("100", "one hundredth"),
            ("101", "one hundred first"),
            ("111", "one hundred eleventh"),
            ("112", "one hundred twelfth"),
            ("1000", "one thousandth"),
        ] {
            assert_eq!(ordinal(digits, Accent::Us), words, "{digits}");
        }
        assert_eq!(ordinal("101", Accent::Gb), "one hundred and first");
        assert_eq!(ordinal("1000", Accent::Au), "one thousandth");
    }

    #[test]
    fn years() {
        for (digits, words) in [
            ("1999", "nineteen ninety nine"),
            ("1900", "nineteen hundred"),
            ("1905", "nineteen oh five"),
            ("2000", "two thousand"),
            ("2010", "twenty ten"),
            ("2027", "twenty twenty seven"),
            ("1066", "ten sixty six"),
        ] {
            assert_eq!(year(digits, Accent::Us), words, "{digits}");
        }
        assert_eq!(year("2005", Accent::Us), "two thousand five");
        assert_eq!(year("2005", Accent::Gb), "two thousand and five");
    }
}
